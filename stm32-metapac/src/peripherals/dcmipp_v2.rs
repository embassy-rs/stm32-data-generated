#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Digital camera interface pixel pipeline."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dcmipp {
    ptr: *mut u8,
}
unsafe impl Send for Dcmipp {}
unsafe impl Sync for Dcmipp {}
impl Dcmipp {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DCMIPP IPPLUG global register 1."]
    #[inline(always)]
    pub const fn ipgr1(self) -> crate::common::Reg<regs::Ipgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "DCMIPP IPPLUG global register 2."]
    #[inline(always)]
    pub const fn ipgr2(self) -> crate::common::Reg<regs::Ipgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "DCMIPP IPPLUG global register 3."]
    #[inline(always)]
    pub const fn ipgr3(self) -> crate::common::Reg<regs::Ipgr3, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "DCMIPP IPPLUG identification register."]
    #[inline(always)]
    pub const fn ipgr8(self) -> crate::common::Reg<regs::Ipgr8, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "DCMIPP IP-Plug client x registers (index 0 = client 1)"]
    #[inline(always)]
    pub const fn ipc(self, n: usize) -> Ipc {
        assert!(n < 5usize);
        unsafe { Ipc::from_ptr(self.ptr.wrapping_add(0x20usize + n * 16usize) as _) }
    }
    #[doc = "DCMIPP parallel interface control register."]
    #[inline(always)]
    pub const fn prcr(self) -> crate::common::Reg<regs::Prcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "DCMIPP parallel interface embedded synchronization code register."]
    #[inline(always)]
    pub const fn prescr(self) -> crate::common::Reg<regs::Prescr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize) as _) }
    }
    #[doc = "DCMIPP parallel interface embedded synchronization unmask register."]
    #[inline(always)]
    pub const fn presur(self) -> crate::common::Reg<regs::Presur, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x010cusize) as _) }
    }
    #[doc = "DCMIPP parallel interface interrupt enable register."]
    #[inline(always)]
    pub const fn prier(self) -> crate::common::Reg<regs::Prier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01f4usize) as _) }
    }
    #[doc = "DCMIPP parallel interface status register."]
    #[inline(always)]
    pub const fn prsr(self) -> crate::common::Reg<regs::Prsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01f8usize) as _) }
    }
    #[doc = "DCMIPP parallel interface interrupt clear register."]
    #[inline(always)]
    pub const fn prfcr(self) -> crate::common::Reg<regs::Prfcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01fcusize) as _) }
    }
    #[doc = "DCMIPP common configuration register."]
    #[inline(always)]
    pub const fn cmcr(self) -> crate::common::Reg<regs::Cmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "DCMIPP common frame counter register."]
    #[inline(always)]
    pub const fn cmfrcr(self) -> crate::common::Reg<regs::Cmfrcr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0208usize) as _) }
    }
    #[doc = "DCMIPP common interrupt enable register."]
    #[inline(always)]
    pub const fn cmier(self) -> crate::common::Reg<regs::Cmier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03f0usize) as _) }
    }
    #[doc = "DCMIPP common status register 1."]
    #[inline(always)]
    pub const fn cmsr1(self) -> crate::common::Reg<regs::Cmsr1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03f4usize) as _) }
    }
    #[doc = "DCMIPP common status register 2."]
    #[inline(always)]
    pub const fn cmsr2(self) -> crate::common::Reg<regs::Cmsr2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03f8usize) as _) }
    }
    #[doc = "DCMIPP common interrupt clear register."]
    #[inline(always)]
    pub const fn cmfcr(self) -> crate::common::Reg<regs::Cmfcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03fcusize) as _) }
    }
    #[doc = "DCMIPP Pipe0 flow selection configuration register."]
    #[inline(always)]
    pub const fn p0fscr(self) -> crate::common::Reg<regs::P0fscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0404usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 flow control configuration register."]
    #[inline(always)]
    pub const fn p0fctcr(self) -> crate::common::Reg<regs::Fctcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0500usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 stat/crop start register."]
    #[inline(always)]
    pub const fn p0scstr(self) -> crate::common::Reg<regs::Crstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0504usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 stat/crop size register."]
    #[inline(always)]
    pub const fn p0scszr(self) -> crate::common::Reg<regs::P0scszr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0508usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 dump counter register."]
    #[inline(always)]
    pub const fn p0dccntr(self) -> crate::common::Reg<regs::P0dccntr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05b0usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 dump limit register."]
    #[inline(always)]
    pub const fn p0dclmtr(self) -> crate::common::Reg<regs::P0dclmtr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05b4usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 pixel packer configuration register."]
    #[inline(always)]
    pub const fn p0ppcr(self) -> crate::common::Reg<regs::P0ppcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05c0usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 pixel packer Memory0 address register 1."]
    #[inline(always)]
    pub const fn p0ppm0ar1(self) -> crate::common::Reg<regs::M0ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05c4usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 pixel packer Memory0 address register 2."]
    #[inline(always)]
    pub const fn p0ppm0ar2(self) -> crate::common::Reg<regs::M0ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05c8usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 status Memory0 address register."]
    #[inline(always)]
    pub const fn p0stm0ar(self) -> crate::common::Reg<regs::M0ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05d0usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 interrupt enable register."]
    #[inline(always)]
    pub const fn p0ier(self) -> crate::common::Reg<regs::P0ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05f4usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 status register."]
    #[inline(always)]
    pub const fn p0sr(self) -> crate::common::Reg<regs::P0sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05f8usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 interrupt clear register."]
    #[inline(always)]
    pub const fn p0fcr(self) -> crate::common::Reg<regs::P0fcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05fcusize) as _) }
    }
    #[doc = "DCMIPP Pipe0 current flow selection configuration register."]
    #[inline(always)]
    pub const fn p0cfscr(self) -> crate::common::Reg<regs::P0fscr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0604usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 current flow control configuration register."]
    #[inline(always)]
    pub const fn p0cfctcr(self) -> crate::common::Reg<regs::Fctcr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0700usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 current stat/crop start register."]
    #[inline(always)]
    pub const fn p0cscstr(self) -> crate::common::Reg<regs::Crstr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0704usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 current stat/crop size register."]
    #[inline(always)]
    pub const fn p0cscszr(self) -> crate::common::Reg<regs::P0scszr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0708usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 current pixel packer configuration register."]
    #[inline(always)]
    pub const fn p0cppcr(self) -> crate::common::Reg<regs::P0ppcr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07c0usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 current pixel packer Memory0 address register 1."]
    #[inline(always)]
    pub const fn p0cppm0ar1(self) -> crate::common::Reg<regs::M0ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07c4usize) as _) }
    }
    #[doc = "DCMIPP Pipe0 current pixel packer Memory0 address register 2."]
    #[inline(always)]
    pub const fn p0cppm0ar2(self) -> crate::common::Reg<regs::M0ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07c8usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 flow selection configuration register."]
    #[inline(always)]
    pub const fn p1fscr(self) -> crate::common::Reg<regs::P1fscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0804usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 stat removal configuration register."]
    #[inline(always)]
    pub const fn p1srcr(self) -> crate::common::Reg<regs::P1srcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0820usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 bad pixel removal control register."]
    #[inline(always)]
    pub const fn p1bprcr(self) -> crate::common::Reg<regs::Bprcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0824usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 bad pixel removal status register."]
    #[inline(always)]
    pub const fn p1bprsr(self) -> crate::common::Reg<regs::P1bprsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0828usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 decimation register."]
    #[inline(always)]
    pub const fn p1decr(self) -> crate::common::Reg<regs::Dccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0830usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 black level calibration control register."]
    #[inline(always)]
    pub const fn p1blccr(self) -> crate::common::Reg<regs::Blccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0840usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 exposure control register 1."]
    #[inline(always)]
    pub const fn p1excr1(self) -> crate::common::Reg<regs::Excr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0844usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 exposure control register 2."]
    #[inline(always)]
    pub const fn p1excr2(self) -> crate::common::Reg<regs::Excr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0848usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 statistics x control register (index 0 = statistics 1)"]
    #[inline(always)]
    pub const fn p1stcr(self, n: usize) -> crate::common::Reg<regs::Stcr, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0850usize + n * 4usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 statistics window start register."]
    #[inline(always)]
    pub const fn p1ststr(self) -> crate::common::Reg<regs::Crstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x085cusize) as _) }
    }
    #[doc = "DCMIPP Pipe1 statistics window size register."]
    #[inline(always)]
    pub const fn p1stszr(self) -> crate::common::Reg<regs::Stszr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0860usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 statistics x status register (index 0 = statistics 1)"]
    #[inline(always)]
    pub const fn p1stsr(self, n: usize) -> crate::common::Reg<regs::Stsr, crate::common::R> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0864usize + n * 4usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 demosaicing configuration register."]
    #[inline(always)]
    pub const fn p1dmcr(self) -> crate::common::Reg<regs::P1dmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0870usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 ColorConv configuration register."]
    #[inline(always)]
    pub const fn p1cccr(self) -> crate::common::Reg<regs::Cccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0880usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 ColorConv red coefficient register 1."]
    #[inline(always)]
    pub const fn p1ccrr1(self) -> crate::common::Reg<regs::Ccrr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0884usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 ColorConv red coefficient register 2."]
    #[inline(always)]
    pub const fn p1ccrr2(self) -> crate::common::Reg<regs::Ccrr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0888usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 ColorConv green coefficient register 1."]
    #[inline(always)]
    pub const fn p1ccgr1(self) -> crate::common::Reg<regs::Ccgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x088cusize) as _) }
    }
    #[doc = "DCMIPP Pipe1 ColorConv green coefficient register 2."]
    #[inline(always)]
    pub const fn p1ccgr2(self) -> crate::common::Reg<regs::Ccgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0890usize) as _) }
    }
    #[doc = "DCMIPP Pipex ColorConv blue coefficient register 1."]
    #[inline(always)]
    pub const fn p1ccbr1(self) -> crate::common::Reg<regs::Ccbr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0894usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 ColorConv blue coefficient register 2."]
    #[inline(always)]
    pub const fn p1ccbr2(self) -> crate::common::Reg<regs::Ccbr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0898usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 contrast control register 1."]
    #[inline(always)]
    pub const fn p1ctcr1(self) -> crate::common::Reg<regs::Ctcr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08a0usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 contrast control register 2."]
    #[inline(always)]
    pub const fn p1ctcr2(self) -> crate::common::Reg<regs::Ctcr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08a4usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 contrast control register 3."]
    #[inline(always)]
    pub const fn p1ctcr3(self) -> crate::common::Reg<regs::Ctcr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08a8usize) as _) }
    }
    #[doc = "DCMIPP Pipex flow control configuration register."]
    #[inline(always)]
    pub const fn p1fctcr(self) -> crate::common::Reg<regs::Fctcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0900usize) as _) }
    }
    #[doc = "DCMIPP Pipex crop window start register."]
    #[inline(always)]
    pub const fn p1crstr(self) -> crate::common::Reg<regs::Crstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0904usize) as _) }
    }
    #[doc = "DCMIPP Pipex crop window size register."]
    #[inline(always)]
    pub const fn p1crszr(self) -> crate::common::Reg<regs::Crszr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0908usize) as _) }
    }
    #[doc = "DCMIPP Pipex decimation register."]
    #[inline(always)]
    pub const fn p1dccr(self) -> crate::common::Reg<regs::Dccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x090cusize) as _) }
    }
    #[doc = "DCMIPP Pipex downsize configuration register."]
    #[inline(always)]
    pub const fn p1dscr(self) -> crate::common::Reg<regs::Dscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0910usize) as _) }
    }
    #[doc = "DCMIPP Pipex downsize ratio register."]
    #[inline(always)]
    pub const fn p1dsrtior(self) -> crate::common::Reg<regs::Dsrtior, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0914usize) as _) }
    }
    #[doc = "DCMIPP Pipex downsize destination size register."]
    #[inline(always)]
    pub const fn p1dsszr(self) -> crate::common::Reg<regs::Dsszr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0918usize) as _) }
    }
    #[doc = "DCMIPP Pipex common ROI configuration register."]
    #[inline(always)]
    pub const fn p1cmricr(self) -> crate::common::Reg<regs::Cmricr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0920usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 ROIx configuration registers (index 0 = ROI1)"]
    #[inline(always)]
    pub const fn p1ri(self, n: usize) -> Roi {
        assert!(n < 8usize);
        unsafe { Roi::from_ptr(self.ptr.wrapping_add(0x0924usize + n * 8usize) as _) }
    }
    #[doc = "DCMIPP Pipex gamma configuration register."]
    #[inline(always)]
    pub const fn p1gmcr(self) -> crate::common::Reg<regs::Gmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0970usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 YUVConv configuration register."]
    #[inline(always)]
    pub const fn p1yuvcr(self) -> crate::common::Reg<regs::Cccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0980usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 YUVConv red coefficient register 1."]
    #[inline(always)]
    pub const fn p1yuvrr1(self) -> crate::common::Reg<regs::Ccrr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0984usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 YUVConv red coefficient register 2."]
    #[inline(always)]
    pub const fn p1yuvrr2(self) -> crate::common::Reg<regs::Ccrr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0988usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 YUVConv green coefficient register 1."]
    #[inline(always)]
    pub const fn p1yuvgr1(self) -> crate::common::Reg<regs::Ccgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x098cusize) as _) }
    }
    #[doc = "DCMIPP Pipe1 YUVConv green coefficient register 2."]
    #[inline(always)]
    pub const fn p1yuvgr2(self) -> crate::common::Reg<regs::Ccgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0990usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 YUVConv blue coefficient register 1."]
    #[inline(always)]
    pub const fn p1yuvbr1(self) -> crate::common::Reg<regs::Ccbr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0994usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 YUV blue coefficient register 2."]
    #[inline(always)]
    pub const fn p1yuvbr2(self) -> crate::common::Reg<regs::Ccbr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0998usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 pixel packer configuration register."]
    #[inline(always)]
    pub const fn p1ppcr(self) -> crate::common::Reg<regs::Ppcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09c0usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 pixel packer Memory0 address register 1."]
    #[inline(always)]
    pub const fn p1ppm0ar1(self) -> crate::common::Reg<regs::M0ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09c4usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 pixel packer Memory0 address register 2."]
    #[inline(always)]
    pub const fn p1ppm0ar2(self) -> crate::common::Reg<regs::M0ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09c8usize) as _) }
    }
    #[doc = "DCMIPP Pipex pixel packer Memory0 pitch register."]
    #[inline(always)]
    pub const fn p1ppm0pr(self) -> crate::common::Reg<regs::Ppmpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09ccusize) as _) }
    }
    #[doc = "DCMIPP Pipex status Memory0 address register."]
    #[inline(always)]
    pub const fn p1stm0ar(self) -> crate::common::Reg<regs::M0ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09d0usize) as _) }
    }
    #[doc = "DCMIPP Pipex pixel packer Memory1 address register 1."]
    #[inline(always)]
    pub const fn p1ppm1ar1(self) -> crate::common::Reg<regs::M1ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09d4usize) as _) }
    }
    #[doc = "DCMIPP Pipex pixel packer Memory1 address register 2."]
    #[inline(always)]
    pub const fn p1ppm1ar2(self) -> crate::common::Reg<regs::M1ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09d8usize) as _) }
    }
    #[doc = "DCMIPP Pipex pixel packer Memory1 pitch register."]
    #[inline(always)]
    pub const fn p1ppm1pr(self) -> crate::common::Reg<regs::Ppmpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09dcusize) as _) }
    }
    #[doc = "DCMIPP Pipex status Memory1 address register."]
    #[inline(always)]
    pub const fn p1stm1ar(self) -> crate::common::Reg<regs::M1ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09e0usize) as _) }
    }
    #[doc = "DCMIPP Pipex pixel packer memory2 address register 1."]
    #[inline(always)]
    pub const fn p1ppm2ar1(self) -> crate::common::Reg<regs::M2ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09e4usize) as _) }
    }
    #[doc = "DCMIPP Pipex pixel packer memory2 address register 2."]
    #[inline(always)]
    pub const fn p1ppm2ar2(self) -> crate::common::Reg<regs::M2ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09e8usize) as _) }
    }
    #[doc = "DCMIPP Pipex status Memory2 address register."]
    #[inline(always)]
    pub const fn p1stm2ar(self) -> crate::common::Reg<regs::M2ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09f0usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 interrupt enable register."]
    #[inline(always)]
    pub const fn p1ier(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09f4usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 status register."]
    #[inline(always)]
    pub const fn p1sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09f8usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 interrupt clear register."]
    #[inline(always)]
    pub const fn p1fcr(self) -> crate::common::Reg<regs::Fcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x09fcusize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current flow selection configuration register."]
    #[inline(always)]
    pub const fn p1cfscr(self) -> crate::common::Reg<regs::P1fscr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a04usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current bad pixel removal register."]
    #[inline(always)]
    pub const fn p1cbprcr(self) -> crate::common::Reg<regs::Bprcr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a24usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current black level calibration control register."]
    #[inline(always)]
    pub const fn p1cblccr(self) -> crate::common::Reg<regs::Blccr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a40usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current exposure control register 1."]
    #[inline(always)]
    pub const fn p1cexcr1(self) -> crate::common::Reg<regs::Excr1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a44usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current exposure control register 2."]
    #[inline(always)]
    pub const fn p1cexcr2(self) -> crate::common::Reg<regs::Excr2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a48usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current statistics x control register (index 0 = statistics 1)"]
    #[inline(always)]
    pub const fn p1cstcr(self, n: usize) -> crate::common::Reg<regs::Cstcr, crate::common::R> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a50usize + n * 4usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current statistics window start register."]
    #[inline(always)]
    pub const fn p1cststr(self) -> crate::common::Reg<regs::Crstr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a5cusize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current statistics window size register."]
    #[inline(always)]
    pub const fn p1cstszr(self) -> crate::common::Reg<regs::Stszr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a60usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current ColorConv configuration register."]
    #[inline(always)]
    pub const fn p1ccccr(self) -> crate::common::Reg<regs::Cccr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a80usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current ColorConv red coefficient register 1."]
    #[inline(always)]
    pub const fn p1cccrr1(self) -> crate::common::Reg<regs::Ccrr1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a84usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current ColorConv red coefficient register 2."]
    #[inline(always)]
    pub const fn p1cccrr2(self) -> crate::common::Reg<regs::Ccrr2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a88usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current ColorConv green coefficient register 1."]
    #[inline(always)]
    pub const fn p1cccgr1(self) -> crate::common::Reg<regs::Ccgr1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a8cusize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current ColorConv green coefficient register 2."]
    #[inline(always)]
    pub const fn p1cccgr2(self) -> crate::common::Reg<regs::Ccgr2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a90usize) as _) }
    }
    #[doc = "DCMIPP Pipex current ColorConv blue coefficient register 1."]
    #[inline(always)]
    pub const fn p1cccbr1(self) -> crate::common::Reg<regs::Ccbr1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a94usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current ColorConv blue coefficient register 2."]
    #[inline(always)]
    pub const fn p1cccbr2(self) -> crate::common::Reg<regs::Ccbr2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0a98usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current contrast control register 1."]
    #[inline(always)]
    pub const fn p1cctcr1(self) -> crate::common::Reg<regs::Ctcr1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aa0usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current contrast control register 2."]
    #[inline(always)]
    pub const fn p1cctcr2(self) -> crate::common::Reg<regs::Ctcr2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aa4usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current contrast control register 3."]
    #[inline(always)]
    pub const fn p1cctcr3(self) -> crate::common::Reg<regs::Ctcr3, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0aa8usize) as _) }
    }
    #[doc = "DCMIPP Pipex current flow control configuration register."]
    #[inline(always)]
    pub const fn p1cfctcr(self) -> crate::common::Reg<regs::Fctcr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b00usize) as _) }
    }
    #[doc = "DCMIPP Pipex current crop window start register."]
    #[inline(always)]
    pub const fn p1ccrstr(self) -> crate::common::Reg<regs::Crstr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b04usize) as _) }
    }
    #[doc = "DCMIPP Pipex current crop window size register."]
    #[inline(always)]
    pub const fn p1ccrszr(self) -> crate::common::Reg<regs::Crszr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b08usize) as _) }
    }
    #[doc = "DCMIPP Pipex current decimation register."]
    #[inline(always)]
    pub const fn p1cdccr(self) -> crate::common::Reg<regs::Dccr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b0cusize) as _) }
    }
    #[doc = "DCMIPP Pipex current downsize configuration register."]
    #[inline(always)]
    pub const fn p1cdscr(self) -> crate::common::Reg<regs::Dscr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b10usize) as _) }
    }
    #[doc = "DCMIPP Pipex current downsize ratio register."]
    #[inline(always)]
    pub const fn p1cdsrtior(self) -> crate::common::Reg<regs::Dsrtior, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b14usize) as _) }
    }
    #[doc = "DCMIPP Pipex current downsize destination size register."]
    #[inline(always)]
    pub const fn p1cdsszr(self) -> crate::common::Reg<regs::Dsszr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b18usize) as _) }
    }
    #[doc = "DCMIPP Pipex current common ROI configuration register."]
    #[inline(always)]
    pub const fn p1ccmricr(self) -> crate::common::Reg<regs::Cmricr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b20usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current ROIx configuration registers (index 0 = ROI1)"]
    #[inline(always)]
    pub const fn p1cri(self, n: usize) -> Roi {
        assert!(n < 8usize);
        unsafe { Roi::from_ptr(self.ptr.wrapping_add(0x0b24usize + n * 8usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current pixel packer configuration register."]
    #[inline(always)]
    pub const fn p1cppcr(self) -> crate::common::Reg<regs::Ppcr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0bc0usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current pixel packer Memory0 address register 1."]
    #[inline(always)]
    pub const fn p1cppm0ar1(self) -> crate::common::Reg<regs::M0ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0bc4usize) as _) }
    }
    #[doc = "DCMIPP Pipe1 current pixel packer Memory0 address register 2."]
    #[inline(always)]
    pub const fn p1cppm0ar2(self) -> crate::common::Reg<regs::M0ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0bc8usize) as _) }
    }
    #[doc = "DCMIPP Pipex current pixel packer Memory0 pitch register."]
    #[inline(always)]
    pub const fn p1cppm0pr(self) -> crate::common::Reg<regs::Ppmpr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0bccusize) as _) }
    }
    #[doc = "DCMIPP Pipex current pixel packer Memory1 address register 1."]
    #[inline(always)]
    pub const fn p1cppm1ar1(self) -> crate::common::Reg<regs::M1ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0bd4usize) as _) }
    }
    #[doc = "DCMIPP Pipex current pixel packer Memory1 address register 2."]
    #[inline(always)]
    pub const fn p1cppm1ar2(self) -> crate::common::Reg<regs::M1ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0bd8usize) as _) }
    }
    #[doc = "DCMIPP Pipex current pixel packer Memory1 pitch register."]
    #[inline(always)]
    pub const fn p1cppm1pr(self) -> crate::common::Reg<regs::Ppmpr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0bdcusize) as _) }
    }
    #[doc = "DCMIPP Pipex current pixel packer Memory2 address register 1."]
    #[inline(always)]
    pub const fn p1cppm2ar1(self) -> crate::common::Reg<regs::M2ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0be4usize) as _) }
    }
    #[doc = "DCMIPP Pipex current pixel packer Memory2 address register 1."]
    #[inline(always)]
    pub const fn p1cppm2ar2(self) -> crate::common::Reg<regs::M2ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0be8usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 flow selection configuration register."]
    #[inline(always)]
    pub const fn p2fscr(self) -> crate::common::Reg<regs::P2fscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c04usize) as _) }
    }
    #[doc = "DCMIPP Pipex flow control configuration register."]
    #[inline(always)]
    pub const fn p2fctcr(self) -> crate::common::Reg<regs::Fctcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0d00usize) as _) }
    }
    #[doc = "DCMIPP Pipex crop window start register."]
    #[inline(always)]
    pub const fn p2crstr(self) -> crate::common::Reg<regs::Crstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0d04usize) as _) }
    }
    #[doc = "DCMIPP Pipex crop window size register."]
    #[inline(always)]
    pub const fn p2crszr(self) -> crate::common::Reg<regs::Crszr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0d08usize) as _) }
    }
    #[doc = "DCMIPP Pipex decimation register."]
    #[inline(always)]
    pub const fn p2dccr(self) -> crate::common::Reg<regs::Dccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0d0cusize) as _) }
    }
    #[doc = "DCMIPP Pipex downsize configuration register."]
    #[inline(always)]
    pub const fn p2dscr(self) -> crate::common::Reg<regs::Dscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0d10usize) as _) }
    }
    #[doc = "DCMIPP Pipex downsize ratio register."]
    #[inline(always)]
    pub const fn p2dsrtior(self) -> crate::common::Reg<regs::Dsrtior, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0d14usize) as _) }
    }
    #[doc = "DCMIPP Pipex downsize destination size register."]
    #[inline(always)]
    pub const fn p2dsszr(self) -> crate::common::Reg<regs::Dsszr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0d18usize) as _) }
    }
    #[doc = "DCMIPP Pipex common ROI configuration register."]
    #[inline(always)]
    pub const fn p2cmricr(self) -> crate::common::Reg<regs::Cmricr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0d20usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 ROIx configuration registers (index 0 = ROI1)"]
    #[inline(always)]
    pub const fn p2ri(self, n: usize) -> Roi {
        assert!(n < 8usize);
        unsafe { Roi::from_ptr(self.ptr.wrapping_add(0x0d24usize + n * 8usize) as _) }
    }
    #[doc = "DCMIPP Pipex gamma configuration register."]
    #[inline(always)]
    pub const fn p2gmcr(self) -> crate::common::Reg<regs::Gmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0d70usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 pixel packer configuration register."]
    #[inline(always)]
    pub const fn p2ppcr(self) -> crate::common::Reg<regs::Ppcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0dc0usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 pixel packer Memory0 address register 1."]
    #[inline(always)]
    pub const fn p2ppm0ar1(self) -> crate::common::Reg<regs::M0ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0dc4usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 pixel packer Memory0 address register 2."]
    #[inline(always)]
    pub const fn p2ppm0ar2(self) -> crate::common::Reg<regs::M0ar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0dc8usize) as _) }
    }
    #[doc = "DCMIPP Pipex pixel packer Memory0 pitch register."]
    #[inline(always)]
    pub const fn p2ppm0pr(self) -> crate::common::Reg<regs::Ppmpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0dccusize) as _) }
    }
    #[doc = "DCMIPP Pipex status Memory0 address register."]
    #[inline(always)]
    pub const fn p2stm0ar(self) -> crate::common::Reg<regs::M0ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0dd0usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 interrupt enable register."]
    #[inline(always)]
    pub const fn p2ier(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0df4usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 status register."]
    #[inline(always)]
    pub const fn p2sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0df8usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 interrupt clear register."]
    #[inline(always)]
    pub const fn p2fcr(self) -> crate::common::Reg<regs::Fcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0dfcusize) as _) }
    }
    #[doc = "DCMIPP Pipe2 current flow selection configuration register."]
    #[inline(always)]
    pub const fn p2cfscr(self) -> crate::common::Reg<regs::P2fscr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e04usize) as _) }
    }
    #[doc = "DCMIPP Pipex current flow control configuration register."]
    #[inline(always)]
    pub const fn p2cfctcr(self) -> crate::common::Reg<regs::Fctcr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f00usize) as _) }
    }
    #[doc = "DCMIPP Pipex current crop window start register."]
    #[inline(always)]
    pub const fn p2ccrstr(self) -> crate::common::Reg<regs::Crstr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f04usize) as _) }
    }
    #[doc = "DCMIPP Pipex current crop window size register."]
    #[inline(always)]
    pub const fn p2ccrszr(self) -> crate::common::Reg<regs::Crszr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f08usize) as _) }
    }
    #[doc = "DCMIPP Pipex current decimation register."]
    #[inline(always)]
    pub const fn p2cdccr(self) -> crate::common::Reg<regs::Dccr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f0cusize) as _) }
    }
    #[doc = "DCMIPP Pipex current downsize configuration register."]
    #[inline(always)]
    pub const fn p2cdscr(self) -> crate::common::Reg<regs::Dscr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f10usize) as _) }
    }
    #[doc = "DCMIPP Pipex current downsize ratio register."]
    #[inline(always)]
    pub const fn p2cdsrtior(self) -> crate::common::Reg<regs::Dsrtior, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f14usize) as _) }
    }
    #[doc = "DCMIPP Pipex current downsize destination size register."]
    #[inline(always)]
    pub const fn p2cdsszr(self) -> crate::common::Reg<regs::Dsszr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f18usize) as _) }
    }
    #[doc = "DCMIPP Pipex current common ROI configuration register."]
    #[inline(always)]
    pub const fn p2ccmricr(self) -> crate::common::Reg<regs::Cmricr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f20usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 current ROIx configuration registers (index 0 = ROI1)"]
    #[inline(always)]
    pub const fn p2cri(self, n: usize) -> Roi {
        assert!(n < 8usize);
        unsafe { Roi::from_ptr(self.ptr.wrapping_add(0x0f24usize + n * 8usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 current pixel packer configuration register."]
    #[inline(always)]
    pub const fn p2cppcr(self) -> crate::common::Reg<regs::Ppcr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fc0usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 current pixel packer Memory0 address register 1."]
    #[inline(always)]
    pub const fn p2cppm0ar1(self) -> crate::common::Reg<regs::M0ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fc4usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 current pixel packer Memory0 address register 2."]
    #[inline(always)]
    pub const fn p2cppm0ar2(self) -> crate::common::Reg<regs::M0ar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fc8usize) as _) }
    }
    #[doc = "DCMIPP Pipe2 current pixel packer Memory0 pitch register (documented in RM0486 section 39.14.133 and the shadow-register table, missing from the register map table)"]
    #[inline(always)]
    pub const fn p2cppm0pr(self) -> crate::common::Reg<regs::Ppmpr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fccusize) as _) }
    }
}
#[doc = "DCMIPP IP-Plug client registers"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ipc {
    ptr: *mut u8,
}
unsafe impl Send for Ipc {}
unsafe impl Sync for Ipc {}
impl Ipc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DCMIPP IP-Plug client x register 1"]
    #[inline(always)]
    pub const fn r1(self) -> crate::common::Reg<regs::Ipcr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "DCMIPP IP-Plug client x register 2"]
    #[inline(always)]
    pub const fn r2(self) -> crate::common::Reg<regs::Ipcr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "DCMIPP IP-Plug client x register 3"]
    #[inline(always)]
    pub const fn r3(self) -> crate::common::Reg<regs::Ipcr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
}
#[doc = "DCMIPP pipe ROIx configuration registers"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Roi {
    ptr: *mut u8,
}
unsafe impl Send for Roi {}
unsafe impl Sync for Roi {}
impl Roi {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DCMIPP ROIx configuration register 1"]
    #[inline(always)]
    pub const fn cr1(self) -> crate::common::Reg<regs::Ricr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "DCMIPP ROIx configuration register 2"]
    #[inline(always)]
    pub const fn cr2(self) -> crate::common::Reg<regs::Ricr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
pub mod regs {
    #[doc = "DCMIPP Pipex black level calibration control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Blccr(pub u32);
    impl Blccr {
        #[doc = "Black level calibration."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Black level calibration."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Black level calibration - Blue."]
        #[must_use]
        #[inline(always)]
        pub const fn blcb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Black level calibration - Blue."]
        #[inline(always)]
        pub const fn set_blcb(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Black level calibration - Green."]
        #[must_use]
        #[inline(always)]
        pub const fn blcg(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Black level calibration - Green."]
        #[inline(always)]
        pub const fn set_blcg(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Black level calibration - Red."]
        #[must_use]
        #[inline(always)]
        pub const fn blcr(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Black level calibration - Red."]
        #[inline(always)]
        pub const fn set_blcr(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Blccr {
        #[inline(always)]
        fn default() -> Blccr {
            Blccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Blccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Blccr")
                .field("enable", &self.enable())
                .field("blcb", &self.blcb())
                .field("blcg", &self.blcg())
                .field("blcr", &self.blcr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Blccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Blccr {{ enable: {=bool:?}, blcb: {=u8:?}, blcg: {=u8:?}, blcr: {=u8:?} }}",
                self.enable(),
                self.blcb(),
                self.blcg(),
                self.blcr()
            )
        }
    }
    #[doc = "DCMIPP Pipex bad pixel removal control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bprcr(pub u32);
    impl Bprcr {
        #[doc = "Bad pixel detection must be enabled only for raw Bayer flows, as it corrupts RGB flows."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Bad pixel detection must be enabled only for raw Bayer flows, as it corrupts RGB flows."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Strength (aggressiveness) of the bad pixel detection."]
        #[must_use]
        #[inline(always)]
        pub const fn strength(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x07;
            val as u8
        }
        #[doc = "Strength (aggressiveness) of the bad pixel detection."]
        #[inline(always)]
        pub const fn set_strength(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
        }
    }
    impl Default for Bprcr {
        #[inline(always)]
        fn default() -> Bprcr {
            Bprcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bprcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bprcr")
                .field("enable", &self.enable())
                .field("strength", &self.strength())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bprcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bprcr {{ enable: {=bool:?}, strength: {=u8:?} }}",
                self.enable(),
                self.strength()
            )
        }
    }
    #[doc = "DCMIPP Pipex ColorConv blue coefficient register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccbr1(pub u32);
    impl Ccbr1 {
        #[doc = "Coefficient row 3 column 1 of the matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn br(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Coefficient row 3 column 1 of the matrix."]
        #[inline(always)]
        pub const fn set_br(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Coefficient row 3 column 2 of the matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn bg(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x07ff;
            val as u16
        }
        #[doc = "Coefficient row 3 column 2 of the matrix."]
        #[inline(always)]
        pub const fn set_bg(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 16usize)) | (((val as u32) & 0x07ff) << 16usize);
        }
    }
    impl Default for Ccbr1 {
        #[inline(always)]
        fn default() -> Ccbr1 {
            Ccbr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccbr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccbr1")
                .field("br", &self.br())
                .field("bg", &self.bg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccbr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ccbr1 {{ br: {=u16:?}, bg: {=u16:?} }}", self.br(), self.bg())
        }
    }
    #[doc = "DCMIPP Pipex ColorConv blue coefficient register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccbr2(pub u32);
    impl Ccbr2 {
        #[doc = "Coefficient row 3 column 3 of the matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn bb(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Coefficient row 3 column 3 of the matrix."]
        #[inline(always)]
        pub const fn set_bb(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Coefficient row 3 of the added column (signed integer value)."]
        #[must_use]
        #[inline(always)]
        pub const fn ba(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Coefficient row 3 of the added column (signed integer value)."]
        #[inline(always)]
        pub const fn set_ba(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Ccbr2 {
        #[inline(always)]
        fn default() -> Ccbr2 {
            Ccbr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccbr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccbr2")
                .field("bb", &self.bb())
                .field("ba", &self.ba())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccbr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ccbr2 {{ bb: {=u16:?}, ba: {=u16:?} }}", self.bb(), self.ba())
        }
    }
    #[doc = "DCMIPP Pipex ColorConv configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cccr(pub u32);
    impl Cccr {
        #[doc = "Color conversion enable. 0: bypassed, 1: enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Color conversion enable. 0: bypassed, 1: enabled."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "output samples type used while CLAMP is activated."]
        #[must_use]
        #[inline(always)]
        pub const fn type_(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "output samples type used while CLAMP is activated."]
        #[inline(always)]
        pub const fn set_type_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Clamp the output samples."]
        #[must_use]
        #[inline(always)]
        pub const fn clamp(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Clamp the output samples."]
        #[inline(always)]
        pub const fn set_clamp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Cccr {
        #[inline(always)]
        fn default() -> Cccr {
            Cccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cccr")
                .field("enable", &self.enable())
                .field("type_", &self.type_())
                .field("clamp", &self.clamp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cccr {{ enable: {=bool:?}, type_: {=bool:?}, clamp: {=bool:?} }}",
                self.enable(),
                self.type_(),
                self.clamp()
            )
        }
    }
    #[doc = "DCMIPP Pipex ColorConv green coefficient register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccgr1(pub u32);
    impl Ccgr1 {
        #[doc = "Coefficient row 2 column 1 of the matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn gr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Coefficient row 2 column 1 of the matrix."]
        #[inline(always)]
        pub const fn set_gr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Coefficient row 2 column 2 of the matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn gg(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x07ff;
            val as u16
        }
        #[doc = "Coefficient row 2 column 2 of the matrix."]
        #[inline(always)]
        pub const fn set_gg(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 16usize)) | (((val as u32) & 0x07ff) << 16usize);
        }
    }
    impl Default for Ccgr1 {
        #[inline(always)]
        fn default() -> Ccgr1 {
            Ccgr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccgr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccgr1")
                .field("gr", &self.gr())
                .field("gg", &self.gg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ccgr1 {{ gr: {=u16:?}, gg: {=u16:?} }}", self.gr(), self.gg())
        }
    }
    #[doc = "DCMIPP Pipex ColorConv green coefficient register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccgr2(pub u32);
    impl Ccgr2 {
        #[doc = "Coefficient row 2 column 3 of the matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn gb(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Coefficient row 2 column 3 of the matrix."]
        #[inline(always)]
        pub const fn set_gb(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Coefficient row 2 of the added column (signed integer value)."]
        #[must_use]
        #[inline(always)]
        pub const fn ga(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Coefficient row 2 of the added column (signed integer value)."]
        #[inline(always)]
        pub const fn set_ga(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Ccgr2 {
        #[inline(always)]
        fn default() -> Ccgr2 {
            Ccgr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccgr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccgr2")
                .field("gb", &self.gb())
                .field("ga", &self.ga())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ccgr2 {{ gb: {=u16:?}, ga: {=u16:?} }}", self.gb(), self.ga())
        }
    }
    #[doc = "DCMIPP Pipex ColorConv red coefficient register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccrr1(pub u32);
    impl Ccrr1 {
        #[doc = "Coefficient row 1 column 1 of the matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn rr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Coefficient row 1 column 1 of the matrix."]
        #[inline(always)]
        pub const fn set_rr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Coefficient row 1 column 2 of the matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn rg(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x07ff;
            val as u16
        }
        #[doc = "Coefficient row 1 column 2 of the matrix."]
        #[inline(always)]
        pub const fn set_rg(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 16usize)) | (((val as u32) & 0x07ff) << 16usize);
        }
    }
    impl Default for Ccrr1 {
        #[inline(always)]
        fn default() -> Ccrr1 {
            Ccrr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccrr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccrr1")
                .field("rr", &self.rr())
                .field("rg", &self.rg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccrr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ccrr1 {{ rr: {=u16:?}, rg: {=u16:?} }}", self.rr(), self.rg())
        }
    }
    #[doc = "DCMIPP Pipex ColorConv red coefficient register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccrr2(pub u32);
    impl Ccrr2 {
        #[doc = "Coefficient row 1 column 3 of the matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn rb(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Coefficient row 1 column 3 of the matrix."]
        #[inline(always)]
        pub const fn set_rb(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Coefficient row 1 of the added column (signed integer value)."]
        #[must_use]
        #[inline(always)]
        pub const fn ra(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Coefficient row 1 of the added column (signed integer value)."]
        #[inline(always)]
        pub const fn set_ra(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Ccrr2 {
        #[inline(always)]
        fn default() -> Ccrr2 {
            Ccrr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccrr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccrr2")
                .field("rb", &self.rb())
                .field("ra", &self.ra())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccrr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ccrr2 {{ rb: {=u16:?}, ra: {=u16:?} }}", self.rb(), self.ra())
        }
    }
    #[doc = "DCMIPP common configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmcr(pub u32);
    impl Cmcr {
        #[doc = "input selection."]
        #[must_use]
        #[inline(always)]
        pub const fn insel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "input selection."]
        #[inline(always)]
        pub const fn set_insel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Pipe selection for the frame counter."]
        #[must_use]
        #[inline(always)]
        pub const fn psfc(&self) -> super::vals::Psfc {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Psfc::from_bits(val as u8)
        }
        #[doc = "Pipe selection for the frame counter."]
        #[inline(always)]
        pub const fn set_psfc(&mut self, val: super::vals::Psfc) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "Clear frame counter."]
        #[must_use]
        #[inline(always)]
        pub const fn cfc(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Clear frame counter."]
        #[inline(always)]
        pub const fn set_cfc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Swap R/U and B/V."]
        #[must_use]
        #[inline(always)]
        pub const fn swaprb(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Swap R/U and B/V."]
        #[inline(always)]
        pub const fn set_swaprb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Cmcr {
        #[inline(always)]
        fn default() -> Cmcr {
            Cmcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cmcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmcr")
                .field("insel", &self.insel())
                .field("psfc", &self.psfc())
                .field("cfc", &self.cfc())
                .field("swaprb", &self.swaprb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmcr {{ insel: {=bool:?}, psfc: {:?}, cfc: {=bool:?}, swaprb: {=bool:?} }}",
                self.insel(),
                self.psfc(),
                self.cfc(),
                self.swaprb()
            )
        }
    }
    #[doc = "DCMIPP common interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmfcr(pub u32);
    impl Cmfcr {
        #[doc = "AXI transfer error interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn catxerrf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "AXI transfer error interrupt status clear."]
        #[inline(always)]
        pub const fn set_catxerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Synchronization error interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cprerrf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization error interrupt status clear."]
        #[inline(always)]
        pub const fn set_cprerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Multi-line capture complete interrupt status clear for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn clinef(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 8usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Multi-line capture complete interrupt status clear for pipe n"]
        #[inline(always)]
        pub const fn set_clinef(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 8usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Frame capture complete interrupt status clear for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn cframef(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 9usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Frame capture complete interrupt status clear for pipe n"]
        #[inline(always)]
        pub const fn set_cframef(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 9usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Vertical synchronization interrupt status clear for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn cvsyncf(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 10usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Vertical synchronization interrupt status clear for pipe n"]
        #[inline(always)]
        pub const fn set_cvsyncf(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 10usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "limit interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cp0limitf(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "limit interrupt status clear."]
        #[inline(always)]
        pub const fn set_cp0limitf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Overrun interrupt status clear for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn covrf(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 15usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Overrun interrupt status clear for pipe n"]
        #[inline(always)]
        pub const fn set_covrf(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 15usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cmfcr {
        #[inline(always)]
        fn default() -> Cmfcr {
            Cmfcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cmfcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmfcr")
                .field("catxerrf", &self.catxerrf())
                .field("cprerrf", &self.cprerrf())
                .field("clinef[0]", &self.clinef(0usize))
                .field("clinef[1]", &self.clinef(1usize))
                .field("clinef[2]", &self.clinef(2usize))
                .field("cframef[0]", &self.cframef(0usize))
                .field("cframef[1]", &self.cframef(1usize))
                .field("cframef[2]", &self.cframef(2usize))
                .field("cvsyncf[0]", &self.cvsyncf(0usize))
                .field("cvsyncf[1]", &self.cvsyncf(1usize))
                .field("cvsyncf[2]", &self.cvsyncf(2usize))
                .field("cp0limitf", &self.cp0limitf())
                .field("covrf[0]", &self.covrf(0usize))
                .field("covrf[1]", &self.covrf(1usize))
                .field("covrf[2]", &self.covrf(2usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmfcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmfcr {{ catxerrf: {=bool:?}, cprerrf: {=bool:?}, clinef[0]: {=bool:?}, clinef[1]: {=bool:?}, clinef[2]: {=bool:?}, cframef[0]: {=bool:?}, cframef[1]: {=bool:?}, cframef[2]: {=bool:?}, cvsyncf[0]: {=bool:?}, cvsyncf[1]: {=bool:?}, cvsyncf[2]: {=bool:?}, cp0limitf: {=bool:?}, covrf[0]: {=bool:?}, covrf[1]: {=bool:?}, covrf[2]: {=bool:?} }}",
                self.catxerrf(),
                self.cprerrf(),
                self.clinef(0usize),
                self.clinef(1usize),
                self.clinef(2usize),
                self.cframef(0usize),
                self.cframef(1usize),
                self.cframef(2usize),
                self.cvsyncf(0usize),
                self.cvsyncf(1usize),
                self.cvsyncf(2usize),
                self.cp0limitf(),
                self.covrf(0usize),
                self.covrf(1usize),
                self.covrf(2usize)
            )
        }
    }
    #[doc = "DCMIPP common frame counter register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmfrcr(pub u32);
    impl Cmfrcr {
        #[doc = "Frame counter, read-only, loops around."]
        #[must_use]
        #[inline(always)]
        pub const fn frmcnt(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Frame counter, read-only, loops around."]
        #[inline(always)]
        pub const fn set_frmcnt(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Cmfrcr {
        #[inline(always)]
        fn default() -> Cmfrcr {
            Cmfrcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cmfrcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmfrcr").field("frmcnt", &self.frmcnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmfrcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cmfrcr {{ frmcnt: {=u32:?} }}", self.frmcnt())
        }
    }
    #[doc = "DCMIPP common interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmier(pub u32);
    impl Cmier {
        #[doc = "AXI transfer error interrupt enable for IPPLUG."]
        #[must_use]
        #[inline(always)]
        pub const fn atxerrie(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "AXI transfer error interrupt enable for IPPLUG."]
        #[inline(always)]
        pub const fn set_atxerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Synchronization error interrupt enable for the parallel interface."]
        #[must_use]
        #[inline(always)]
        pub const fn prerrie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization error interrupt enable for the parallel interface."]
        #[inline(always)]
        pub const fn set_prerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Multi-line capture complete interrupt enable for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn lineie(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 8usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Multi-line capture complete interrupt enable for pipe n"]
        #[inline(always)]
        pub const fn set_lineie(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 8usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Frame capture complete interrupt enable for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn frameie(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 9usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Frame capture complete interrupt enable for pipe n"]
        #[inline(always)]
        pub const fn set_frameie(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 9usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Vertical sync interrupt enable for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn vsyncie(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 10usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Vertical sync interrupt enable for pipe n"]
        #[inline(always)]
        pub const fn set_vsyncie(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 10usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Limit interrupt enable for Pipe0."]
        #[must_use]
        #[inline(always)]
        pub const fn p0limitie(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Limit interrupt enable for Pipe0."]
        #[inline(always)]
        pub const fn set_p0limitie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Overrun interrupt enable for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn ovrie(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 15usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Overrun interrupt enable for pipe n"]
        #[inline(always)]
        pub const fn set_ovrie(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 15usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cmier {
        #[inline(always)]
        fn default() -> Cmier {
            Cmier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cmier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmier")
                .field("atxerrie", &self.atxerrie())
                .field("prerrie", &self.prerrie())
                .field("lineie[0]", &self.lineie(0usize))
                .field("lineie[1]", &self.lineie(1usize))
                .field("lineie[2]", &self.lineie(2usize))
                .field("frameie[0]", &self.frameie(0usize))
                .field("frameie[1]", &self.frameie(1usize))
                .field("frameie[2]", &self.frameie(2usize))
                .field("vsyncie[0]", &self.vsyncie(0usize))
                .field("vsyncie[1]", &self.vsyncie(1usize))
                .field("vsyncie[2]", &self.vsyncie(2usize))
                .field("p0limitie", &self.p0limitie())
                .field("ovrie[0]", &self.ovrie(0usize))
                .field("ovrie[1]", &self.ovrie(1usize))
                .field("ovrie[2]", &self.ovrie(2usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmier {{ atxerrie: {=bool:?}, prerrie: {=bool:?}, lineie[0]: {=bool:?}, lineie[1]: {=bool:?}, lineie[2]: {=bool:?}, frameie[0]: {=bool:?}, frameie[1]: {=bool:?}, frameie[2]: {=bool:?}, vsyncie[0]: {=bool:?}, vsyncie[1]: {=bool:?}, vsyncie[2]: {=bool:?}, p0limitie: {=bool:?}, ovrie[0]: {=bool:?}, ovrie[1]: {=bool:?}, ovrie[2]: {=bool:?} }}",
                self.atxerrie(),
                self.prerrie(),
                self.lineie(0usize),
                self.lineie(1usize),
                self.lineie(2usize),
                self.frameie(0usize),
                self.frameie(1usize),
                self.frameie(2usize),
                self.vsyncie(0usize),
                self.vsyncie(1usize),
                self.vsyncie(2usize),
                self.p0limitie(),
                self.ovrie(0usize),
                self.ovrie(1usize),
                self.ovrie(2usize)
            )
        }
    }
    #[doc = "DCMIPP Pipex common ROI configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmricr(pub u32);
    impl Cmricr {
        #[doc = "Region of interest line size width."]
        #[must_use]
        #[inline(always)]
        pub const fn roilsz(&self) -> super::vals::Roilsz {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Roilsz::from_bits(val as u8)
        }
        #[doc = "Region of interest line size width."]
        #[inline(always)]
        pub const fn set_roilsz(&mut self, val: super::vals::Roilsz) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Region of interest n+1 enable"]
        #[must_use]
        #[inline(always)]
        pub const fn roien(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Region of interest n+1 enable"]
        #[inline(always)]
        pub const fn set_roien(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cmricr {
        #[inline(always)]
        fn default() -> Cmricr {
            Cmricr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cmricr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmricr")
                .field("roilsz", &self.roilsz())
                .field("roien[0]", &self.roien(0usize))
                .field("roien[1]", &self.roien(1usize))
                .field("roien[2]", &self.roien(2usize))
                .field("roien[3]", &self.roien(3usize))
                .field("roien[4]", &self.roien(4usize))
                .field("roien[5]", &self.roien(5usize))
                .field("roien[6]", &self.roien(6usize))
                .field("roien[7]", &self.roien(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmricr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmricr {{ roilsz: {:?}, roien[0]: {=bool:?}, roien[1]: {=bool:?}, roien[2]: {=bool:?}, roien[3]: {=bool:?}, roien[4]: {=bool:?}, roien[5]: {=bool:?}, roien[6]: {=bool:?}, roien[7]: {=bool:?} }}",
                self.roilsz(),
                self.roien(0usize),
                self.roien(1usize),
                self.roien(2usize),
                self.roien(3usize),
                self.roien(4usize),
                self.roien(5usize),
                self.roien(6usize),
                self.roien(7usize)
            )
        }
    }
    #[doc = "DCMIPP common status register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmsr1(pub u32);
    impl Cmsr1 {
        #[doc = "This bit gives the state of the HSYNC pin with the correct programmed polarity on the parallel interface if ENABLE bit is set into the DCMIPP_PRCR register and if the pixel clock is received. It is set during the blanking period whatever the polarity selected in HPOL bit of the DCMIPP_PRCR register, and cleared otherwise."]
        #[must_use]
        #[inline(always)]
        pub const fn prhsync(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "This bit gives the state of the HSYNC pin with the correct programmed polarity on the parallel interface if ENABLE bit is set into the DCMIPP_PRCR register and if the pixel clock is received. It is set during the blanking period whatever the polarity selected in HPOL bit of the DCMIPP_PRCR register, and cleared otherwise."]
        #[inline(always)]
        pub const fn set_prhsync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "This bit gives the state of the VSYNC pin with the correct programmed polarity on the parallel interface if ENABLE bit is set into the DCMIPP_PRCR register and if the pixel clock is received. It is set during the blanking period whatever the polarity selected in VPOL bit of the DCMIPP_PRCR register, and cleared otherwise."]
        #[must_use]
        #[inline(always)]
        pub const fn prvsync(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "This bit gives the state of the VSYNC pin with the correct programmed polarity on the parallel interface if ENABLE bit is set into the DCMIPP_PRCR register and if the pixel clock is received. It is set during the blanking period whatever the polarity selected in VPOL bit of the DCMIPP_PRCR register, and cleared otherwise."]
        #[inline(always)]
        pub const fn set_prvsync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Last line LSB bit, sampled at frame capture complete event, for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn lstline(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 8usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Last line LSB bit, sampled at frame capture complete event, for pipe n"]
        #[inline(always)]
        pub const fn set_lstline(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 8usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Last frame LSB bit, sampled at frame capture complete event, for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn lstfrm(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 9usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Last frame LSB bit, sampled at frame capture complete event, for pipe n"]
        #[inline(always)]
        pub const fn set_lstfrm(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 9usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Active frame capture (active from start-of-frame to frame complete) for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn cptact(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 15usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Active frame capture (active from start-of-frame to frame complete) for pipe n"]
        #[inline(always)]
        pub const fn set_cptact(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 15usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cmsr1 {
        #[inline(always)]
        fn default() -> Cmsr1 {
            Cmsr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cmsr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmsr1")
                .field("prhsync", &self.prhsync())
                .field("prvsync", &self.prvsync())
                .field("lstline[0]", &self.lstline(0usize))
                .field("lstline[1]", &self.lstline(1usize))
                .field("lstline[2]", &self.lstline(2usize))
                .field("lstfrm[0]", &self.lstfrm(0usize))
                .field("lstfrm[1]", &self.lstfrm(1usize))
                .field("lstfrm[2]", &self.lstfrm(2usize))
                .field("cptact[0]", &self.cptact(0usize))
                .field("cptact[1]", &self.cptact(1usize))
                .field("cptact[2]", &self.cptact(2usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmsr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmsr1 {{ prhsync: {=bool:?}, prvsync: {=bool:?}, lstline[0]: {=bool:?}, lstline[1]: {=bool:?}, lstline[2]: {=bool:?}, lstfrm[0]: {=bool:?}, lstfrm[1]: {=bool:?}, lstfrm[2]: {=bool:?}, cptact[0]: {=bool:?}, cptact[1]: {=bool:?}, cptact[2]: {=bool:?} }}",
                self.prhsync(),
                self.prvsync(),
                self.lstline(0usize),
                self.lstline(1usize),
                self.lstline(2usize),
                self.lstfrm(0usize),
                self.lstfrm(1usize),
                self.lstfrm(2usize),
                self.cptact(0usize),
                self.cptact(1usize),
                self.cptact(2usize)
            )
        }
    }
    #[doc = "DCMIPP common status register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmsr2(pub u32);
    impl Cmsr2 {
        #[doc = "AXI transfer error interrupt status flag for the IPPLUG."]
        #[must_use]
        #[inline(always)]
        pub const fn atxerrf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "AXI transfer error interrupt status flag for the IPPLUG."]
        #[inline(always)]
        pub const fn set_atxerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Synchronization error raw interrupt status for the parallel interface."]
        #[must_use]
        #[inline(always)]
        pub const fn prerrf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization error raw interrupt status for the parallel interface."]
        #[inline(always)]
        pub const fn set_prerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Multi-line capture completed raw interrupt status for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn linef(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 8usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Multi-line capture completed raw interrupt status for pipe n"]
        #[inline(always)]
        pub const fn set_linef(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 8usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Frame capture completed raw interrupt status for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn framef(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 9usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Frame capture completed raw interrupt status for pipe n"]
        #[inline(always)]
        pub const fn set_framef(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 9usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Vertical synchronization raw interrupt status for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn vsyncf(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 10usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Vertical synchronization raw interrupt status for pipe n"]
        #[inline(always)]
        pub const fn set_vsyncf(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 10usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Limit raw interrupt status for Pipe0."]
        #[must_use]
        #[inline(always)]
        pub const fn p0limitf(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Limit raw interrupt status for Pipe0."]
        #[inline(always)]
        pub const fn set_p0limitf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Overrun raw interrupt status for pipe n"]
        #[must_use]
        #[inline(always)]
        pub const fn ovrf(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 15usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Overrun raw interrupt status for pipe n"]
        #[inline(always)]
        pub const fn set_ovrf(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 15usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cmsr2 {
        #[inline(always)]
        fn default() -> Cmsr2 {
            Cmsr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cmsr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmsr2")
                .field("atxerrf", &self.atxerrf())
                .field("prerrf", &self.prerrf())
                .field("linef[0]", &self.linef(0usize))
                .field("linef[1]", &self.linef(1usize))
                .field("linef[2]", &self.linef(2usize))
                .field("framef[0]", &self.framef(0usize))
                .field("framef[1]", &self.framef(1usize))
                .field("framef[2]", &self.framef(2usize))
                .field("vsyncf[0]", &self.vsyncf(0usize))
                .field("vsyncf[1]", &self.vsyncf(1usize))
                .field("vsyncf[2]", &self.vsyncf(2usize))
                .field("p0limitf", &self.p0limitf())
                .field("ovrf[0]", &self.ovrf(0usize))
                .field("ovrf[1]", &self.ovrf(1usize))
                .field("ovrf[2]", &self.ovrf(2usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmsr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmsr2 {{ atxerrf: {=bool:?}, prerrf: {=bool:?}, linef[0]: {=bool:?}, linef[1]: {=bool:?}, linef[2]: {=bool:?}, framef[0]: {=bool:?}, framef[1]: {=bool:?}, framef[2]: {=bool:?}, vsyncf[0]: {=bool:?}, vsyncf[1]: {=bool:?}, vsyncf[2]: {=bool:?}, p0limitf: {=bool:?}, ovrf[0]: {=bool:?}, ovrf[1]: {=bool:?}, ovrf[2]: {=bool:?} }}",
                self.atxerrf(),
                self.prerrf(),
                self.linef(0usize),
                self.linef(1usize),
                self.linef(2usize),
                self.framef(0usize),
                self.framef(1usize),
                self.framef(2usize),
                self.vsyncf(0usize),
                self.vsyncf(1usize),
                self.vsyncf(2usize),
                self.p0limitf(),
                self.ovrf(0usize),
                self.ovrf(1usize),
                self.ovrf(2usize)
            )
        }
    }
    #[doc = "DCMIPP Pipex stat/crop start register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crstr(pub u32);
    impl Crstr {
        #[doc = "Horizontal start, from 0 to 4094 words wide."]
        #[must_use]
        #[inline(always)]
        pub const fn hstart(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Horizontal start, from 0 to 4094 words wide."]
        #[inline(always)]
        pub const fn set_hstart(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Vertical start, from 0 to 4094 pixels high."]
        #[must_use]
        #[inline(always)]
        pub const fn vstart(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Vertical start, from 0 to 4094 pixels high."]
        #[inline(always)]
        pub const fn set_vstart(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Crstr {
        #[inline(always)]
        fn default() -> Crstr {
            Crstr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Crstr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Crstr")
                .field("hstart", &self.hstart())
                .field("vstart", &self.vstart())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Crstr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Crstr {{ hstart: {=u16:?}, vstart: {=u16:?} }}",
                self.hstart(),
                self.vstart()
            )
        }
    }
    #[doc = "DCMIPP Pipex crop window size register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crszr(pub u32);
    impl Crszr {
        #[doc = "Horizontal size, from 0 to 4094 pixels wide. If the value is maintained at 0 when enabling the crop by means of the ENABLE bit, the value is forced internally at 0xFFE, which is the maximum value."]
        #[must_use]
        #[inline(always)]
        pub const fn hsize(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Horizontal size, from 0 to 4094 pixels wide. If the value is maintained at 0 when enabling the crop by means of the ENABLE bit, the value is forced internally at 0xFFE, which is the maximum value."]
        #[inline(always)]
        pub const fn set_hsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high. If the value is maintained at 0 when enabling the crop thanks to the ENABLE bit, the value is forced internally at 0xFFE, which is the maximum value."]
        #[must_use]
        #[inline(always)]
        pub const fn vsize(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high. If the value is maintained at 0 when enabling the crop thanks to the ENABLE bit, the value is forced internally at 0xFFE, which is the maximum value."]
        #[inline(always)]
        pub const fn set_vsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
        #[doc = "Crop enable. 0: bypass, all pixels are transmitted, 1: only the rectangle defined by HSTART, VSTART, HSIZE, VSIZE is transmitted."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Crop enable. 0: bypass, all pixels are transmitted, 1: only the rectangle defined by HSTART, VSTART, HSIZE, VSIZE is transmitted."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Crszr {
        #[inline(always)]
        fn default() -> Crszr {
            Crszr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Crszr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Crszr")
                .field("hsize", &self.hsize())
                .field("vsize", &self.vsize())
                .field("enable", &self.enable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Crszr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Crszr {{ hsize: {=u16:?}, vsize: {=u16:?}, enable: {=bool:?} }}",
                self.hsize(),
                self.vsize(),
                self.enable()
            )
        }
    }
    #[doc = "DCMIPP Pipex current statistics 1 control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cstcr(pub u32);
    impl Cstcr {
        #[doc = "Current statistics enable. 0: statistics are not accumulated, 1: statistics are accumulated."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Current statistics enable. 0: statistics are not accumulated, 1: statistics are accumulated."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Current bin definition."]
        #[must_use]
        #[inline(always)]
        pub const fn bins(&self) -> u8 {
            let val = (self.0 >> 2usize) & 0x03;
            val as u8
        }
        #[doc = "Current bin definition."]
        #[inline(always)]
        pub const fn set_bins(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
        }
        #[doc = "Current source of statistics."]
        #[must_use]
        #[inline(always)]
        pub const fn src(&self) -> super::vals::Statsrc {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Statsrc::from_bits(val as u8)
        }
        #[doc = "Current source of statistics."]
        #[inline(always)]
        pub const fn set_src(&mut self, val: super::vals::Statsrc) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Current statistics mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Current statistics mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Current accumulation result, divided by 256."]
        #[must_use]
        #[inline(always)]
        pub const fn accu(&self) -> u32 {
            let val = (self.0 >> 8usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Current accumulation result, divided by 256."]
        #[inline(always)]
        pub const fn set_accu(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 8usize)) | (((val as u32) & 0x00ff_ffff) << 8usize);
        }
    }
    impl Default for Cstcr {
        #[inline(always)]
        fn default() -> Cstcr {
            Cstcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cstcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cstcr")
                .field("enable", &self.enable())
                .field("bins", &self.bins())
                .field("src", &self.src())
                .field("mode", &self.mode())
                .field("accu", &self.accu())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cstcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cstcr {{ enable: {=bool:?}, bins: {=u8:?}, src: {:?}, mode: {=bool:?}, accu: {=u32:?} }}",
                self.enable(),
                self.bins(),
                self.src(),
                self.mode(),
                self.accu()
            )
        }
    }
    #[doc = "DCMIPP Pipex contrast control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctcr1(pub u32);
    impl Ctcr1 {
        #[doc = "Contrast enhancement enable. 0: bypass, pixels are forwarded idle, 1: contrast enhancement is applied on pixels."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Contrast enhancement enable. 0: bypass, pixels are forwarded idle, 1: contrast enhancement is applied on pixels."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Luminance increase for input luminance of 0 (increase is idle with LUMx = 16)."]
        #[must_use]
        #[inline(always)]
        pub const fn lum0(&self) -> u8 {
            let val = (self.0 >> 9usize) & 0x3f;
            val as u8
        }
        #[doc = "Luminance increase for input luminance of 0 (increase is idle with LUMx = 16)."]
        #[inline(always)]
        pub const fn set_lum0(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 9usize)) | (((val as u32) & 0x3f) << 9usize);
        }
    }
    impl Default for Ctcr1 {
        #[inline(always)]
        fn default() -> Ctcr1 {
            Ctcr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ctcr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ctcr1")
                .field("enable", &self.enable())
                .field("lum0", &self.lum0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctcr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctcr1 {{ enable: {=bool:?}, lum0: {=u8:?} }}",
                self.enable(),
                self.lum0()
            )
        }
    }
    #[doc = "DCMIPP Pipex contrast control register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctcr2(pub u32);
    impl Ctcr2 {
        #[doc = "Luminance increase for input luminance of 128 (increase is idle with LUMx = 16)."]
        #[must_use]
        #[inline(always)]
        pub const fn lum4(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x3f;
            val as u8
        }
        #[doc = "Luminance increase for input luminance of 128 (increase is idle with LUMx = 16)."]
        #[inline(always)]
        pub const fn set_lum4(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 1usize)) | (((val as u32) & 0x3f) << 1usize);
        }
        #[doc = "Luminance increase for input luminance of 96 (increase is idle with LUMx = 16)."]
        #[must_use]
        #[inline(always)]
        pub const fn lum3(&self) -> u8 {
            let val = (self.0 >> 9usize) & 0x3f;
            val as u8
        }
        #[doc = "Luminance increase for input luminance of 96 (increase is idle with LUMx = 16)."]
        #[inline(always)]
        pub const fn set_lum3(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 9usize)) | (((val as u32) & 0x3f) << 9usize);
        }
        #[doc = "Luminance increase for input luminance of 64 (increase is idle with LUMx = 16)."]
        #[must_use]
        #[inline(always)]
        pub const fn lum2(&self) -> u8 {
            let val = (self.0 >> 17usize) & 0x3f;
            val as u8
        }
        #[doc = "Luminance increase for input luminance of 64 (increase is idle with LUMx = 16)."]
        #[inline(always)]
        pub const fn set_lum2(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 17usize)) | (((val as u32) & 0x3f) << 17usize);
        }
        #[doc = "Luminance increase for input luminance of 32 (increase is idle with LUMx = 16)."]
        #[must_use]
        #[inline(always)]
        pub const fn lum1(&self) -> u8 {
            let val = (self.0 >> 25usize) & 0x3f;
            val as u8
        }
        #[doc = "Luminance increase for input luminance of 32 (increase is idle with LUMx = 16)."]
        #[inline(always)]
        pub const fn set_lum1(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 25usize)) | (((val as u32) & 0x3f) << 25usize);
        }
    }
    impl Default for Ctcr2 {
        #[inline(always)]
        fn default() -> Ctcr2 {
            Ctcr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ctcr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ctcr2")
                .field("lum4", &self.lum4())
                .field("lum3", &self.lum3())
                .field("lum2", &self.lum2())
                .field("lum1", &self.lum1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctcr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctcr2 {{ lum4: {=u8:?}, lum3: {=u8:?}, lum2: {=u8:?}, lum1: {=u8:?} }}",
                self.lum4(),
                self.lum3(),
                self.lum2(),
                self.lum1()
            )
        }
    }
    #[doc = "DCMIPP Pipex contrast control register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctcr3(pub u32);
    impl Ctcr3 {
        #[doc = "Luminance increase for input luminance of 256 (increase is idle with LUMx = 16)."]
        #[must_use]
        #[inline(always)]
        pub const fn lum8(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x3f;
            val as u8
        }
        #[doc = "Luminance increase for input luminance of 256 (increase is idle with LUMx = 16)."]
        #[inline(always)]
        pub const fn set_lum8(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 1usize)) | (((val as u32) & 0x3f) << 1usize);
        }
        #[doc = "Luminance increase for input luminance of 224 (increase is idle with LUMx = 16)."]
        #[must_use]
        #[inline(always)]
        pub const fn lum7(&self) -> u8 {
            let val = (self.0 >> 9usize) & 0x3f;
            val as u8
        }
        #[doc = "Luminance increase for input luminance of 224 (increase is idle with LUMx = 16)."]
        #[inline(always)]
        pub const fn set_lum7(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 9usize)) | (((val as u32) & 0x3f) << 9usize);
        }
        #[doc = "Luminance increase for input luminance of 192 (increase is idle with LUMx = 16)."]
        #[must_use]
        #[inline(always)]
        pub const fn lum6(&self) -> u8 {
            let val = (self.0 >> 17usize) & 0x3f;
            val as u8
        }
        #[doc = "Luminance increase for input luminance of 192 (increase is idle with LUMx = 16)."]
        #[inline(always)]
        pub const fn set_lum6(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 17usize)) | (((val as u32) & 0x3f) << 17usize);
        }
        #[doc = "Luminance increase for input luminance of 160 (increase is idle with LUMx = 16)."]
        #[must_use]
        #[inline(always)]
        pub const fn lum5(&self) -> u8 {
            let val = (self.0 >> 25usize) & 0x3f;
            val as u8
        }
        #[doc = "Luminance increase for input luminance of 160 (increase is idle with LUMx = 16)."]
        #[inline(always)]
        pub const fn set_lum5(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 25usize)) | (((val as u32) & 0x3f) << 25usize);
        }
    }
    impl Default for Ctcr3 {
        #[inline(always)]
        fn default() -> Ctcr3 {
            Ctcr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ctcr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ctcr3")
                .field("lum8", &self.lum8())
                .field("lum7", &self.lum7())
                .field("lum6", &self.lum6())
                .field("lum5", &self.lum5())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctcr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctcr3 {{ lum8: {=u8:?}, lum7: {=u8:?}, lum6: {=u8:?}, lum5: {=u8:?} }}",
                self.lum8(),
                self.lum7(),
                self.lum6(),
                self.lum5()
            )
        }
    }
    #[doc = "DCMIPP Pipex decimation register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dccr(pub u32);
    impl Dccr {
        #[doc = "Decimation enable. 0: bypass, all pixels are transmitted, 1: one pixel every 1, 2, 4 or 8 in H and V is transmitted, following HDEC and VDEC."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Decimation enable. 0: bypass, all pixels are transmitted, 1: one pixel every 1, 2, 4 or 8 in H and V is transmitted, following HDEC and VDEC."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Horizontal decimation ratio."]
        #[must_use]
        #[inline(always)]
        pub const fn hdec(&self) -> super::vals::Dec {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Dec::from_bits(val as u8)
        }
        #[doc = "Horizontal decimation ratio."]
        #[inline(always)]
        pub const fn set_hdec(&mut self, val: super::vals::Dec) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "Vertical decimation ratio."]
        #[must_use]
        #[inline(always)]
        pub const fn vdec(&self) -> super::vals::Dec {
            let val = (self.0 >> 3usize) & 0x03;
            super::vals::Dec::from_bits(val as u8)
        }
        #[doc = "Vertical decimation ratio."]
        #[inline(always)]
        pub const fn set_vdec(&mut self, val: super::vals::Dec) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
        }
    }
    impl Default for Dccr {
        #[inline(always)]
        fn default() -> Dccr {
            Dccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dccr")
                .field("enable", &self.enable())
                .field("hdec", &self.hdec())
                .field("vdec", &self.vdec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dccr {{ enable: {=bool:?}, hdec: {:?}, vdec: {:?} }}",
                self.enable(),
                self.hdec(),
                self.vdec()
            )
        }
    }
    #[doc = "DCMIPP Pipex downsize configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dscr(pub u32);
    impl Dscr {
        #[doc = "Horizontal division factor, from 128 (8x) to 1023 (1x)."]
        #[must_use]
        #[inline(always)]
        pub const fn hdiv(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Horizontal division factor, from 128 (8x) to 1023 (1x)."]
        #[inline(always)]
        pub const fn set_hdiv(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Vertical division factor, from 128 (8x) to 1023 (1x)."]
        #[must_use]
        #[inline(always)]
        pub const fn vdiv(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Vertical division factor, from 128 (8x) to 1023 (1x)."]
        #[inline(always)]
        pub const fn set_vdiv(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
        #[doc = "Downsize enable. 0: down scaler is bypassed, 1: down scaler is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Downsize enable. 0: down scaler is bypassed, 1: down scaler is enabled."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Dscr {
        #[inline(always)]
        fn default() -> Dscr {
            Dscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dscr")
                .field("hdiv", &self.hdiv())
                .field("vdiv", &self.vdiv())
                .field("enable", &self.enable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dscr {{ hdiv: {=u16:?}, vdiv: {=u16:?}, enable: {=bool:?} }}",
                self.hdiv(),
                self.vdiv(),
                self.enable()
            )
        }
    }
    #[doc = "DCMIPP Pipex downsize ratio register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dsrtior(pub u32);
    impl Dsrtior {
        #[doc = "Horizontal ratio, from 8192 (1x) to 65535 (8x)."]
        #[must_use]
        #[inline(always)]
        pub const fn hratio(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Horizontal ratio, from 8192 (1x) to 65535 (8x)."]
        #[inline(always)]
        pub const fn set_hratio(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Vertical ratio, from 8192 (1x) to 65535 (8x)."]
        #[must_use]
        #[inline(always)]
        pub const fn vratio(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Vertical ratio, from 8192 (1x) to 65535 (8x)."]
        #[inline(always)]
        pub const fn set_vratio(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Dsrtior {
        #[inline(always)]
        fn default() -> Dsrtior {
            Dsrtior(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dsrtior {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dsrtior")
                .field("hratio", &self.hratio())
                .field("vratio", &self.vratio())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dsrtior {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dsrtior {{ hratio: {=u16:?}, vratio: {=u16:?} }}",
                self.hratio(),
                self.vratio()
            )
        }
    }
    #[doc = "DCMIPP Pipex downsize destination size register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dsszr(pub u32);
    impl Dsszr {
        #[doc = "Horizontal size, from 0 to 4094 pixels wide."]
        #[must_use]
        #[inline(always)]
        pub const fn hsize(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Horizontal size, from 0 to 4094 pixels wide."]
        #[inline(always)]
        pub const fn set_hsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high."]
        #[must_use]
        #[inline(always)]
        pub const fn vsize(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high."]
        #[inline(always)]
        pub const fn set_vsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Dsszr {
        #[inline(always)]
        fn default() -> Dsszr {
            Dsszr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dsszr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dsszr")
                .field("hsize", &self.hsize())
                .field("vsize", &self.vsize())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dsszr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dsszr {{ hsize: {=u16:?}, vsize: {=u16:?} }}",
                self.hsize(),
                self.vsize()
            )
        }
    }
    #[doc = "DCMIPP Pipex exposure control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Excr1(pub u32);
    impl Excr1 {
        #[doc = "Exposure control (multiplication and shift) of all red, green and blue."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Exposure control (multiplication and shift) of all red, green and blue."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Exposure multiplier - Red."]
        #[must_use]
        #[inline(always)]
        pub const fn multr(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0xff;
            val as u8
        }
        #[doc = "Exposure multiplier - Red."]
        #[inline(always)]
        pub const fn set_multr(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 20usize)) | (((val as u32) & 0xff) << 20usize);
        }
        #[doc = "Exposure shift - Red."]
        #[must_use]
        #[inline(always)]
        pub const fn shfr(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x07;
            val as u8
        }
        #[doc = "Exposure shift - Red."]
        #[inline(always)]
        pub const fn set_shfr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val as u32) & 0x07) << 28usize);
        }
    }
    impl Default for Excr1 {
        #[inline(always)]
        fn default() -> Excr1 {
            Excr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Excr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Excr1")
                .field("enable", &self.enable())
                .field("multr", &self.multr())
                .field("shfr", &self.shfr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Excr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Excr1 {{ enable: {=bool:?}, multr: {=u8:?}, shfr: {=u8:?} }}",
                self.enable(),
                self.multr(),
                self.shfr()
            )
        }
    }
    #[doc = "DCMIPP Pipex exposure control register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Excr2(pub u32);
    impl Excr2 {
        #[doc = "Exposure multiplier - Blue."]
        #[must_use]
        #[inline(always)]
        pub const fn multb(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0xff;
            val as u8
        }
        #[doc = "Exposure multiplier - Blue."]
        #[inline(always)]
        pub const fn set_multb(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 4usize)) | (((val as u32) & 0xff) << 4usize);
        }
        #[doc = "Exposure shift - Blue."]
        #[must_use]
        #[inline(always)]
        pub const fn shfb(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Exposure shift - Blue."]
        #[inline(always)]
        pub const fn set_shfb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Exposure multiplier - Green."]
        #[must_use]
        #[inline(always)]
        pub const fn multg(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0xff;
            val as u8
        }
        #[doc = "Exposure multiplier - Green."]
        #[inline(always)]
        pub const fn set_multg(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 20usize)) | (((val as u32) & 0xff) << 20usize);
        }
        #[doc = "Exposure shift - Green."]
        #[must_use]
        #[inline(always)]
        pub const fn shfg(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x07;
            val as u8
        }
        #[doc = "Exposure shift - Green."]
        #[inline(always)]
        pub const fn set_shfg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val as u32) & 0x07) << 28usize);
        }
    }
    impl Default for Excr2 {
        #[inline(always)]
        fn default() -> Excr2 {
            Excr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Excr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Excr2")
                .field("multb", &self.multb())
                .field("shfb", &self.shfb())
                .field("multg", &self.multg())
                .field("shfg", &self.shfg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Excr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Excr2 {{ multb: {=u8:?}, shfb: {=u8:?}, multg: {=u8:?}, shfg: {=u8:?} }}",
                self.multb(),
                self.shfb(),
                self.multg(),
                self.shfg()
            )
        }
    }
    #[doc = "DCMIPP Pipex interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fcr(pub u32);
    impl Fcr {
        #[doc = "Multi-line capture complete interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clinef(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-line capture complete interrupt status clear."]
        #[inline(always)]
        pub const fn set_clinef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Frame capture complete interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cframef(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Frame capture complete interrupt status clear."]
        #[inline(always)]
        pub const fn set_cframef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Vertical synchronization interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cvsyncf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical synchronization interrupt status clear."]
        #[inline(always)]
        pub const fn set_cvsyncf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Overrun interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn covrf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Overrun interrupt status clear."]
        #[inline(always)]
        pub const fn set_covrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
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
            f.debug_struct("Fcr")
                .field("clinef", &self.clinef())
                .field("cframef", &self.cframef())
                .field("cvsyncf", &self.cvsyncf())
                .field("covrf", &self.covrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fcr {{ clinef: {=bool:?}, cframef: {=bool:?}, cvsyncf: {=bool:?}, covrf: {=bool:?} }}",
                self.clinef(),
                self.cframef(),
                self.cvsyncf(),
                self.covrf()
            )
        }
    }
    #[doc = "DCMIPP Pipex flow control configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fctcr(pub u32);
    impl Fctcr {
        #[doc = "Frame capture rate control."]
        #[must_use]
        #[inline(always)]
        pub const fn frate(&self) -> super::vals::Frate {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Frate::from_bits(val as u8)
        }
        #[doc = "Frame capture rate control."]
        #[inline(always)]
        pub const fn set_frate(&mut self, val: super::vals::Frate) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Capture mode."]
        #[must_use]
        #[inline(always)]
        pub const fn cptmode(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Capture mode."]
        #[inline(always)]
        pub const fn set_cptmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Capture requested."]
        #[must_use]
        #[inline(always)]
        pub const fn cptreq(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Capture requested."]
        #[inline(always)]
        pub const fn set_cptreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Fctcr {
        #[inline(always)]
        fn default() -> Fctcr {
            Fctcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fctcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fctcr")
                .field("frate", &self.frate())
                .field("cptmode", &self.cptmode())
                .field("cptreq", &self.cptreq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fctcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fctcr {{ frate: {:?}, cptmode: {=bool:?}, cptreq: {=bool:?} }}",
                self.frate(),
                self.cptmode(),
                self.cptreq()
            )
        }
    }
    #[doc = "DCMIPP Pipex gamma configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gmcr(pub u32);
    impl Gmcr {
        #[doc = "Gamma enable. 0: gamma is bypassed, 1: gamma is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Gamma enable. 0: gamma is bypassed, 1: gamma is enabled."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Gmcr {
        #[inline(always)]
        fn default() -> Gmcr {
            Gmcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gmcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gmcr").field("enable", &self.enable()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gmcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Gmcr {{ enable: {=bool:?} }}", self.enable())
        }
    }
    #[doc = "DCMIPP Pipex interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "Multi-line capture completed interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lineie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-line capture completed interrupt enable."]
        #[inline(always)]
        pub const fn set_lineie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Frame capture completed interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn frameie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Frame capture completed interrupt enable."]
        #[inline(always)]
        pub const fn set_frameie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "VSYNC interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vsyncie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "VSYNC interrupt enable."]
        #[inline(always)]
        pub const fn set_vsyncie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Overrun interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ovrie(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Overrun interrupt enable."]
        #[inline(always)]
        pub const fn set_ovrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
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
                .field("lineie", &self.lineie())
                .field("frameie", &self.frameie())
                .field("vsyncie", &self.vsyncie())
                .field("ovrie", &self.ovrie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier {{ lineie: {=bool:?}, frameie: {=bool:?}, vsyncie: {=bool:?}, ovrie: {=bool:?} }}",
                self.lineie(),
                self.frameie(),
                self.vsyncie(),
                self.ovrie()
            )
        }
    }
    #[doc = "DCMIPP IPPLUG Clientx register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ipcr1(pub u32);
    impl Ipcr1 {
        #[doc = "Burst size as power of 2 of 8-byte units."]
        #[must_use]
        #[inline(always)]
        pub const fn traffic(&self) -> super::vals::Traffic {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Traffic::from_bits(val as u8)
        }
        #[doc = "Burst size as power of 2 of 8-byte units."]
        #[inline(always)]
        pub const fn set_traffic(&mut self, val: super::vals::Traffic) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Maximum outstanding transactions."]
        #[must_use]
        #[inline(always)]
        pub const fn otr(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Maximum outstanding transactions."]
        #[inline(always)]
        pub const fn set_otr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
    }
    impl Default for Ipcr1 {
        #[inline(always)]
        fn default() -> Ipcr1 {
            Ipcr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ipcr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ipcr1")
                .field("traffic", &self.traffic())
                .field("otr", &self.otr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ipcr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ipcr1 {{ traffic: {:?}, otr: {=u8:?} }}", self.traffic(), self.otr())
        }
    }
    #[doc = "DCMIPP IPPLUG Clientx register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ipcr2(pub u32);
    impl Ipcr2 {
        #[doc = "Non-user, must be kept at reset value (undocumented: only shown in the RM0486 register map)."]
        #[must_use]
        #[inline(always)]
        pub const fn svcmapping(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Non-user, must be kept at reset value (undocumented: only shown in the RM0486 register map)."]
        #[inline(always)]
        pub const fn set_svcmapping(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Ratio for WLRU\\[3:0\\]
arbitration."]
        #[must_use]
        #[inline(always)]
        pub const fn wlru(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Ratio for WLRU\\[3:0\\]
arbitration."]
        #[inline(always)]
        pub const fn set_wlru(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
    }
    impl Default for Ipcr2 {
        #[inline(always)]
        fn default() -> Ipcr2 {
            Ipcr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ipcr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ipcr2")
                .field("svcmapping", &self.svcmapping())
                .field("wlru", &self.wlru())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ipcr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ipcr2 {{ svcmapping: {=u8:?}, wlru: {=u8:?} }}",
                self.svcmapping(),
                self.wlru()
            )
        }
    }
    #[doc = "DCMIPP IPPLUG Clientx register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ipcr3(pub u32);
    impl Ipcr3 {
        #[doc = "Start word (AXI width = 64 bits) of the FIFO of Clientx."]
        #[must_use]
        #[inline(always)]
        pub const fn dpregstart(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Start word (AXI width = 64 bits) of the FIFO of Clientx."]
        #[inline(always)]
        pub const fn set_dpregstart(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "End word (AXI width = 64 bits) of the FIFO of Clientx."]
        #[must_use]
        #[inline(always)]
        pub const fn dpregend(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "End word (AXI width = 64 bits) of the FIFO of Clientx."]
        #[inline(always)]
        pub const fn set_dpregend(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Ipcr3 {
        #[inline(always)]
        fn default() -> Ipcr3 {
            Ipcr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ipcr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ipcr3")
                .field("dpregstart", &self.dpregstart())
                .field("dpregend", &self.dpregend())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ipcr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ipcr3 {{ dpregstart: {=u16:?}, dpregend: {=u16:?} }}",
                self.dpregstart(),
                self.dpregend()
            )
        }
    }
    #[doc = "DCMIPP IPPLUG global register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ipgr1(pub u32);
    impl Ipgr1 {
        #[doc = "Memory page size, as power of 2 of 64-byte units:."]
        #[must_use]
        #[inline(always)]
        pub const fn memorypage(&self) -> super::vals::Memorypage {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Memorypage::from_bits(val as u8)
        }
        #[doc = "Memory page size, as power of 2 of 64-byte units:."]
        #[inline(always)]
        pub const fn set_memorypage(&mut self, val: super::vals::Memorypage) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Quality of service."]
        #[must_use]
        #[inline(always)]
        pub const fn qos_mode(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Quality of service."]
        #[inline(always)]
        pub const fn set_qos_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
    }
    impl Default for Ipgr1 {
        #[inline(always)]
        fn default() -> Ipgr1 {
            Ipgr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ipgr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ipgr1")
                .field("memorypage", &self.memorypage())
                .field("qos_mode", &self.qos_mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ipgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ipgr1 {{ memorypage: {:?}, qos_mode: {=bool:?} }}",
                self.memorypage(),
                self.qos_mode()
            )
        }
    }
    #[doc = "DCMIPP IPPLUG global register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ipgr2(pub u32);
    impl Ipgr2 {
        #[doc = "Request to lock the IP-Plug, to allow reconfiguration."]
        #[must_use]
        #[inline(always)]
        pub const fn pstart(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Request to lock the IP-Plug, to allow reconfiguration."]
        #[inline(always)]
        pub const fn set_pstart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Ipgr2 {
        #[inline(always)]
        fn default() -> Ipgr2 {
            Ipgr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ipgr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ipgr2").field("pstart", &self.pstart()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ipgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ipgr2 {{ pstart: {=bool:?} }}", self.pstart())
        }
    }
    #[doc = "DCMIPP IPPLUG global register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ipgr3(pub u32);
    impl Ipgr3 {
        #[doc = "Status of IP-Plug."]
        #[must_use]
        #[inline(always)]
        pub const fn idle(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Status of IP-Plug."]
        #[inline(always)]
        pub const fn set_idle(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Ipgr3 {
        #[inline(always)]
        fn default() -> Ipgr3 {
            Ipgr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ipgr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ipgr3").field("idle", &self.idle()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ipgr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ipgr3 {{ idle: {=bool:?} }}", self.idle())
        }
    }
    #[doc = "DCMIPP IPPLUG identification register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ipgr8(pub u32);
    impl Ipgr8 {
        #[doc = "Division identifier (0x14)."]
        #[must_use]
        #[inline(always)]
        pub const fn did(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Division identifier (0x14)."]
        #[inline(always)]
        pub const fn set_did(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Revision identifier (0x03)."]
        #[must_use]
        #[inline(always)]
        pub const fn revid(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x1f;
            val as u8
        }
        #[doc = "Revision identifier (0x03)."]
        #[inline(always)]
        pub const fn set_revid(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
        }
        #[doc = "Architecture identifier (0x04)."]
        #[must_use]
        #[inline(always)]
        pub const fn archiid(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x1f;
            val as u8
        }
        #[doc = "Architecture identifier (0x04)."]
        #[inline(always)]
        pub const fn set_archiid(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
        }
        #[doc = "IP identifier (0xAA)."]
        #[must_use]
        #[inline(always)]
        pub const fn ippid(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "IP identifier (0xAA)."]
        #[inline(always)]
        pub const fn set_ippid(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Ipgr8 {
        #[inline(always)]
        fn default() -> Ipgr8 {
            Ipgr8(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ipgr8 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ipgr8")
                .field("did", &self.did())
                .field("revid", &self.revid())
                .field("archiid", &self.archiid())
                .field("ippid", &self.ippid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ipgr8 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ipgr8 {{ did: {=u8:?}, revid: {=u8:?}, archiid: {=u8:?}, ippid: {=u8:?} }}",
                self.did(),
                self.revid(),
                self.archiid(),
                self.ippid()
            )
        }
    }
    #[doc = "DCMIPP Pipex pixel packer Memory0 address register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct M0ar(pub u32);
    impl M0ar {
        #[doc = "Memory0 address."]
        #[must_use]
        #[inline(always)]
        pub const fn m0a(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Memory0 address."]
        #[inline(always)]
        pub const fn set_m0a(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for M0ar {
        #[inline(always)]
        fn default() -> M0ar {
            M0ar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for M0ar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("M0ar").field("m0a", &self.m0a()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for M0ar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "M0ar {{ m0a: {=u32:?} }}", self.m0a())
        }
    }
    #[doc = "DCMIPP Pipex pixel packer Memory1 address register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct M1ar(pub u32);
    impl M1ar {
        #[doc = "Memory1 address."]
        #[must_use]
        #[inline(always)]
        pub const fn m1a(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Memory1 address."]
        #[inline(always)]
        pub const fn set_m1a(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for M1ar {
        #[inline(always)]
        fn default() -> M1ar {
            M1ar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for M1ar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("M1ar").field("m1a", &self.m1a()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for M1ar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "M1ar {{ m1a: {=u32:?} }}", self.m1a())
        }
    }
    #[doc = "DCMIPP Pipex pixel packer memory2 address register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct M2ar(pub u32);
    impl M2ar {
        #[doc = "Memory 2 address."]
        #[must_use]
        #[inline(always)]
        pub const fn m2a(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Memory 2 address."]
        #[inline(always)]
        pub const fn set_m2a(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for M2ar {
        #[inline(always)]
        fn default() -> M2ar {
            M2ar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for M2ar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("M2ar").field("m2a", &self.m2a()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for M2ar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "M2ar {{ m2a: {=u32:?} }}", self.m2a())
        }
    }
    #[doc = "DCMIPP Pipe0 dump counter register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P0dccntr(pub u32);
    impl P0dccntr {
        #[doc = "Number of data dumped during the frame."]
        #[must_use]
        #[inline(always)]
        pub const fn cnt(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x03ff_ffff;
            val as u32
        }
        #[doc = "Number of data dumped during the frame."]
        #[inline(always)]
        pub const fn set_cnt(&mut self, val: u32) {
            self.0 = (self.0 & !(0x03ff_ffff << 0usize)) | (((val as u32) & 0x03ff_ffff) << 0usize);
        }
    }
    impl Default for P0dccntr {
        #[inline(always)]
        fn default() -> P0dccntr {
            P0dccntr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P0dccntr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P0dccntr").field("cnt", &self.cnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P0dccntr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "P0dccntr {{ cnt: {=u32:?} }}", self.cnt())
        }
    }
    #[doc = "DCMIPP Pipe0 dump limit register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P0dclmtr(pub u32);
    impl P0dclmtr {
        #[doc = "Maximum number of 32-bit data that can be dumped during a frame, after the crop 2D operation."]
        #[must_use]
        #[inline(always)]
        pub const fn limit(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Maximum number of 32-bit data that can be dumped during a frame, after the crop 2D operation."]
        #[inline(always)]
        pub const fn set_limit(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
        #[doc = "Dump limit check enable. 0: no check on the amount of 32-bit words transmitted, 1: check done versus LIMIT."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Dump limit check enable. 0: no check on the amount of 32-bit words transmitted, 1: check done versus LIMIT."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for P0dclmtr {
        #[inline(always)]
        fn default() -> P0dclmtr {
            P0dclmtr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P0dclmtr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P0dclmtr")
                .field("limit", &self.limit())
                .field("enable", &self.enable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P0dclmtr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P0dclmtr {{ limit: {=u32:?}, enable: {=bool:?} }}",
                self.limit(),
                self.enable()
            )
        }
    }
    #[doc = "DCMIPP Pipe0 interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P0fcr(pub u32);
    impl P0fcr {
        #[doc = "Multi-line capture complete interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clinef(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-line capture complete interrupt status clear."]
        #[inline(always)]
        pub const fn set_clinef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Frame capture complete interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cframef(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Frame capture complete interrupt status clear."]
        #[inline(always)]
        pub const fn set_cframef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Vertical synchronization interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cvsyncf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical synchronization interrupt status clear."]
        #[inline(always)]
        pub const fn set_cvsyncf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "limit interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn climitf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "limit interrupt status clear."]
        #[inline(always)]
        pub const fn set_climitf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Overrun interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn covrf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Overrun interrupt status clear."]
        #[inline(always)]
        pub const fn set_covrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for P0fcr {
        #[inline(always)]
        fn default() -> P0fcr {
            P0fcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P0fcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P0fcr")
                .field("clinef", &self.clinef())
                .field("cframef", &self.cframef())
                .field("cvsyncf", &self.cvsyncf())
                .field("climitf", &self.climitf())
                .field("covrf", &self.covrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P0fcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P0fcr {{ clinef: {=bool:?}, cframef: {=bool:?}, cvsyncf: {=bool:?}, climitf: {=bool:?}, covrf: {=bool:?} }}",
                self.clinef(),
                self.cframef(),
                self.cvsyncf(),
                self.climitf(),
                self.covrf()
            )
        }
    }
    #[doc = "DCMIPP Pipe0 flow selection configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P0fscr(pub u32);
    impl P0fscr {
        #[doc = "Data type selection ID A."]
        #[must_use]
        #[inline(always)]
        pub const fn dtida(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type selection ID A."]
        #[inline(always)]
        pub const fn set_dtida(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Data type selection ID B."]
        #[must_use]
        #[inline(always)]
        pub const fn dtidb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type selection ID B."]
        #[inline(always)]
        pub const fn set_dtidb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Flow selection mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dtmode(&self) -> super::vals::Dtmode {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Dtmode::from_bits(val as u8)
        }
        #[doc = "Flow selection mode."]
        #[inline(always)]
        pub const fn set_dtmode(&mut self, val: super::vals::Dtmode) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Virtual channel ID of the CSI flow to select for further processing on the pipe."]
        #[must_use]
        #[inline(always)]
        pub const fn vc(&self) -> u8 {
            let val = (self.0 >> 19usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel ID of the CSI flow to select for further processing on the pipe."]
        #[inline(always)]
        pub const fn set_vc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 19usize)) | (((val as u32) & 0x03) << 19usize);
        }
        #[doc = "Activation of PipeN."]
        #[must_use]
        #[inline(always)]
        pub const fn pipen(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Activation of PipeN."]
        #[inline(always)]
        pub const fn set_pipen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for P0fscr {
        #[inline(always)]
        fn default() -> P0fscr {
            P0fscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P0fscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P0fscr")
                .field("dtida", &self.dtida())
                .field("dtidb", &self.dtidb())
                .field("dtmode", &self.dtmode())
                .field("vc", &self.vc())
                .field("pipen", &self.pipen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P0fscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P0fscr {{ dtida: {=u8:?}, dtidb: {=u8:?}, dtmode: {:?}, vc: {=u8:?}, pipen: {=bool:?} }}",
                self.dtida(),
                self.dtidb(),
                self.dtmode(),
                self.vc(),
                self.pipen()
            )
        }
    }
    #[doc = "DCMIPP Pipe0 interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P0ier(pub u32);
    impl P0ier {
        #[doc = "Multi-line capture completed interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lineie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-line capture completed interrupt enable."]
        #[inline(always)]
        pub const fn set_lineie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Frame capture completed interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn frameie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Frame capture completed interrupt enable."]
        #[inline(always)]
        pub const fn set_frameie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "VSYNC interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vsyncie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "VSYNC interrupt enable."]
        #[inline(always)]
        pub const fn set_vsyncie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Limit interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn limitie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Limit interrupt enable."]
        #[inline(always)]
        pub const fn set_limitie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Overrun interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ovrie(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Overrun interrupt enable."]
        #[inline(always)]
        pub const fn set_ovrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for P0ier {
        #[inline(always)]
        fn default() -> P0ier {
            P0ier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P0ier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P0ier")
                .field("lineie", &self.lineie())
                .field("frameie", &self.frameie())
                .field("vsyncie", &self.vsyncie())
                .field("limitie", &self.limitie())
                .field("ovrie", &self.ovrie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P0ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P0ier {{ lineie: {=bool:?}, frameie: {=bool:?}, vsyncie: {=bool:?}, limitie: {=bool:?}, ovrie: {=bool:?} }}",
                self.lineie(),
                self.frameie(),
                self.vsyncie(),
                self.limitie(),
                self.ovrie()
            )
        }
    }
    #[doc = "DCMIPP Pipe0 pixel packer configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P0ppcr(pub u32);
    impl P0ppcr {
        #[doc = "Swaps, within a 32-bit word, byte 0-vs-1 and byte 2-vs-3. It corresponds, for YUV422 pixels formats, to swap between UYVY and YUYV."]
        #[must_use]
        #[inline(always)]
        pub const fn swapyuv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Swaps, within a 32-bit word, byte 0-vs-1 and byte 2-vs-3. It corresponds, for YUV422 pixels formats, to swap between UYVY and YUYV."]
        #[inline(always)]
        pub const fn set_swapyuv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Pad mode for monochrome and raw Bayer 10/12/14 bpp: MSB vs. LSB alignment."]
        #[must_use]
        #[inline(always)]
        pub const fn pad(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Pad mode for monochrome and raw Bayer 10/12/14 bpp: MSB vs. LSB alignment."]
        #[inline(always)]
        pub const fn set_pad(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CSI header dump enable."]
        #[must_use]
        #[inline(always)]
        pub const fn headeren(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "CSI header dump enable."]
        #[inline(always)]
        pub const fn set_headeren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Byte select mode."]
        #[must_use]
        #[inline(always)]
        pub const fn bsm(&self) -> super::vals::Bsm {
            let val = (self.0 >> 7usize) & 0x03;
            super::vals::Bsm::from_bits(val as u8)
        }
        #[doc = "Byte select mode."]
        #[inline(always)]
        pub const fn set_bsm(&mut self, val: super::vals::Bsm) {
            self.0 = (self.0 & !(0x03 << 7usize)) | (((val.to_bits() as u32) & 0x03) << 7usize);
        }
        #[doc = "Odd/even byte select (byte select start)."]
        #[must_use]
        #[inline(always)]
        pub const fn oebs(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Odd/even byte select (byte select start)."]
        #[inline(always)]
        pub const fn set_oebs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Line select mode."]
        #[must_use]
        #[inline(always)]
        pub const fn lsm(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Line select mode."]
        #[inline(always)]
        pub const fn set_lsm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Odd/even line select (line select start)."]
        #[must_use]
        #[inline(always)]
        pub const fn oels(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Odd/even line select (line select start)."]
        #[inline(always)]
        pub const fn set_oels(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Amount of capture completed lines for LINE event and interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn linemult(&self) -> super::vals::Lines {
            let val = (self.0 >> 13usize) & 0x07;
            super::vals::Lines::from_bits(val as u8)
        }
        #[doc = "Amount of capture completed lines for LINE event and interrupt."]
        #[inline(always)]
        pub const fn set_linemult(&mut self, val: super::vals::Lines) {
            self.0 = (self.0 & !(0x07 << 13usize)) | (((val.to_bits() as u32) & 0x07) << 13usize);
        }
        #[doc = "Double buffer mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dbm(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Double buffer mode."]
        #[inline(always)]
        pub const fn set_dbm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for P0ppcr {
        #[inline(always)]
        fn default() -> P0ppcr {
            P0ppcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P0ppcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P0ppcr")
                .field("swapyuv", &self.swapyuv())
                .field("pad", &self.pad())
                .field("headeren", &self.headeren())
                .field("bsm", &self.bsm())
                .field("oebs", &self.oebs())
                .field("lsm", &self.lsm())
                .field("oels", &self.oels())
                .field("linemult", &self.linemult())
                .field("dbm", &self.dbm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P0ppcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P0ppcr {{ swapyuv: {=bool:?}, pad: {=bool:?}, headeren: {=bool:?}, bsm: {:?}, oebs: {=bool:?}, lsm: {=bool:?}, oels: {=bool:?}, linemult: {:?}, dbm: {=bool:?} }}",
                self.swapyuv(),
                self.pad(),
                self.headeren(),
                self.bsm(),
                self.oebs(),
                self.lsm(),
                self.oels(),
                self.linemult(),
                self.dbm()
            )
        }
    }
    #[doc = "DCMIPP Pipe0 stat/crop size register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P0scszr(pub u32);
    impl P0scszr {
        #[doc = "Horizontal size, from 0 to 4094 word wide (data 32-bit)."]
        #[must_use]
        #[inline(always)]
        pub const fn hsize(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Horizontal size, from 0 to 4094 word wide (data 32-bit)."]
        #[inline(always)]
        pub const fn set_hsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high."]
        #[must_use]
        #[inline(always)]
        pub const fn vsize(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high."]
        #[inline(always)]
        pub const fn set_vsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
        #[doc = "This bit is set and cleared by software. It has a meaning only if ENABLE bit is set."]
        #[must_use]
        #[inline(always)]
        pub const fn posneg(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is set and cleared by software. It has a meaning only if ENABLE bit is set."]
        #[inline(always)]
        pub const fn set_posneg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "This bit is set and cleared by software."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is set and cleared by software."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for P0scszr {
        #[inline(always)]
        fn default() -> P0scszr {
            P0scszr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P0scszr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P0scszr")
                .field("hsize", &self.hsize())
                .field("vsize", &self.vsize())
                .field("posneg", &self.posneg())
                .field("enable", &self.enable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P0scszr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P0scszr {{ hsize: {=u16:?}, vsize: {=u16:?}, posneg: {=bool:?}, enable: {=bool:?} }}",
                self.hsize(),
                self.vsize(),
                self.posneg(),
                self.enable()
            )
        }
    }
    #[doc = "DCMIPP Pipe0 status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P0sr(pub u32);
    impl P0sr {
        #[doc = "Multi-line capture completed raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn linef(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-line capture completed raw interrupt status."]
        #[inline(always)]
        pub const fn set_linef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Frame capture completed raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn framef(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Frame capture completed raw interrupt status."]
        #[inline(always)]
        pub const fn set_framef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "VSYNC raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn vsyncf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "VSYNC raw interrupt status."]
        #[inline(always)]
        pub const fn set_vsyncf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Limit raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn limitf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Limit raw interrupt status."]
        #[inline(always)]
        pub const fn set_limitf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Overrun raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn ovrf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Overrun raw interrupt status."]
        #[inline(always)]
        pub const fn set_ovrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Last line LSB bit, sampled at frame capture complete event."]
        #[must_use]
        #[inline(always)]
        pub const fn lstline(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Last line LSB bit, sampled at frame capture complete event."]
        #[inline(always)]
        pub const fn set_lstline(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Last frame LSB bit, sampled at frame capture complete event. The information is extracted from the frame data number that can be delivered by the camera through the CSI2 interface."]
        #[must_use]
        #[inline(always)]
        pub const fn lstfrm(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Last frame LSB bit, sampled at frame capture complete event. The information is extracted from the frame data number that can be delivered by the camera through the CSI2 interface."]
        #[inline(always)]
        pub const fn set_lstfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Capture immediate status."]
        #[must_use]
        #[inline(always)]
        pub const fn cptact(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Capture immediate status."]
        #[inline(always)]
        pub const fn set_cptact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for P0sr {
        #[inline(always)]
        fn default() -> P0sr {
            P0sr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P0sr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P0sr")
                .field("linef", &self.linef())
                .field("framef", &self.framef())
                .field("vsyncf", &self.vsyncf())
                .field("limitf", &self.limitf())
                .field("ovrf", &self.ovrf())
                .field("lstline", &self.lstline())
                .field("lstfrm", &self.lstfrm())
                .field("cptact", &self.cptact())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P0sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P0sr {{ linef: {=bool:?}, framef: {=bool:?}, vsyncf: {=bool:?}, limitf: {=bool:?}, ovrf: {=bool:?}, lstline: {=bool:?}, lstfrm: {=bool:?}, cptact: {=bool:?} }}",
                self.linef(),
                self.framef(),
                self.vsyncf(),
                self.limitf(),
                self.ovrf(),
                self.lstline(),
                self.lstfrm(),
                self.cptact()
            )
        }
    }
    #[doc = "DCMIPP Pipe1 bad pixel removal status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P1bprsr(pub u32);
    impl P1bprsr {
        #[doc = "Amount of detected bad pixels."]
        #[must_use]
        #[inline(always)]
        pub const fn badcnt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Amount of detected bad pixels."]
        #[inline(always)]
        pub const fn set_badcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for P1bprsr {
        #[inline(always)]
        fn default() -> P1bprsr {
            P1bprsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P1bprsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P1bprsr").field("badcnt", &self.badcnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P1bprsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "P1bprsr {{ badcnt: {=u16:?} }}", self.badcnt())
        }
    }
    #[doc = "DCMIPP Pipe1 demosaicing configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P1dmcr(pub u32);
    impl P1dmcr {
        #[doc = "Demosaicing enable. 0: bypass, 1: enable demosaicing."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Demosaicing enable. 0: bypass, 1: enable demosaicing."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Raw Bayer type."]
        #[must_use]
        #[inline(always)]
        pub const fn type_(&self) -> super::vals::Bayertype {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Bayertype::from_bits(val as u8)
        }
        #[doc = "Raw Bayer type."]
        #[inline(always)]
        pub const fn set_type_(&mut self, val: super::vals::Bayertype) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "Strength of the peak detection."]
        #[must_use]
        #[inline(always)]
        pub const fn peak(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x07;
            val as u8
        }
        #[doc = "Strength of the peak detection."]
        #[inline(always)]
        pub const fn set_peak(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
        }
        #[doc = "Strength of the vertical line detection."]
        #[must_use]
        #[inline(always)]
        pub const fn linev(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x07;
            val as u8
        }
        #[doc = "Strength of the vertical line detection."]
        #[inline(always)]
        pub const fn set_linev(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 20usize)) | (((val as u32) & 0x07) << 20usize);
        }
        #[doc = "Strength of the horizontal line detection."]
        #[must_use]
        #[inline(always)]
        pub const fn lineh(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x07;
            val as u8
        }
        #[doc = "Strength of the horizontal line detection."]
        #[inline(always)]
        pub const fn set_lineh(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 24usize)) | (((val as u32) & 0x07) << 24usize);
        }
        #[doc = "Strength of the edge detection."]
        #[must_use]
        #[inline(always)]
        pub const fn edge(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x07;
            val as u8
        }
        #[doc = "Strength of the edge detection."]
        #[inline(always)]
        pub const fn set_edge(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val as u32) & 0x07) << 28usize);
        }
    }
    impl Default for P1dmcr {
        #[inline(always)]
        fn default() -> P1dmcr {
            P1dmcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P1dmcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P1dmcr")
                .field("enable", &self.enable())
                .field("type_", &self.type_())
                .field("peak", &self.peak())
                .field("linev", &self.linev())
                .field("lineh", &self.lineh())
                .field("edge", &self.edge())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P1dmcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P1dmcr {{ enable: {=bool:?}, type_: {:?}, peak: {=u8:?}, linev: {=u8:?}, lineh: {=u8:?}, edge: {=u8:?} }}",
                self.enable(),
                self.type_(),
                self.peak(),
                self.linev(),
                self.lineh(),
                self.edge()
            )
        }
    }
    #[doc = "DCMIPP Pipe1 flow selection configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P1fscr(pub u32);
    impl P1fscr {
        #[doc = "Data type selection ID A."]
        #[must_use]
        #[inline(always)]
        pub const fn dtida(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type selection ID A."]
        #[inline(always)]
        pub const fn set_dtida(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Data type selection ID B."]
        #[must_use]
        #[inline(always)]
        pub const fn dtidb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type selection ID B."]
        #[inline(always)]
        pub const fn set_dtidb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Flow selection mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dtmode(&self) -> super::vals::Dtmode {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Dtmode::from_bits(val as u8)
        }
        #[doc = "Flow selection mode."]
        #[inline(always)]
        pub const fn set_dtmode(&mut self, val: super::vals::Dtmode) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Differentiates Pipe2 from Pipe1."]
        #[must_use]
        #[inline(always)]
        pub const fn pipediff(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Differentiates Pipe2 from Pipe1."]
        #[inline(always)]
        pub const fn set_pipediff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Virtual channel ID of the CSI flow to select for further processing on the pipe."]
        #[must_use]
        #[inline(always)]
        pub const fn vc(&self) -> u8 {
            let val = (self.0 >> 19usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel ID of the CSI flow to select for further processing on the pipe."]
        #[inline(always)]
        pub const fn set_vc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 19usize)) | (((val as u32) & 0x03) << 19usize);
        }
        #[doc = "Force Datatype format."]
        #[must_use]
        #[inline(always)]
        pub const fn fdtf(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x3f;
            val as u8
        }
        #[doc = "Force Datatype format."]
        #[inline(always)]
        pub const fn set_fdtf(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 24usize)) | (((val as u32) & 0x3f) << 24usize);
        }
        #[doc = "Force Datatype format enable."]
        #[must_use]
        #[inline(always)]
        pub const fn fdtfen(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Force Datatype format enable."]
        #[inline(always)]
        pub const fn set_fdtfen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Activation of PipeN."]
        #[must_use]
        #[inline(always)]
        pub const fn pipen(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Activation of PipeN."]
        #[inline(always)]
        pub const fn set_pipen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for P1fscr {
        #[inline(always)]
        fn default() -> P1fscr {
            P1fscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P1fscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P1fscr")
                .field("dtida", &self.dtida())
                .field("dtidb", &self.dtidb())
                .field("dtmode", &self.dtmode())
                .field("pipediff", &self.pipediff())
                .field("vc", &self.vc())
                .field("fdtf", &self.fdtf())
                .field("fdtfen", &self.fdtfen())
                .field("pipen", &self.pipen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P1fscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P1fscr {{ dtida: {=u8:?}, dtidb: {=u8:?}, dtmode: {:?}, pipediff: {=bool:?}, vc: {=u8:?}, fdtf: {=u8:?}, fdtfen: {=bool:?}, pipen: {=bool:?} }}",
                self.dtida(),
                self.dtidb(),
                self.dtmode(),
                self.pipediff(),
                self.vc(),
                self.fdtf(),
                self.fdtfen(),
                self.pipen()
            )
        }
    }
    #[doc = "DCMIPP Pipe1 stat removal configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P1srcr(pub u32);
    impl P1srcr {
        #[doc = "Amount of following lines to keep when CROPEN = 1. If LASTLINE = 0 all pixels after FIRSTLINEDEL are fed through."]
        #[must_use]
        #[inline(always)]
        pub const fn lastline(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Amount of following lines to keep when CROPEN = 1. If LASTLINE = 0 all pixels after FIRSTLINEDEL are fed through."]
        #[inline(always)]
        pub const fn set_lastline(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Amount of first lines to delete when CROPEN = 1."]
        #[must_use]
        #[inline(always)]
        pub const fn firstlinedel(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Amount of first lines to delete when CROPEN = 1."]
        #[inline(always)]
        pub const fn set_firstlinedel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Crop line enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cropen(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Crop line enable."]
        #[inline(always)]
        pub const fn set_cropen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for P1srcr {
        #[inline(always)]
        fn default() -> P1srcr {
            P1srcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P1srcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P1srcr")
                .field("lastline", &self.lastline())
                .field("firstlinedel", &self.firstlinedel())
                .field("cropen", &self.cropen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P1srcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P1srcr {{ lastline: {=u16:?}, firstlinedel: {=u8:?}, cropen: {=bool:?} }}",
                self.lastline(),
                self.firstlinedel(),
                self.cropen()
            )
        }
    }
    #[doc = "DCMIPP Pipe2 flow selection configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct P2fscr(pub u32);
    impl P2fscr {
        #[doc = "Data type ID."]
        #[must_use]
        #[inline(always)]
        pub const fn dtida(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type ID."]
        #[inline(always)]
        pub const fn set_dtida(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Virtual channel ID of the CSI flow to select for further processing on the pipe."]
        #[must_use]
        #[inline(always)]
        pub const fn vc(&self) -> u8 {
            let val = (self.0 >> 19usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel ID of the CSI flow to select for further processing on the pipe."]
        #[inline(always)]
        pub const fn set_vc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 19usize)) | (((val as u32) & 0x03) << 19usize);
        }
        #[doc = "Force data type format."]
        #[must_use]
        #[inline(always)]
        pub const fn fdtf(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x3f;
            val as u8
        }
        #[doc = "Force data type format."]
        #[inline(always)]
        pub const fn set_fdtf(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 24usize)) | (((val as u32) & 0x3f) << 24usize);
        }
        #[doc = "Force data type format enable."]
        #[must_use]
        #[inline(always)]
        pub const fn fdtfen(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Force data type format enable."]
        #[inline(always)]
        pub const fn set_fdtfen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Activation of PipeN."]
        #[must_use]
        #[inline(always)]
        pub const fn pipen(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Activation of PipeN."]
        #[inline(always)]
        pub const fn set_pipen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for P2fscr {
        #[inline(always)]
        fn default() -> P2fscr {
            P2fscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for P2fscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("P2fscr")
                .field("dtida", &self.dtida())
                .field("vc", &self.vc())
                .field("fdtf", &self.fdtf())
                .field("fdtfen", &self.fdtfen())
                .field("pipen", &self.pipen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for P2fscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "P2fscr {{ dtida: {=u8:?}, vc: {=u8:?}, fdtf: {=u8:?}, fdtfen: {=bool:?}, pipen: {=bool:?} }}",
                self.dtida(),
                self.vc(),
                self.fdtf(),
                self.fdtfen(),
                self.pipen()
            )
        }
    }
    #[doc = "DCMIPP Pipex pixel packer configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ppcr(pub u32);
    impl Ppcr {
        #[doc = "Memory format. Pipe2 supports only the coplanar formats 0x0..0x6."]
        #[must_use]
        #[inline(always)]
        pub const fn format(&self) -> super::vals::Ppformat {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::Ppformat::from_bits(val as u8)
        }
        #[doc = "Memory format. Pipe2 supports only the coplanar formats 0x0..0x6."]
        #[inline(always)]
        pub const fn set_format(&mut self, val: super::vals::Ppformat) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "Swaps R-vs-B components if RGB, and U-vs-V components if YUV."]
        #[must_use]
        #[inline(always)]
        pub const fn swaprb(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Swaps R-vs-B components if RGB, and U-vs-V components if YUV."]
        #[inline(always)]
        pub const fn set_swaprb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Amount of capture completed lines for LINE Event and Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn linemult(&self) -> super::vals::Lines {
            let val = (self.0 >> 13usize) & 0x07;
            super::vals::Lines::from_bits(val as u8)
        }
        #[doc = "Amount of capture completed lines for LINE Event and Interrupt."]
        #[inline(always)]
        pub const fn set_linemult(&mut self, val: super::vals::Lines) {
            self.0 = (self.0 & !(0x07 << 13usize)) | (((val.to_bits() as u32) & 0x07) << 13usize);
        }
        #[doc = "Double buffer mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dbm(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Double buffer mode."]
        #[inline(always)]
        pub const fn set_dbm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Line multi address wrapping modulo."]
        #[must_use]
        #[inline(always)]
        pub const fn lmawm(&self) -> super::vals::Lines {
            let val = (self.0 >> 17usize) & 0x07;
            super::vals::Lines::from_bits(val as u8)
        }
        #[doc = "Line multi address wrapping modulo."]
        #[inline(always)]
        pub const fn set_lmawm(&mut self, val: super::vals::Lines) {
            self.0 = (self.0 & !(0x07 << 17usize)) | (((val.to_bits() as u32) & 0x07) << 17usize);
        }
        #[doc = "Line multi address wrapping enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn lmawe(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Line multi address wrapping enable bit."]
        #[inline(always)]
        pub const fn set_lmawe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
    }
    impl Default for Ppcr {
        #[inline(always)]
        fn default() -> Ppcr {
            Ppcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ppcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ppcr")
                .field("format", &self.format())
                .field("swaprb", &self.swaprb())
                .field("linemult", &self.linemult())
                .field("dbm", &self.dbm())
                .field("lmawm", &self.lmawm())
                .field("lmawe", &self.lmawe())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ppcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ppcr {{ format: {:?}, swaprb: {=bool:?}, linemult: {:?}, dbm: {=bool:?}, lmawm: {:?}, lmawe: {=bool:?} }}",
                self.format(),
                self.swaprb(),
                self.linemult(),
                self.dbm(),
                self.lmawm(),
                self.lmawe()
            )
        }
    }
    #[doc = "DCMIPP Pipex pixel packer Memory0 pitch register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ppmpr(pub u32);
    impl Ppmpr {
        #[doc = "Number of bytes between the address of two consecutive lines."]
        #[must_use]
        #[inline(always)]
        pub const fn pitch(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x7fff;
            val as u16
        }
        #[doc = "Number of bytes between the address of two consecutive lines."]
        #[inline(always)]
        pub const fn set_pitch(&mut self, val: u16) {
            self.0 = (self.0 & !(0x7fff << 0usize)) | (((val as u32) & 0x7fff) << 0usize);
        }
    }
    impl Default for Ppmpr {
        #[inline(always)]
        fn default() -> Ppmpr {
            Ppmpr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ppmpr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ppmpr").field("pitch", &self.pitch()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ppmpr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ppmpr {{ pitch: {=u16:?} }}", self.pitch())
        }
    }
    #[doc = "DCMIPP parallel interface control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Prcr(pub u32);
    impl Prcr {
        #[doc = "Embedded synchronization select."]
        #[must_use]
        #[inline(always)]
        pub const fn ess(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Embedded synchronization select."]
        #[inline(always)]
        pub const fn set_ess(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Pixel clock polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn pckpol(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Pixel clock polarity."]
        #[inline(always)]
        pub const fn set_pckpol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Horizontal synchronization polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn hspol(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Horizontal synchronization polarity."]
        #[inline(always)]
        pub const fn set_hspol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Vertical synchronization polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn vspol(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical synchronization polarity."]
        #[inline(always)]
        pub const fn set_vspol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Extended data mode."]
        #[must_use]
        #[inline(always)]
        pub const fn edm(&self) -> super::vals::Edm {
            let val = (self.0 >> 10usize) & 0x07;
            super::vals::Edm::from_bits(val as u8)
        }
        #[doc = "Extended data mode."]
        #[inline(always)]
        pub const fn set_edm(&mut self, val: super::vals::Edm) {
            self.0 = (self.0 & !(0x07 << 10usize)) | (((val.to_bits() as u32) & 0x07) << 10usize);
        }
        #[doc = "Parallel interface enable."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Parallel interface enable."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Input pixel format. Other values: data are captured and output as-is only through the data/dump pipeline (e.g. JPEG or byte input format)."]
        #[must_use]
        #[inline(always)]
        pub const fn format(&self) -> super::vals::Prformat {
            let val = (self.0 >> 16usize) & 0xff;
            super::vals::Prformat::from_bits(val as u8)
        }
        #[doc = "Input pixel format. Other values: data are captured and output as-is only through the data/dump pipeline (e.g. JPEG or byte input format)."]
        #[inline(always)]
        pub const fn set_format(&mut self, val: super::vals::Prformat) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val.to_bits() as u32) & 0xff) << 16usize);
        }
        #[doc = "Swap data (cycle 0 vs. cycle 1) for pixels received on two cycles."]
        #[must_use]
        #[inline(always)]
        pub const fn swapcycles(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Swap data (cycle 0 vs. cycle 1) for pixels received on two cycles."]
        #[inline(always)]
        pub const fn set_swapcycles(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Swap LSB vs. MSB within each received component."]
        #[must_use]
        #[inline(always)]
        pub const fn swapbits(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Swap LSB vs. MSB within each received component."]
        #[inline(always)]
        pub const fn set_swapbits(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
    }
    impl Default for Prcr {
        #[inline(always)]
        fn default() -> Prcr {
            Prcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Prcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Prcr")
                .field("ess", &self.ess())
                .field("pckpol", &self.pckpol())
                .field("hspol", &self.hspol())
                .field("vspol", &self.vspol())
                .field("edm", &self.edm())
                .field("enable", &self.enable())
                .field("format", &self.format())
                .field("swapcycles", &self.swapcycles())
                .field("swapbits", &self.swapbits())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Prcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Prcr {{ ess: {=bool:?}, pckpol: {=bool:?}, hspol: {=bool:?}, vspol: {=bool:?}, edm: {:?}, enable: {=bool:?}, format: {:?}, swapcycles: {=bool:?}, swapbits: {=bool:?} }}",
                self.ess(),
                self.pckpol(),
                self.hspol(),
                self.vspol(),
                self.edm(),
                self.enable(),
                self.format(),
                self.swapcycles(),
                self.swapbits()
            )
        }
    }
    #[doc = "DCMIPP parallel interface embedded synchronization code register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Prescr(pub u32);
    impl Prescr {
        #[doc = "Frame start delimiter code."]
        #[must_use]
        #[inline(always)]
        pub const fn fsc(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Frame start delimiter code."]
        #[inline(always)]
        pub const fn set_fsc(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Line start delimiter code."]
        #[must_use]
        #[inline(always)]
        pub const fn lsc(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Line start delimiter code."]
        #[inline(always)]
        pub const fn set_lsc(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Line end delimiter code."]
        #[must_use]
        #[inline(always)]
        pub const fn lec(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Line end delimiter code."]
        #[inline(always)]
        pub const fn set_lec(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Frame end delimiter code."]
        #[must_use]
        #[inline(always)]
        pub const fn fec(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Frame end delimiter code."]
        #[inline(always)]
        pub const fn set_fec(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Prescr {
        #[inline(always)]
        fn default() -> Prescr {
            Prescr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Prescr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Prescr")
                .field("fsc", &self.fsc())
                .field("lsc", &self.lsc())
                .field("lec", &self.lec())
                .field("fec", &self.fec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Prescr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Prescr {{ fsc: {=u8:?}, lsc: {=u8:?}, lec: {=u8:?}, fec: {=u8:?} }}",
                self.fsc(),
                self.lsc(),
                self.lec(),
                self.fec()
            )
        }
    }
    #[doc = "DCMIPP parallel interface embedded synchronization unmask register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Presur(pub u32);
    impl Presur {
        #[doc = "Frame start delimiter unmask."]
        #[must_use]
        #[inline(always)]
        pub const fn fsu(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Frame start delimiter unmask."]
        #[inline(always)]
        pub const fn set_fsu(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Line start delimiter unmask."]
        #[must_use]
        #[inline(always)]
        pub const fn lsu(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Line start delimiter unmask."]
        #[inline(always)]
        pub const fn set_lsu(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Line end delimiter unmask."]
        #[must_use]
        #[inline(always)]
        pub const fn leu(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Line end delimiter unmask."]
        #[inline(always)]
        pub const fn set_leu(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Frame end delimiter unmask."]
        #[must_use]
        #[inline(always)]
        pub const fn feu(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Frame end delimiter unmask."]
        #[inline(always)]
        pub const fn set_feu(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Presur {
        #[inline(always)]
        fn default() -> Presur {
            Presur(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Presur {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Presur")
                .field("fsu", &self.fsu())
                .field("lsu", &self.lsu())
                .field("leu", &self.leu())
                .field("feu", &self.feu())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Presur {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Presur {{ fsu: {=u8:?}, lsu: {=u8:?}, leu: {=u8:?}, feu: {=u8:?} }}",
                self.fsu(),
                self.lsu(),
                self.leu(),
                self.feu()
            )
        }
    }
    #[doc = "DCMIPP parallel interface interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Prfcr(pub u32);
    impl Prfcr {
        #[doc = "Synchronization error interrupt status clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cerrf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization error interrupt status clear."]
        #[inline(always)]
        pub const fn set_cerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for Prfcr {
        #[inline(always)]
        fn default() -> Prfcr {
            Prfcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Prfcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Prfcr").field("cerrf", &self.cerrf()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Prfcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Prfcr {{ cerrf: {=bool:?} }}", self.cerrf())
        }
    }
    #[doc = "DCMIPP parallel interface interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Prier(pub u32);
    impl Prier {
        #[doc = "Synchronization error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn errie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization error interrupt enable."]
        #[inline(always)]
        pub const fn set_errie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for Prier {
        #[inline(always)]
        fn default() -> Prier {
            Prier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Prier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Prier").field("errie", &self.errie()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Prier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Prier {{ errie: {=bool:?} }}", self.errie())
        }
    }
    #[doc = "DCMIPP parallel interface status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Prsr(pub u32);
    impl Prsr {
        #[doc = "Synchronization error raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn errf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization error raw interrupt status."]
        #[inline(always)]
        pub const fn set_errf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "This bit gives the state of the HSYNC pin with the correct programmed polarity if ENABLE bit is set into the DCMIPP_PRCR register and if the pixel clock is received. It is set during the blanking period whatever the polarity selected in HPOL bit, and cleared otherwise."]
        #[must_use]
        #[inline(always)]
        pub const fn hsync(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "This bit gives the state of the HSYNC pin with the correct programmed polarity if ENABLE bit is set into the DCMIPP_PRCR register and if the pixel clock is received. It is set during the blanking period whatever the polarity selected in HPOL bit, and cleared otherwise."]
        #[inline(always)]
        pub const fn set_hsync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "This bit gives the state of the VSYNC pin with the correct programmed polarity if ENABLE bit is set into the DCMIPP_PRCR register and if the pixel clock is received. It is set during the blanking period whatever the polarity selected in VPOL bit, and cleared otherwise."]
        #[must_use]
        #[inline(always)]
        pub const fn vsync(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "This bit gives the state of the VSYNC pin with the correct programmed polarity if ENABLE bit is set into the DCMIPP_PRCR register and if the pixel clock is received. It is set during the blanking period whatever the polarity selected in VPOL bit, and cleared otherwise."]
        #[inline(always)]
        pub const fn set_vsync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for Prsr {
        #[inline(always)]
        fn default() -> Prsr {
            Prsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Prsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Prsr")
                .field("errf", &self.errf())
                .field("hsync", &self.hsync())
                .field("vsync", &self.vsync())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Prsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Prsr {{ errf: {=bool:?}, hsync: {=bool:?}, vsync: {=bool:?} }}",
                self.errf(),
                self.hsync(),
                self.vsync()
            )
        }
    }
    #[doc = "DCMIPP Pipex ROI1 configuration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ricr1(pub u32);
    impl Ricr1 {
        #[doc = "Horizontal start, from 0 to 4094 pixels wide."]
        #[must_use]
        #[inline(always)]
        pub const fn hstart(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Horizontal start, from 0 to 4094 pixels wide."]
        #[inline(always)]
        pub const fn set_hstart(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Color line blue."]
        #[must_use]
        #[inline(always)]
        pub const fn clb(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x03;
            val as u8
        }
        #[doc = "Color line blue."]
        #[inline(always)]
        pub const fn set_clb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val as u32) & 0x03) << 12usize);
        }
        #[doc = "Color line green."]
        #[must_use]
        #[inline(always)]
        pub const fn clg(&self) -> u8 {
            let val = (self.0 >> 14usize) & 0x03;
            val as u8
        }
        #[doc = "Color line green."]
        #[inline(always)]
        pub const fn set_clg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val as u32) & 0x03) << 14usize);
        }
        #[doc = "Vertical start, from 0 to 4094 pixels high."]
        #[must_use]
        #[inline(always)]
        pub const fn vstart(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Vertical start, from 0 to 4094 pixels high."]
        #[inline(always)]
        pub const fn set_vstart(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
        #[doc = "Color line red."]
        #[must_use]
        #[inline(always)]
        pub const fn clr(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x03;
            val as u8
        }
        #[doc = "Color line red."]
        #[inline(always)]
        pub const fn set_clr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val as u32) & 0x03) << 28usize);
        }
    }
    impl Default for Ricr1 {
        #[inline(always)]
        fn default() -> Ricr1 {
            Ricr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ricr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ricr1")
                .field("hstart", &self.hstart())
                .field("clb", &self.clb())
                .field("clg", &self.clg())
                .field("vstart", &self.vstart())
                .field("clr", &self.clr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ricr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ricr1 {{ hstart: {=u16:?}, clb: {=u8:?}, clg: {=u8:?}, vstart: {=u16:?}, clr: {=u8:?} }}",
                self.hstart(),
                self.clb(),
                self.clg(),
                self.vstart(),
                self.clr()
            )
        }
    }
    #[doc = "DCMIPP Pipex ROI1 configuration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ricr2(pub u32);
    impl Ricr2 {
        #[doc = "Horizontal size, from 0 to 4094 pixels wide."]
        #[must_use]
        #[inline(always)]
        pub const fn hsize(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Horizontal size, from 0 to 4094 pixels wide."]
        #[inline(always)]
        pub const fn set_hsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high."]
        #[must_use]
        #[inline(always)]
        pub const fn vsize(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high."]
        #[inline(always)]
        pub const fn set_vsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Ricr2 {
        #[inline(always)]
        fn default() -> Ricr2 {
            Ricr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ricr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ricr2")
                .field("hsize", &self.hsize())
                .field("vsize", &self.vsize())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ricr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ricr2 {{ hsize: {=u16:?}, vsize: {=u16:?} }}",
                self.hsize(),
                self.vsize()
            )
        }
    }
    #[doc = "DCMIPP Pipex status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Multi-line capture completed raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn linef(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-line capture completed raw interrupt status."]
        #[inline(always)]
        pub const fn set_linef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Frame capture completed raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn framef(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Frame capture completed raw interrupt status."]
        #[inline(always)]
        pub const fn set_framef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "VSYNC raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn vsyncf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "VSYNC raw interrupt status."]
        #[inline(always)]
        pub const fn set_vsyncf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Overrun raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn ovrf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Overrun raw interrupt status."]
        #[inline(always)]
        pub const fn set_ovrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Last line LSB bit, sampled at frame capture complete event."]
        #[must_use]
        #[inline(always)]
        pub const fn lstline(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Last line LSB bit, sampled at frame capture complete event."]
        #[inline(always)]
        pub const fn set_lstline(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Last frame LSB bit, sampled at frame capture complete event. The information is extracted from the frame data number, which can be delivered by the camera through the CSI2 interface."]
        #[must_use]
        #[inline(always)]
        pub const fn lstfrm(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Last frame LSB bit, sampled at frame capture complete event. The information is extracted from the frame data number, which can be delivered by the camera through the CSI2 interface."]
        #[inline(always)]
        pub const fn set_lstfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Capture immediate status."]
        #[must_use]
        #[inline(always)]
        pub const fn cptact(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Capture immediate status."]
        #[inline(always)]
        pub const fn set_cptact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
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
                .field("linef", &self.linef())
                .field("framef", &self.framef())
                .field("vsyncf", &self.vsyncf())
                .field("ovrf", &self.ovrf())
                .field("lstline", &self.lstline())
                .field("lstfrm", &self.lstfrm())
                .field("cptact", &self.cptact())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ linef: {=bool:?}, framef: {=bool:?}, vsyncf: {=bool:?}, ovrf: {=bool:?}, lstline: {=bool:?}, lstfrm: {=bool:?}, cptact: {=bool:?} }}",
                self.linef(),
                self.framef(),
                self.vsyncf(),
                self.ovrf(),
                self.lstline(),
                self.lstfrm(),
                self.cptact()
            )
        }
    }
    #[doc = "DCMIPP Pipex statistics1 control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Stcr(pub u32);
    impl Stcr {
        #[doc = "Statistics enable. 0: statistics are not accumulated, 1: statistics are accumulated."]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Statistics enable. 0: statistics are not accumulated, 1: statistics are accumulated."]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Current bin definition."]
        #[must_use]
        #[inline(always)]
        pub const fn bins(&self) -> u8 {
            let val = (self.0 >> 2usize) & 0x03;
            val as u8
        }
        #[doc = "Current bin definition."]
        #[inline(always)]
        pub const fn set_bins(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
        }
        #[doc = "Statistics source."]
        #[must_use]
        #[inline(always)]
        pub const fn src(&self) -> super::vals::Statsrc {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Statsrc::from_bits(val as u8)
        }
        #[doc = "Statistics source."]
        #[inline(always)]
        pub const fn set_src(&mut self, val: super::vals::Statsrc) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Statistics mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Statistics mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Stcr {
        #[inline(always)]
        fn default() -> Stcr {
            Stcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Stcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Stcr")
                .field("enable", &self.enable())
                .field("bins", &self.bins())
                .field("src", &self.src())
                .field("mode", &self.mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Stcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Stcr {{ enable: {=bool:?}, bins: {=u8:?}, src: {:?}, mode: {=bool:?} }}",
                self.enable(),
                self.bins(),
                self.src(),
                self.mode()
            )
        }
    }
    #[doc = "DCMIPP Pipex statistics 1 status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Stsr(pub u32);
    impl Stsr {
        #[doc = "Accumulation result, divided by 256."]
        #[must_use]
        #[inline(always)]
        pub const fn accu(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Accumulation result, divided by 256."]
        #[inline(always)]
        pub const fn set_accu(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Stsr {
        #[inline(always)]
        fn default() -> Stsr {
            Stsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Stsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Stsr").field("accu", &self.accu()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Stsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Stsr {{ accu: {=u32:?} }}", self.accu())
        }
    }
    #[doc = "DCMIPP Pipex statistics window size register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Stszr(pub u32);
    impl Stszr {
        #[doc = "Horizontal size, from 0 to 4094 pixels wide."]
        #[must_use]
        #[inline(always)]
        pub const fn hsize(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Horizontal size, from 0 to 4094 pixels wide."]
        #[inline(always)]
        pub const fn set_hsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high."]
        #[must_use]
        #[inline(always)]
        pub const fn vsize(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Vertical size, from 0 to 4094 pixels high."]
        #[inline(always)]
        pub const fn set_vsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
        #[doc = "Statistics window crop enable. 0: all pixels are used to compute the statistics, 1: only the rectangle defined by HSTART, VSTART, HSIZE, VSIZE is used."]
        #[must_use]
        #[inline(always)]
        pub const fn cropen(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Statistics window crop enable. 0: all pixels are used to compute the statistics, 1: only the rectangle defined by HSTART, VSTART, HSIZE, VSIZE is used."]
        #[inline(always)]
        pub const fn set_cropen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Stszr {
        #[inline(always)]
        fn default() -> Stszr {
            Stszr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Stszr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Stszr")
                .field("hsize", &self.hsize())
                .field("vsize", &self.vsize())
                .field("cropen", &self.cropen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Stszr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Stszr {{ hsize: {=u16:?}, vsize: {=u16:?}, cropen: {=bool:?} }}",
                self.hsize(),
                self.vsize(),
                self.cropen()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bayertype {
        #[doc = "RGGB"]
        Rggb = 0x0,
        #[doc = "GRBG"]
        Grbg = 0x01,
        #[doc = "GBRG"]
        Gbrg = 0x02,
        #[doc = "BGGR"]
        Bggr = 0x03,
    }
    impl Bayertype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bayertype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bayertype {
        #[inline(always)]
        fn from(val: u8) -> Bayertype {
            Bayertype::from_bits(val)
        }
    }
    impl From<Bayertype> for u8 {
        #[inline(always)]
        fn from(val: Bayertype) -> u8 {
            Bayertype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bsm {
        #[doc = "Interface captures all received data"]
        All = 0x0,
        #[doc = "Interface captures one data out of two"]
        EveryOtherByte = 0x01,
        #[doc = "Interface captures one byte out of four (EDM = 8-bit only)"]
        OneByteOfFour = 0x02,
        #[doc = "Interface captures two bytes out of four (EDM = 8-bit only)"]
        TwoBytesOfFour = 0x03,
    }
    impl Bsm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bsm {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bsm {
        #[inline(always)]
        fn from(val: u8) -> Bsm {
            Bsm::from_bits(val)
        }
    }
    impl From<Bsm> for u8 {
        #[inline(always)]
        fn from(val: Bsm) -> u8 {
            Bsm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dec {
        #[doc = "All pixels/lines are transmitted, no decimation"]
        Div1 = 0x0,
        #[doc = "One out of two transmitted"]
        Div2 = 0x01,
        #[doc = "One out of four transmitted"]
        Div4 = 0x02,
        #[doc = "One out of eight transmitted"]
        Div8 = 0x03,
    }
    impl Dec {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dec {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dec {
        #[inline(always)]
        fn from(val: u8) -> Dec {
            Dec::from_bits(val)
        }
    }
    impl From<Dec> for u8 {
        #[inline(always)]
        fn from(val: Dec) -> u8 {
            Dec::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dtmode {
        #[doc = "Only flow DTIDA from the selected virtual channel is forwarded in the pipe"]
        Dtida = 0x0,
        #[doc = "Flows DTIDA and/or DTIDB from the selected virtual channel are forwarded in the pipe"]
        DtidaDtidb = 0x01,
        #[doc = "All data types from the selected virtual channel except DTIDA and DTIDB are forwarded in the pipe (Pipe0 only)"]
        AllExceptDtidaDtidb = 0x02,
        #[doc = "All data types of the selected virtual channel are forwarded in the pipe (Pipe0 only)"]
        All = 0x03,
    }
    impl Dtmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dtmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dtmode {
        #[inline(always)]
        fn from(val: u8) -> Dtmode {
            Dtmode::from_bits(val)
        }
    }
    impl From<Dtmode> for u8 {
        #[inline(always)]
        fn from(val: Dtmode) -> u8 {
            Dtmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Edm {
        #[doc = "Interface captures 8-bit data on every pixel clock"]
        BitWidth8 = 0x0,
        #[doc = "Interface captures 10-bit data on every pixel clock"]
        BitWidth10 = 0x01,
        #[doc = "Interface captures 12-bit data on every pixel clock"]
        BitWidth12 = 0x02,
        #[doc = "Interface captures 14-bit data on every pixel clock"]
        BitWidth14 = 0x03,
        #[doc = "Interface captures 16-bit data on every pixel clock"]
        BitWidth16 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Edm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Edm {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Edm {
        #[inline(always)]
        fn from(val: u8) -> Edm {
            Edm::from_bits(val)
        }
    }
    impl From<Edm> for u8 {
        #[inline(always)]
        fn from(val: Edm) -> u8 {
            Edm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Frate {
        #[doc = "All frames are captured"]
        All = 0x0,
        #[doc = "One out of two frames captured"]
        Div2 = 0x01,
        #[doc = "One out of four frames captured"]
        Div4 = 0x02,
        #[doc = "One out of eight frames captured"]
        Div8 = 0x03,
    }
    impl Frate {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Frate {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Frate {
        #[inline(always)]
        fn from(val: u8) -> Frate {
            Frate::from_bits(val)
        }
    }
    impl From<Frate> for u8 {
        #[inline(always)]
        fn from(val: Frate) -> u8 {
            Frate::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lines {
        #[doc = "1 line"]
        Lines1 = 0x0,
        #[doc = "2 lines"]
        Lines2 = 0x01,
        #[doc = "4 lines"]
        Lines4 = 0x02,
        #[doc = "8 lines"]
        Lines8 = 0x03,
        #[doc = "16 lines"]
        Lines16 = 0x04,
        #[doc = "32 lines"]
        Lines32 = 0x05,
        #[doc = "64 lines"]
        Lines64 = 0x06,
        #[doc = "128 lines"]
        Lines128 = 0x07,
    }
    impl Lines {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lines {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lines {
        #[inline(always)]
        fn from(val: u8) -> Lines {
            Lines::from_bits(val)
        }
    }
    impl From<Lines> for u8 {
        #[inline(always)]
        fn from(val: Lines) -> u8 {
            Lines::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Memorypage {
        #[doc = "64 bytes"]
        Bytes64 = 0x0,
        #[doc = "128 bytes"]
        Bytes128 = 0x01,
        #[doc = "256 bytes"]
        Bytes256 = 0x02,
        #[doc = "512 bytes"]
        Bytes512 = 0x03,
        #[doc = "1024 bytes"]
        Bytes1024 = 0x04,
        #[doc = "2048 bytes"]
        Bytes2048 = 0x05,
        #[doc = "4096 bytes"]
        Bytes4096 = 0x06,
        #[doc = "8192 bytes"]
        Bytes8192 = 0x07,
    }
    impl Memorypage {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Memorypage {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Memorypage {
        #[inline(always)]
        fn from(val: u8) -> Memorypage {
            Memorypage::from_bits(val)
        }
    }
    impl From<Memorypage> for u8 {
        #[inline(always)]
        fn from(val: Memorypage) -> u8 {
            Memorypage::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ppformat {
        #[doc = "RGB888 or YUV444 1-buffer"]
        Rgb888 = 0x0,
        #[doc = "RGB565 1-buffer"]
        Rgb565 = 0x01,
        #[doc = "ARGB8888 (A = 0xFF)"]
        Argb8888 = 0x02,
        #[doc = "RGBA8888 (A = 0xFF)"]
        Rgba8888 = 0x03,
        #[doc = "Monochrome Y8 or G8 1-buffer"]
        Y8 = 0x04,
        #[doc = "YUV444 1-buffer (32 bpp, FOURCC = AYUV, A = 0xFF)"]
        Yuv444 = 0x05,
        #[doc = "YUV422 1-buffer (16 bpp, FOURCC = YUYV)"]
        Yuv422Yuyv = 0x06,
        #[doc = "YUV422 2-buffer (16 bpp)"]
        Yuv422Semiplanar = 0x07,
        #[doc = "YUV420 2-buffer (12 bpp, FOURCC = NV21, NV12 with SWAPRB = 1)"]
        Yuv420Semiplanar = 0x08,
        #[doc = "YUV420 3-buffer (12 bpp, FOURCC = YV12)"]
        Yuv420Planar = 0x09,
        #[doc = "YUV422 1-buffer (16 bpp, FOURCC = UYVY)"]
        Yuv422Uyvy = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Ppformat {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ppformat {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ppformat {
        #[inline(always)]
        fn from(val: u8) -> Ppformat {
            Ppformat::from_bits(val)
        }
    }
    impl From<Ppformat> for u8 {
        #[inline(always)]
        fn from(val: Ppformat) -> u8 {
            Ppformat::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Prformat(u8);
    impl Prformat {
        #[doc = "YUV422"]
        pub const Yuv422: Self = Self(0x1e);
        #[doc = "RGB565"]
        pub const Rgb565: Self = Self(0x22);
        #[doc = "RGB888 (= YUV444)"]
        pub const Rgb888: Self = Self(0x24);
        #[doc = "RAW8"]
        pub const Raw8: Self = Self(0x2a);
        #[doc = "RAW10"]
        pub const Raw10: Self = Self(0x2b);
        #[doc = "RAW12"]
        pub const Raw12: Self = Self(0x2c);
        #[doc = "RAW14"]
        pub const Raw14: Self = Self(0x2d);
        #[doc = "Monochrome 8-bit"]
        pub const Mono8: Self = Self(0x4a);
        #[doc = "Monochrome 10-bit"]
        pub const Mono10: Self = Self(0x4b);
        #[doc = "Monochrome 12-bit"]
        pub const Mono12: Self = Self(0x4c);
        #[doc = "Monochrome 14-bit"]
        pub const Mono14: Self = Self(0x4d);
        #[doc = "Byte stream (JPEG, compressed video)"]
        pub const Byte: Self = Self(0x5a);
    }
    impl Prformat {
        pub const fn from_bits(val: u8) -> Prformat {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Prformat {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x1e => f.write_str("Yuv422"),
                0x22 => f.write_str("Rgb565"),
                0x24 => f.write_str("Rgb888"),
                0x2a => f.write_str("Raw8"),
                0x2b => f.write_str("Raw10"),
                0x2c => f.write_str("Raw12"),
                0x2d => f.write_str("Raw14"),
                0x4a => f.write_str("Mono8"),
                0x4b => f.write_str("Mono10"),
                0x4c => f.write_str("Mono12"),
                0x4d => f.write_str("Mono14"),
                0x5a => f.write_str("Byte"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Prformat {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x1e => defmt::write!(f, "Yuv422"),
                0x22 => defmt::write!(f, "Rgb565"),
                0x24 => defmt::write!(f, "Rgb888"),
                0x2a => defmt::write!(f, "Raw8"),
                0x2b => defmt::write!(f, "Raw10"),
                0x2c => defmt::write!(f, "Raw12"),
                0x2d => defmt::write!(f, "Raw14"),
                0x4a => defmt::write!(f, "Mono8"),
                0x4b => defmt::write!(f, "Mono10"),
                0x4c => defmt::write!(f, "Mono12"),
                0x4d => defmt::write!(f, "Mono14"),
                0x5a => defmt::write!(f, "Byte"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for Prformat {
        #[inline(always)]
        fn from(val: u8) -> Prformat {
            Prformat::from_bits(val)
        }
    }
    impl From<Prformat> for u8 {
        #[inline(always)]
        fn from(val: Prformat) -> u8 {
            Prformat::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Psfc {
        #[doc = "Frame counter mapped to Pipe0"]
        Pipe0 = 0x0,
        #[doc = "Frame counter mapped to Pipe1"]
        Pipe1 = 0x01,
        #[doc = "Frame counter mapped to Pipe2"]
        Pipe2 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Psfc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Psfc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Psfc {
        #[inline(always)]
        fn from(val: u8) -> Psfc {
            Psfc::from_bits(val)
        }
    }
    impl From<Psfc> for u8 {
        #[inline(always)]
        fn from(val: Psfc) -> u8 {
            Psfc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Roilsz {
        #[doc = "Line width 1 pixel"]
        Pixels1 = 0x0,
        #[doc = "Line width 2 pixels"]
        Pixels2 = 0x01,
        #[doc = "Line width 4 pixels"]
        Pixels4 = 0x02,
        #[doc = "Line width 8 pixels"]
        Pixels8 = 0x03,
    }
    impl Roilsz {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Roilsz {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Roilsz {
        #[inline(always)]
        fn from(val: u8) -> Roilsz {
            Roilsz::from_bits(val)
        }
    }
    impl From<Roilsz> for u8 {
        #[inline(always)]
        fn from(val: Roilsz) -> u8 {
            Roilsz::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Statsrc {
        #[doc = "Red, sampled before black level calibration and exposure (after decimation)"]
        PreRed = 0x0,
        #[doc = "Green, sampled before black level calibration and exposure (after decimation)"]
        PreGreen = 0x01,
        #[doc = "Blue, sampled before black level calibration and exposure (after decimation)"]
        PreBlue = 0x02,
        #[doc = "Luminance, sampled before black level calibration and exposure (after decimation)"]
        PreLuma = 0x03,
        #[doc = "Red, sampled after black level calibration and exposure"]
        PostRed = 0x04,
        #[doc = "Green, sampled after black level calibration and exposure"]
        PostGreen = 0x05,
        #[doc = "Blue, sampled after black level calibration and exposure"]
        PostBlue = 0x06,
        #[doc = "Luminance, sampled after black level calibration and exposure"]
        PostLuma = 0x07,
    }
    impl Statsrc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Statsrc {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Statsrc {
        #[inline(always)]
        fn from(val: u8) -> Statsrc {
            Statsrc::from_bits(val)
        }
    }
    impl From<Statsrc> for u8 {
        #[inline(always)]
        fn from(val: Statsrc) -> u8 {
            Statsrc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Traffic {
        #[doc = "8 bytes"]
        Bytes8 = 0x0,
        #[doc = "16 bytes"]
        Bytes16 = 0x01,
        #[doc = "32 bytes"]
        Bytes32 = 0x02,
        #[doc = "64 bytes"]
        Bytes64 = 0x03,
        #[doc = "128 bytes"]
        Bytes128 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Traffic {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Traffic {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Traffic {
        #[inline(always)]
        fn from(val: u8) -> Traffic {
            Traffic::from_bits(val)
        }
    }
    impl From<Traffic> for u8 {
        #[inline(always)]
        fn from(val: Traffic) -> u8 {
            Traffic::to_bits(val)
        }
    }
}
