#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "High Resolution Timer"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hrtim {
    ptr: *mut u8,
}
unsafe impl Send for Hrtim {}
unsafe impl Sync for Hrtim {}
impl Hrtim {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Master Timer Control Register"]
    #[inline(always)]
    pub const fn mcr(self) -> crate::common::Reg<regs::Mcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Master Timer Interrupt Status Register"]
    #[inline(always)]
    pub const fn misr(self) -> crate::common::Reg<regs::Misr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Master Timer Interrupt Clear Register"]
    #[inline(always)]
    pub const fn micr(self) -> crate::common::Reg<regs::Micr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Master Timer DMA / Interrupt Enable Register"]
    #[inline(always)]
    pub const fn mdier(self) -> crate::common::Reg<regs::Mdier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Master Timer Counter Register"]
    #[inline(always)]
    pub const fn mcntr(self) -> crate::common::Reg<regs::Mcntr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Master Timer Period Register"]
    #[inline(always)]
    pub const fn mper(self) -> crate::common::Reg<regs::Mper, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Master Timer Repetition Register"]
    #[inline(always)]
    pub const fn mrep(self) -> crate::common::Reg<regs::Mrep, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Master Timer Compare X Register"]
    #[inline(always)]
    pub const fn mcmp(self, n: usize) -> crate::common::Reg<regs::Mcmp, crate::common::RW> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(
                self.ptr
                    .wrapping_add(0x1cusize + ([0usize, 8usize, 12usize, 16usize][n] as usize)) as _,
            )
        }
    }
    #[doc = "High Resolution Timer: Timing Unit"]
    #[inline(always)]
    pub const fn tim(self, n: usize) -> HrtimTim {
        assert!(n < 6usize);
        unsafe { HrtimTim::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 256usize) as _) }
    }
    #[doc = "High Resolution Timer: Control Register 1"]
    #[inline(always)]
    pub const fn cr1(self) -> crate::common::Reg<regs::HrtimCr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0700usize) as _) }
    }
    #[doc = "High Resolution Timer: Control Register 2"]
    #[inline(always)]
    pub const fn cr2(self) -> crate::common::Reg<regs::HrtimCr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0704usize) as _) }
    }
    #[doc = "High Resolution Timer: Interrupt Status Register"]
    #[inline(always)]
    pub const fn isr(self) -> crate::common::Reg<regs::HrtimIsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0708usize) as _) }
    }
    #[doc = "High Resolution Timer: Interrupt Clear Register"]
    #[inline(always)]
    pub const fn icr(self) -> crate::common::Reg<regs::HrtimIcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x070cusize) as _) }
    }
    #[doc = "High Resolution Timer: Interrupt Enable Register"]
    #[inline(always)]
    pub const fn ier(self) -> crate::common::Reg<regs::HrtimIer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0710usize) as _) }
    }
    #[doc = "High Resolution Timer: Output Enable Register"]
    #[inline(always)]
    pub const fn oenr(self) -> crate::common::Reg<regs::HrtimOenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0714usize) as _) }
    }
    #[doc = "High Resolution Timer: Output Disable Register"]
    #[inline(always)]
    pub const fn odisr(self) -> crate::common::Reg<regs::HrtimOdisr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0718usize) as _) }
    }
    #[doc = "High Resolution Timer: Output Disable Status Register"]
    #[inline(always)]
    pub const fn odsr(self) -> crate::common::Reg<regs::HrtimOdsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x071cusize) as _) }
    }
    #[doc = "High Resolution Timer: Burst Mode Control Register"]
    #[inline(always)]
    pub const fn bmcr(self) -> crate::common::Reg<regs::HrtimBmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0720usize) as _) }
    }
    #[doc = "High Resolution Timer: Burst Mode Trigger Register"]
    #[inline(always)]
    pub const fn bmtrgr(self) -> crate::common::Reg<regs::HrtimBmtrgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0724usize) as _) }
    }
    #[doc = "High Resolution Timer: Burst Mode Compare Register"]
    #[inline(always)]
    pub const fn bmcmpr(self) -> crate::common::Reg<regs::HrtimBmcmpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0728usize) as _) }
    }
    #[doc = "High Resolution Timer: Burst Mode Period Register"]
    #[inline(always)]
    pub const fn bmper(self) -> crate::common::Reg<regs::HrtimBmper, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x072cusize) as _) }
    }
    #[doc = "High Resolution Timer: Timer External Event Control Register 1"]
    #[inline(always)]
    pub const fn eecr1(self) -> crate::common::Reg<regs::HrtimEecr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0730usize) as _) }
    }
    #[doc = "High Resolution Timer: Timer External Event Control Register 2"]
    #[inline(always)]
    pub const fn eecr2(self) -> crate::common::Reg<regs::HrtimEecr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0734usize) as _) }
    }
    #[doc = "High Resolution Timer: Timer External Event Control Register 3"]
    #[inline(always)]
    pub const fn eecr3(self) -> crate::common::Reg<regs::HrtimEecr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0738usize) as _) }
    }
    #[doc = "High Resolution Timer: ADC Trigger \\[1, 3\\]
Register"]
    #[inline(always)]
    pub const fn adc1r(self, n: usize) -> crate::common::Reg<regs::HrtimAdc1r, crate::common::RW> {
        assert!(n < 2usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x073cusize + ([0usize, 8usize][n] as usize)) as _)
        }
    }
    #[doc = "High Resolution Timer: ADC Trigger \\[2, 4\\]
Register"]
    #[inline(always)]
    pub const fn adc2r(self, n: usize) -> crate::common::Reg<regs::HrtimAdc2r, crate::common::RW> {
        assert!(n < 2usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0740usize + ([0usize, 8usize][n] as usize)) as _)
        }
    }
    #[doc = "High Resolution Timer: DLL Control Register (not available on STM32H7P)"]
    #[inline(always)]
    pub const fn dllcr(self) -> crate::common::Reg<regs::HrtimDllcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x074cusize) as _) }
    }
    #[doc = "High Resolution Timer: Fault Input Register 1"]
    #[inline(always)]
    pub const fn fltinr1(self) -> crate::common::Reg<regs::HrtimFltinr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0750usize) as _) }
    }
    #[doc = "High Resolution Timer: Fault Input Register 2"]
    #[inline(always)]
    pub const fn fltinr2(self) -> crate::common::Reg<regs::HrtimFltinr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0754usize) as _) }
    }
    #[doc = "High Resolution Timer: Burst DMA Master timer update Register"]
    #[inline(always)]
    pub const fn bdmupr(self) -> crate::common::Reg<regs::HrtimBdmupr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0758usize) as _) }
    }
    #[doc = "High Resolution Timer: Burst DMA Timer X update Register"]
    #[inline(always)]
    pub const fn bdtupr(self, n: usize) -> crate::common::Reg<regs::HrtimBdtupr, crate::common::RW> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(
                self.ptr
                    .wrapping_add(0x075cusize + ([0usize, 4usize, 8usize, 12usize, 16usize, 24usize][n] as usize))
                    as _,
            )
        }
    }
    #[doc = "High Resolution Timer: Burst DMA Data Register"]
    #[inline(always)]
    pub const fn bdmadr(self) -> crate::common::Reg<regs::HrtimBdmadr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0770usize) as _) }
    }
    #[doc = "High Resolution Timer: ADC Extended Trigger Register"]
    #[inline(always)]
    pub const fn adcer(self) -> crate::common::Reg<regs::HrtimAdcer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0778usize) as _) }
    }
    #[doc = "High Resolution Timer: ADC Trigger Update Register"]
    #[inline(always)]
    pub const fn adcur(self) -> crate::common::Reg<regs::HrtimAdcur, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x077cusize) as _) }
    }
    #[doc = "High Resolution Timer: ADC Post Scaler Register 1"]
    #[inline(always)]
    pub const fn adcps1(self) -> crate::common::Reg<regs::HrtimAdcps1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0780usize) as _) }
    }
    #[doc = "High Resolution Timer: ADC Post Scaler Register 2"]
    #[inline(always)]
    pub const fn adcps2(self) -> crate::common::Reg<regs::HrtimAdcps2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0784usize) as _) }
    }
    #[doc = "High Resolution Timer: Fault Input Register 3"]
    #[inline(always)]
    pub const fn fltinr3(self) -> crate::common::Reg<regs::HrtimFltinr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0788usize) as _) }
    }
    #[doc = "High Resolution Timer: Fault Input Register 4"]
    #[inline(always)]
    pub const fn fltinr4(self) -> crate::common::Reg<regs::HrtimFltinr4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x078cusize) as _) }
    }
    #[doc = "High Resolution Timer: Fault Input Register 5"]
    #[inline(always)]
    pub const fn fltinr5(self) -> crate::common::Reg<regs::HrtimFltinr5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0790usize) as _) }
    }
    #[doc = "High Resolution Timer: Timer External Event Control Register 4"]
    #[inline(always)]
    pub const fn eecr4(self) -> crate::common::Reg<regs::HrtimEecr4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07a0usize) as _) }
    }
    #[doc = "High Resolution Timer: Timer External Event Control Register 5"]
    #[inline(always)]
    pub const fn eecr5(self) -> crate::common::Reg<regs::HrtimEecr5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07a4usize) as _) }
    }
    #[doc = "High Resolution Timer: Timer External Event Control Register 6"]
    #[inline(always)]
    pub const fn eecr6(self) -> crate::common::Reg<regs::HrtimEecr6, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07a8usize) as _) }
    }
    #[doc = "High Resolution Timer: Timer External Event Control Register 7"]
    #[inline(always)]
    pub const fn eecr7(self) -> crate::common::Reg<regs::HrtimEecr7, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07acusize) as _) }
    }
    #[doc = "High Resolution Timer: Control Register 3"]
    #[inline(always)]
    pub const fn cr3(self) -> crate::common::Reg<regs::HrtimCr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07c0usize) as _) }
    }
    #[doc = "High Resolution Timer: Option Register"]
    #[inline(always)]
    pub const fn or(self) -> crate::common::Reg<regs::HrtimOr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07fcusize) as _) }
    }
}
#[doc = "High Resolution Timer: Timing Unit"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HrtimTim {
    ptr: *mut u8,
}
unsafe impl Send for HrtimTim {}
unsafe impl Sync for HrtimTim {}
impl HrtimTim {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Timer X Control Register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Timxcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Timer X Interrupt Status Register"]
    #[inline(always)]
    pub const fn isr(self) -> crate::common::Reg<regs::Timxisr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Timer X Interrupt Clear Register"]
    #[inline(always)]
    pub const fn icr(self) -> crate::common::Reg<regs::Timxicr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Timer X DMA / Interrupt Enable Register"]
    #[inline(always)]
    pub const fn dier(self) -> crate::common::Reg<regs::Timxdier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Timer X Counter Register"]
    #[inline(always)]
    pub const fn cnt(self) -> crate::common::Reg<regs::Timxcnt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Timer X Period Register"]
    #[inline(always)]
    pub const fn per(self) -> crate::common::Reg<regs::Timxper, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Timer X Repetition Register"]
    #[inline(always)]
    pub const fn rep(self) -> crate::common::Reg<regs::Timxrep, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Timer X Compare X Register"]
    #[inline(always)]
    pub const fn cmp(self, n: usize) -> crate::common::Reg<regs::Timxcmp, crate::common::RW> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(
                self.ptr
                    .wrapping_add(0x1cusize + ([0usize, 8usize, 12usize, 16usize][n] as usize)) as _,
            )
        }
    }
    #[doc = "Timer X Compare 1 Compound Register"]
    #[inline(always)]
    pub const fn cmpc(self, n: usize) -> crate::common::Reg<regs::Timxcmpc, crate::common::RW> {
        assert!(n < 1usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + ([0usize][n] as usize)) as _) }
    }
    #[doc = "Timer X Capture X Register"]
    #[inline(always)]
    pub const fn cpt(self, n: usize) -> crate::common::Reg<regs::Timxcpt, crate::common::R> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize + n * 4usize) as _) }
    }
    #[doc = "Timer X Deadtime Register"]
    #[inline(always)]
    pub const fn dt(self) -> crate::common::Reg<regs::Timxdt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Timer X Output X Set Register"]
    #[inline(always)]
    pub const fn setr(self, n: usize) -> crate::common::Reg<regs::Timxsetr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize + ([0usize, 8usize][n] as usize)) as _) }
    }
    #[doc = "Timer X Output X Reset Register"]
    #[inline(always)]
    pub const fn rstr(self, n: usize) -> crate::common::Reg<regs::Timxsetr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize + ([0usize, 8usize][n] as usize)) as _) }
    }
    #[doc = "Timer X External Event Filtering Register"]
    #[inline(always)]
    pub const fn eef(self, n: usize) -> crate::common::Reg<regs::Timxeef, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize + ([0usize, 4usize][n] as usize)) as _) }
    }
    #[doc = "Timer X Reset Register"]
    #[inline(always)]
    pub const fn rst(self) -> crate::common::Reg<regs::Timxrst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Timer X Chopper Register"]
    #[inline(always)]
    pub const fn chp(self) -> crate::common::Reg<regs::Timxchp, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Timer X Capture X Control Register"]
    #[inline(always)]
    pub const fn ccr(self, n: usize) -> crate::common::Reg<regs::Timxccr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize + ([0usize, 4usize][n] as usize)) as _) }
    }
    #[doc = "Timer X Output Register"]
    #[inline(always)]
    pub const fn outr(self) -> crate::common::Reg<regs::Timxoutr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "Timer X Fault Register"]
    #[inline(always)]
    pub const fn flt(self) -> crate::common::Reg<regs::Timxflt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "Timer X Control Register 2"]
    #[inline(always)]
    pub const fn cr2(self) -> crate::common::Reg<regs::Timxcr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "Timer X External Event Filtering Register 3"]
    #[inline(always)]
    pub const fn eefr3(self) -> crate::common::Reg<regs::Timxeefr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "Timer X External Event Selection Register"]
    #[inline(always)]
    pub const fn eesel(self) -> crate::common::Reg<regs::Timxeesel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
    #[doc = "Timer X Crossbar Override Trigger Register"]
    #[inline(always)]
    pub const fn cotrg(self) -> crate::common::Reg<regs::Timxcotrg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "Timer X Crossbar Override Forcing Event Register"]
    #[inline(always)]
    pub const fn cofe(self) -> crate::common::Reg<regs::Timxcofe, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
    #[doc = "Timer X Crossbar Override Delayed Fault Event Register"]
    #[inline(always)]
    pub const fn code(self) -> crate::common::Reg<regs::Timxcode, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
}
pub mod regs {
    #[doc = "High Resolution Timer: ADC Trigger 1 and 3 Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimAdc1r(pub u32);
    impl HrtimAdc1r {
        #[doc = "ADC trigger 1/3 on master compare X"]
        #[must_use]
        #[inline(always)]
        pub const fn adcmc(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on master compare X"]
        #[inline(always)]
        pub const fn set_adcmc(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "ADC trigger 1/3 on master period"]
        #[must_use]
        #[inline(always)]
        pub const fn adcmper(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on master period"]
        #[inline(always)]
        pub const fn set_adcmper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ADC trigger 1/3 on external event X+1 (X = 0..4)"]
        #[must_use]
        #[inline(always)]
        pub const fn adceev(&self, n: usize) -> bool {
            assert!(n < 5usize);
            let offs = 5usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on external event X+1 (X = 0..4)"]
        #[inline(always)]
        pub const fn set_adceev(&mut self, n: usize, val: bool) {
            assert!(n < 5usize);
            let offs = 5usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "ADC trigger 1/3 on timer F compare 2"]
        #[must_use]
        #[inline(always)]
        pub const fn adctfc2(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer F compare 2"]
        #[inline(always)]
        pub const fn set_adctfc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "ADC trigger 1/3 on timer A compare 3"]
        #[must_use]
        #[inline(always)]
        pub const fn adctac3(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer A compare 3"]
        #[inline(always)]
        pub const fn set_adctac3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "ADC trigger 1/3 on timer A compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctac4(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer A compare 4"]
        #[inline(always)]
        pub const fn set_adctac4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "ADC trigger 1/3 on timer A period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctaper(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer A period"]
        #[inline(always)]
        pub const fn set_adctaper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "ADC trigger 1/3 on timer A reset and counter roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn adctarst(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer A reset and counter roll-over"]
        #[inline(always)]
        pub const fn set_adctarst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "ADC trigger 1/3 on timer F compare 3"]
        #[must_use]
        #[inline(always)]
        pub const fn adctfc3(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer F compare 3"]
        #[inline(always)]
        pub const fn set_adctfc3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "ADC trigger 1/3 on timer B compare 3"]
        #[must_use]
        #[inline(always)]
        pub const fn adctbc3(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer B compare 3"]
        #[inline(always)]
        pub const fn set_adctbc3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "ADC trigger 1/3 on timer B compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctbc4(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer B compare 4"]
        #[inline(always)]
        pub const fn set_adctbc4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "ADC trigger 1/3 on timer B period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctbper(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer B period"]
        #[inline(always)]
        pub const fn set_adctbper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ADC trigger 1/3 on timer B reset and counter roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn adctbrst(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer B reset and counter roll-over"]
        #[inline(always)]
        pub const fn set_adctbrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "ADC trigger 1/3 on timer F compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctfc4(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer F compare 4"]
        #[inline(always)]
        pub const fn set_adctfc4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "ADC trigger 1/3 on timer C compare 3"]
        #[must_use]
        #[inline(always)]
        pub const fn adctcc3(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer C compare 3"]
        #[inline(always)]
        pub const fn set_adctcc3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "ADC trigger 1/3 on timer C compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctcc4(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer C compare 4"]
        #[inline(always)]
        pub const fn set_adctcc4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "ADC trigger 1/3 on timer C period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctcper(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer C period"]
        #[inline(always)]
        pub const fn set_adctcper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "ADC trigger 1/3 on timer F period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctfper(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer F period"]
        #[inline(always)]
        pub const fn set_adctfper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "ADC trigger 1/3 on timer D compare 3"]
        #[must_use]
        #[inline(always)]
        pub const fn adctdc3(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer D compare 3"]
        #[inline(always)]
        pub const fn set_adctdc3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "ADC trigger 1/3 on timer D compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctdc4(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer D compare 4"]
        #[inline(always)]
        pub const fn set_adctdc4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "ADC trigger 1/3 on timer D period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctdper(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer D period"]
        #[inline(always)]
        pub const fn set_adctdper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "ADC trigger 1/3 on timer F reset and counter roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn adctfrst(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer F reset and counter roll-over"]
        #[inline(always)]
        pub const fn set_adctfrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "ADC trigger 1/3 on timer E compare 3"]
        #[must_use]
        #[inline(always)]
        pub const fn adctec3(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer E compare 3"]
        #[inline(always)]
        pub const fn set_adctec3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "ADC trigger 1/3 on timer E compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctec4(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer E compare 4"]
        #[inline(always)]
        pub const fn set_adctec4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "ADC trigger 1/3 on timer E period"]
        #[must_use]
        #[inline(always)]
        pub const fn adcteper(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 1/3 on timer E period"]
        #[inline(always)]
        pub const fn set_adcteper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for HrtimAdc1r {
        #[inline(always)]
        fn default() -> HrtimAdc1r {
            HrtimAdc1r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimAdc1r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimAdc1r")
                .field("adcmc[0]", &self.adcmc(0usize))
                .field("adcmc[1]", &self.adcmc(1usize))
                .field("adcmc[2]", &self.adcmc(2usize))
                .field("adcmc[3]", &self.adcmc(3usize))
                .field("adcmper", &self.adcmper())
                .field("adceev[0]", &self.adceev(0usize))
                .field("adceev[1]", &self.adceev(1usize))
                .field("adceev[2]", &self.adceev(2usize))
                .field("adceev[3]", &self.adceev(3usize))
                .field("adceev[4]", &self.adceev(4usize))
                .field("adctfc2", &self.adctfc2())
                .field("adctac3", &self.adctac3())
                .field("adctac4", &self.adctac4())
                .field("adctaper", &self.adctaper())
                .field("adctarst", &self.adctarst())
                .field("adctfc3", &self.adctfc3())
                .field("adctbc3", &self.adctbc3())
                .field("adctbc4", &self.adctbc4())
                .field("adctbper", &self.adctbper())
                .field("adctbrst", &self.adctbrst())
                .field("adctfc4", &self.adctfc4())
                .field("adctcc3", &self.adctcc3())
                .field("adctcc4", &self.adctcc4())
                .field("adctcper", &self.adctcper())
                .field("adctfper", &self.adctfper())
                .field("adctdc3", &self.adctdc3())
                .field("adctdc4", &self.adctdc4())
                .field("adctdper", &self.adctdper())
                .field("adctfrst", &self.adctfrst())
                .field("adctec3", &self.adctec3())
                .field("adctec4", &self.adctec4())
                .field("adcteper", &self.adcteper())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimAdc1r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimAdc1r {{ adcmc[0]: {=bool:?}, adcmc[1]: {=bool:?}, adcmc[2]: {=bool:?}, adcmc[3]: {=bool:?}, adcmper: {=bool:?}, adceev[0]: {=bool:?}, adceev[1]: {=bool:?}, adceev[2]: {=bool:?}, adceev[3]: {=bool:?}, adceev[4]: {=bool:?}, adctfc2: {=bool:?}, adctac3: {=bool:?}, adctac4: {=bool:?}, adctaper: {=bool:?}, adctarst: {=bool:?}, adctfc3: {=bool:?}, adctbc3: {=bool:?}, adctbc4: {=bool:?}, adctbper: {=bool:?}, adctbrst: {=bool:?}, adctfc4: {=bool:?}, adctcc3: {=bool:?}, adctcc4: {=bool:?}, adctcper: {=bool:?}, adctfper: {=bool:?}, adctdc3: {=bool:?}, adctdc4: {=bool:?}, adctdper: {=bool:?}, adctfrst: {=bool:?}, adctec3: {=bool:?}, adctec4: {=bool:?}, adcteper: {=bool:?} }}",
                self.adcmc(0usize),
                self.adcmc(1usize),
                self.adcmc(2usize),
                self.adcmc(3usize),
                self.adcmper(),
                self.adceev(0usize),
                self.adceev(1usize),
                self.adceev(2usize),
                self.adceev(3usize),
                self.adceev(4usize),
                self.adctfc2(),
                self.adctac3(),
                self.adctac4(),
                self.adctaper(),
                self.adctarst(),
                self.adctfc3(),
                self.adctbc3(),
                self.adctbc4(),
                self.adctbper(),
                self.adctbrst(),
                self.adctfc4(),
                self.adctcc3(),
                self.adctcc4(),
                self.adctcper(),
                self.adctfper(),
                self.adctdc3(),
                self.adctdc4(),
                self.adctdper(),
                self.adctfrst(),
                self.adctec3(),
                self.adctec4(),
                self.adcteper()
            )
        }
    }
    #[doc = "High Resolution Timer: ADC Trigger 2 and 4 Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimAdc2r(pub u32);
    impl HrtimAdc2r {
        #[doc = "ADC trigger 2/4 on master compare X"]
        #[must_use]
        #[inline(always)]
        pub const fn adcmc(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on master compare X"]
        #[inline(always)]
        pub const fn set_adcmc(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "ADC trigger 2/4 on master period"]
        #[must_use]
        #[inline(always)]
        pub const fn adcmper(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on master period"]
        #[inline(always)]
        pub const fn set_adcmper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ADC trigger 2/4 on external event X+6 (X = 0..4)"]
        #[must_use]
        #[inline(always)]
        pub const fn adceev(&self, n: usize) -> bool {
            assert!(n < 5usize);
            let offs = 5usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on external event X+6 (X = 0..4)"]
        #[inline(always)]
        pub const fn set_adceev(&mut self, n: usize, val: bool) {
            assert!(n < 5usize);
            let offs = 5usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "ADC trigger 2/4 on timer A compare 2"]
        #[must_use]
        #[inline(always)]
        pub const fn adctac2(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer A compare 2"]
        #[inline(always)]
        pub const fn set_adctac2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "ADC trigger 2/4 on timer F compare 2"]
        #[must_use]
        #[inline(always)]
        pub const fn adctfc2(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer F compare 2"]
        #[inline(always)]
        pub const fn set_adctfc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "ADC trigger 2/4 on timer A compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctac4(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer A compare 4"]
        #[inline(always)]
        pub const fn set_adctac4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "ADC trigger 2/4 on timer A period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctaper(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer A period"]
        #[inline(always)]
        pub const fn set_adctaper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "ADC trigger 2/4 on timer B compare 2"]
        #[must_use]
        #[inline(always)]
        pub const fn adctbc2(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer B compare 2"]
        #[inline(always)]
        pub const fn set_adctbc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "ADC trigger 2/4 on timer F compare 3"]
        #[must_use]
        #[inline(always)]
        pub const fn adctfc3(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer F compare 3"]
        #[inline(always)]
        pub const fn set_adctfc3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "ADC trigger 2/4 on timer B compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctbc4(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer B compare 4"]
        #[inline(always)]
        pub const fn set_adctbc4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "ADC trigger 2/4 on timer B period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctbper(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer B period"]
        #[inline(always)]
        pub const fn set_adctbper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "ADC trigger 2/4 on timer C compare 2"]
        #[must_use]
        #[inline(always)]
        pub const fn adctcc2(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer C compare 2"]
        #[inline(always)]
        pub const fn set_adctcc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ADC trigger 2/4 on timer F compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctfc4(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer F compare 4"]
        #[inline(always)]
        pub const fn set_adctfc4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "ADC trigger 2/4 on timer C compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctcc4(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer C compare 4"]
        #[inline(always)]
        pub const fn set_adctcc4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "ADC trigger 2/4 on timer C period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctcper(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer C period"]
        #[inline(always)]
        pub const fn set_adctcper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "ADC trigger 2/4 on timer C reset and counter roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn adctcrst(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer C reset and counter roll-over"]
        #[inline(always)]
        pub const fn set_adctcrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "ADC trigger 2/4 on timer D compare 2"]
        #[must_use]
        #[inline(always)]
        pub const fn adctdc2(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer D compare 2"]
        #[inline(always)]
        pub const fn set_adctdc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "ADC trigger 2/4 on timer F period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctfper(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer F period"]
        #[inline(always)]
        pub const fn set_adctfper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "ADC trigger 2/4 on timer D compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctdc4(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer D compare 4"]
        #[inline(always)]
        pub const fn set_adctdc4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "ADC trigger 2/4 on timer D period"]
        #[must_use]
        #[inline(always)]
        pub const fn adctdper(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer D period"]
        #[inline(always)]
        pub const fn set_adctdper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "ADC trigger 2/4 on timer D reset and counter roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn adctdrst(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer D reset and counter roll-over"]
        #[inline(always)]
        pub const fn set_adctdrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "ADC trigger 2/4 on timer E compare 2"]
        #[must_use]
        #[inline(always)]
        pub const fn adctec2(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer E compare 2"]
        #[inline(always)]
        pub const fn set_adctec2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "ADC trigger 2/4 on timer E compare 3"]
        #[must_use]
        #[inline(always)]
        pub const fn adctec3(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer E compare 3"]
        #[inline(always)]
        pub const fn set_adctec3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "ADC trigger 2/4 on timer E compare 4"]
        #[must_use]
        #[inline(always)]
        pub const fn adctec4(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer E compare 4"]
        #[inline(always)]
        pub const fn set_adctec4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "ADC trigger 2/4 on timer E reset and counter roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn adcterst(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger 2/4 on timer E reset and counter roll-over"]
        #[inline(always)]
        pub const fn set_adcterst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for HrtimAdc2r {
        #[inline(always)]
        fn default() -> HrtimAdc2r {
            HrtimAdc2r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimAdc2r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimAdc2r")
                .field("adcmc[0]", &self.adcmc(0usize))
                .field("adcmc[1]", &self.adcmc(1usize))
                .field("adcmc[2]", &self.adcmc(2usize))
                .field("adcmc[3]", &self.adcmc(3usize))
                .field("adcmper", &self.adcmper())
                .field("adceev[0]", &self.adceev(0usize))
                .field("adceev[1]", &self.adceev(1usize))
                .field("adceev[2]", &self.adceev(2usize))
                .field("adceev[3]", &self.adceev(3usize))
                .field("adceev[4]", &self.adceev(4usize))
                .field("adctac2", &self.adctac2())
                .field("adctfc2", &self.adctfc2())
                .field("adctac4", &self.adctac4())
                .field("adctaper", &self.adctaper())
                .field("adctbc2", &self.adctbc2())
                .field("adctfc3", &self.adctfc3())
                .field("adctbc4", &self.adctbc4())
                .field("adctbper", &self.adctbper())
                .field("adctcc2", &self.adctcc2())
                .field("adctfc4", &self.adctfc4())
                .field("adctcc4", &self.adctcc4())
                .field("adctcper", &self.adctcper())
                .field("adctcrst", &self.adctcrst())
                .field("adctdc2", &self.adctdc2())
                .field("adctfper", &self.adctfper())
                .field("adctdc4", &self.adctdc4())
                .field("adctdper", &self.adctdper())
                .field("adctdrst", &self.adctdrst())
                .field("adctec2", &self.adctec2())
                .field("adctec3", &self.adctec3())
                .field("adctec4", &self.adctec4())
                .field("adcterst", &self.adcterst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimAdc2r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimAdc2r {{ adcmc[0]: {=bool:?}, adcmc[1]: {=bool:?}, adcmc[2]: {=bool:?}, adcmc[3]: {=bool:?}, adcmper: {=bool:?}, adceev[0]: {=bool:?}, adceev[1]: {=bool:?}, adceev[2]: {=bool:?}, adceev[3]: {=bool:?}, adceev[4]: {=bool:?}, adctac2: {=bool:?}, adctfc2: {=bool:?}, adctac4: {=bool:?}, adctaper: {=bool:?}, adctbc2: {=bool:?}, adctfc3: {=bool:?}, adctbc4: {=bool:?}, adctbper: {=bool:?}, adctcc2: {=bool:?}, adctfc4: {=bool:?}, adctcc4: {=bool:?}, adctcper: {=bool:?}, adctcrst: {=bool:?}, adctdc2: {=bool:?}, adctfper: {=bool:?}, adctdc4: {=bool:?}, adctdper: {=bool:?}, adctdrst: {=bool:?}, adctec2: {=bool:?}, adctec3: {=bool:?}, adctec4: {=bool:?}, adcterst: {=bool:?} }}",
                self.adcmc(0usize),
                self.adcmc(1usize),
                self.adcmc(2usize),
                self.adcmc(3usize),
                self.adcmper(),
                self.adceev(0usize),
                self.adceev(1usize),
                self.adceev(2usize),
                self.adceev(3usize),
                self.adceev(4usize),
                self.adctac2(),
                self.adctfc2(),
                self.adctac4(),
                self.adctaper(),
                self.adctbc2(),
                self.adctfc3(),
                self.adctbc4(),
                self.adctbper(),
                self.adctcc2(),
                self.adctfc4(),
                self.adctcc4(),
                self.adctcper(),
                self.adctcrst(),
                self.adctdc2(),
                self.adctfper(),
                self.adctdc4(),
                self.adctdper(),
                self.adctdrst(),
                self.adctec2(),
                self.adctec3(),
                self.adctec4(),
                self.adcterst()
            )
        }
    }
    #[doc = "HRTIM ADC Extended Trigger Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimAdcer(pub u32);
    impl HrtimAdcer {
        #[doc = "ADC trigger 5 selection."]
        #[must_use]
        #[inline(always)]
        pub const fn adc5trg(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC trigger 5 selection."]
        #[inline(always)]
        pub const fn set_adc5trg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
        #[doc = "ADC trigger 6 selection."]
        #[must_use]
        #[inline(always)]
        pub const fn adc6trg(&self) -> u8 {
            let val = (self.0 >> 5usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC trigger 6 selection."]
        #[inline(always)]
        pub const fn set_adc6trg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 5usize)) | (((val as u32) & 0x1f) << 5usize);
        }
        #[doc = "ADC trigger 7 selection."]
        #[must_use]
        #[inline(always)]
        pub const fn adc7trg(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC trigger 7 selection."]
        #[inline(always)]
        pub const fn set_adc7trg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 10usize)) | (((val as u32) & 0x1f) << 10usize);
        }
        #[doc = "ADC trigger 8 selection."]
        #[must_use]
        #[inline(always)]
        pub const fn adc8trg(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC trigger 8 selection."]
        #[inline(always)]
        pub const fn set_adc8trg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
        }
        #[doc = "ADC trigger 9 selection."]
        #[must_use]
        #[inline(always)]
        pub const fn adc9trg(&self) -> u8 {
            let val = (self.0 >> 21usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC trigger 9 selection."]
        #[inline(always)]
        pub const fn set_adc9trg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 21usize)) | (((val as u32) & 0x1f) << 21usize);
        }
        #[doc = "ADC trigger 10 selection."]
        #[must_use]
        #[inline(always)]
        pub const fn adc10trg(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC trigger 10 selection."]
        #[inline(always)]
        pub const fn set_adc10trg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 26usize)) | (((val as u32) & 0x1f) << 26usize);
        }
    }
    impl Default for HrtimAdcer {
        #[inline(always)]
        fn default() -> HrtimAdcer {
            HrtimAdcer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimAdcer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimAdcer")
                .field("adc5trg", &self.adc5trg())
                .field("adc6trg", &self.adc6trg())
                .field("adc7trg", &self.adc7trg())
                .field("adc8trg", &self.adc8trg())
                .field("adc9trg", &self.adc9trg())
                .field("adc10trg", &self.adc10trg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimAdcer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimAdcer {{ adc5trg: {=u8:?}, adc6trg: {=u8:?}, adc7trg: {=u8:?}, adc8trg: {=u8:?}, adc9trg: {=u8:?}, adc10trg: {=u8:?} }}",
                self.adc5trg(),
                self.adc6trg(),
                self.adc7trg(),
                self.adc8trg(),
                self.adc9trg(),
                self.adc10trg()
            )
        }
    }
    #[doc = "HRTIM ADC Post Scaler Register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimAdcps1(pub u32);
    impl HrtimAdcps1 {
        #[doc = "ADC 1 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc1psc(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 1 post scaler."]
        #[inline(always)]
        pub const fn set_adc1psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
        #[doc = "ADC 2 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc2psc(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 2 post scaler."]
        #[inline(always)]
        pub const fn set_adc2psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 6usize)) | (((val as u32) & 0x1f) << 6usize);
        }
        #[doc = "ADC 3 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc3psc(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 3 post scaler."]
        #[inline(always)]
        pub const fn set_adc3psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 12usize)) | (((val as u32) & 0x1f) << 12usize);
        }
        #[doc = "ADC 4 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc4psc(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 4 post scaler."]
        #[inline(always)]
        pub const fn set_adc4psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 18usize)) | (((val as u32) & 0x1f) << 18usize);
        }
        #[doc = "ADC 5 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc5psc(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 5 post scaler."]
        #[inline(always)]
        pub const fn set_adc5psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 24usize)) | (((val as u32) & 0x1f) << 24usize);
        }
    }
    impl Default for HrtimAdcps1 {
        #[inline(always)]
        fn default() -> HrtimAdcps1 {
            HrtimAdcps1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimAdcps1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimAdcps1")
                .field("adc1psc", &self.adc1psc())
                .field("adc2psc", &self.adc2psc())
                .field("adc3psc", &self.adc3psc())
                .field("adc4psc", &self.adc4psc())
                .field("adc5psc", &self.adc5psc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimAdcps1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimAdcps1 {{ adc1psc: {=u8:?}, adc2psc: {=u8:?}, adc3psc: {=u8:?}, adc4psc: {=u8:?}, adc5psc: {=u8:?} }}",
                self.adc1psc(),
                self.adc2psc(),
                self.adc3psc(),
                self.adc4psc(),
                self.adc5psc()
            )
        }
    }
    #[doc = "HRTIM ADC Post Scaler Register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimAdcps2(pub u32);
    impl HrtimAdcps2 {
        #[doc = "ADC 6 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc6psc(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 6 post scaler."]
        #[inline(always)]
        pub const fn set_adc6psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
        #[doc = "ADC 7 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc7psc(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 7 post scaler."]
        #[inline(always)]
        pub const fn set_adc7psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 6usize)) | (((val as u32) & 0x1f) << 6usize);
        }
        #[doc = "ADC 8 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc8psc(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 8 post scaler."]
        #[inline(always)]
        pub const fn set_adc8psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 12usize)) | (((val as u32) & 0x1f) << 12usize);
        }
        #[doc = "ADC 9 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc9psc(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 9 post scaler."]
        #[inline(always)]
        pub const fn set_adc9psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 18usize)) | (((val as u32) & 0x1f) << 18usize);
        }
        #[doc = "ADC 10 post scaler."]
        #[must_use]
        #[inline(always)]
        pub const fn adc10psc(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x1f;
            val as u8
        }
        #[doc = "ADC 10 post scaler."]
        #[inline(always)]
        pub const fn set_adc10psc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 24usize)) | (((val as u32) & 0x1f) << 24usize);
        }
    }
    impl Default for HrtimAdcps2 {
        #[inline(always)]
        fn default() -> HrtimAdcps2 {
            HrtimAdcps2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimAdcps2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimAdcps2")
                .field("adc6psc", &self.adc6psc())
                .field("adc7psc", &self.adc7psc())
                .field("adc8psc", &self.adc8psc())
                .field("adc9psc", &self.adc9psc())
                .field("adc10psc", &self.adc10psc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimAdcps2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimAdcps2 {{ adc6psc: {=u8:?}, adc7psc: {=u8:?}, adc8psc: {=u8:?}, adc9psc: {=u8:?}, adc10psc: {=u8:?} }}",
                self.adc6psc(),
                self.adc7psc(),
                self.adc8psc(),
                self.adc9psc(),
                self.adc10psc()
            )
        }
    }
    #[doc = "HRTIM ADC Trigger Update Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimAdcur(pub u32);
    impl HrtimAdcur {
        #[doc = "ADC trigger 5 update source."]
        #[must_use]
        #[inline(always)]
        pub const fn ad5usrc(&self) -> super::vals::Adusrc {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Adusrc::from_bits(val as u8)
        }
        #[doc = "ADC trigger 5 update source."]
        #[inline(always)]
        pub const fn set_ad5usrc(&mut self, val: super::vals::Adusrc) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "ADC trigger 6 update source."]
        #[must_use]
        #[inline(always)]
        pub const fn ad6usrc(&self) -> super::vals::Adusrc {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Adusrc::from_bits(val as u8)
        }
        #[doc = "ADC trigger 6 update source."]
        #[inline(always)]
        pub const fn set_ad6usrc(&mut self, val: super::vals::Adusrc) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "ADC trigger 7 update source."]
        #[must_use]
        #[inline(always)]
        pub const fn ad7usrc(&self) -> super::vals::Adusrc {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Adusrc::from_bits(val as u8)
        }
        #[doc = "ADC trigger 7 update source."]
        #[inline(always)]
        pub const fn set_ad7usrc(&mut self, val: super::vals::Adusrc) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "ADC trigger 8 update source."]
        #[must_use]
        #[inline(always)]
        pub const fn ad8usrc(&self) -> super::vals::Adusrc {
            let val = (self.0 >> 12usize) & 0x07;
            super::vals::Adusrc::from_bits(val as u8)
        }
        #[doc = "ADC trigger 8 update source."]
        #[inline(always)]
        pub const fn set_ad8usrc(&mut self, val: super::vals::Adusrc) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val.to_bits() as u32) & 0x07) << 12usize);
        }
        #[doc = "ADC trigger 9 update source."]
        #[must_use]
        #[inline(always)]
        pub const fn ad9usrc(&self) -> super::vals::Adusrc {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Adusrc::from_bits(val as u8)
        }
        #[doc = "ADC trigger 9 update source."]
        #[inline(always)]
        pub const fn set_ad9usrc(&mut self, val: super::vals::Adusrc) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "ADC trigger 10 update source."]
        #[must_use]
        #[inline(always)]
        pub const fn ad10usrc(&self) -> super::vals::Adusrc {
            let val = (self.0 >> 20usize) & 0x07;
            super::vals::Adusrc::from_bits(val as u8)
        }
        #[doc = "ADC trigger 10 update source."]
        #[inline(always)]
        pub const fn set_ad10usrc(&mut self, val: super::vals::Adusrc) {
            self.0 = (self.0 & !(0x07 << 20usize)) | (((val.to_bits() as u32) & 0x07) << 20usize);
        }
    }
    impl Default for HrtimAdcur {
        #[inline(always)]
        fn default() -> HrtimAdcur {
            HrtimAdcur(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimAdcur {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimAdcur")
                .field("ad5usrc", &self.ad5usrc())
                .field("ad6usrc", &self.ad6usrc())
                .field("ad7usrc", &self.ad7usrc())
                .field("ad8usrc", &self.ad8usrc())
                .field("ad9usrc", &self.ad9usrc())
                .field("ad10usrc", &self.ad10usrc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimAdcur {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimAdcur {{ ad5usrc: {:?}, ad6usrc: {:?}, ad7usrc: {:?}, ad8usrc: {:?}, ad9usrc: {:?}, ad10usrc: {:?} }}",
                self.ad5usrc(),
                self.ad6usrc(),
                self.ad7usrc(),
                self.ad8usrc(),
                self.ad9usrc(),
                self.ad10usrc()
            )
        }
    }
    #[doc = "High Resolution Timer: Burst DMA Data Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimBdmadr(pub u32);
    impl HrtimBdmadr {
        #[doc = "Burst DMA data register."]
        #[must_use]
        #[inline(always)]
        pub const fn bdmadr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Burst DMA data register."]
        #[inline(always)]
        pub const fn set_bdmadr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for HrtimBdmadr {
        #[inline(always)]
        fn default() -> HrtimBdmadr {
            HrtimBdmadr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimBdmadr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimBdmadr").field("bdmadr", &self.bdmadr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimBdmadr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "HrtimBdmadr {{ bdmadr: {=u32:?} }}", self.bdmadr())
        }
    }
    #[doc = "High Resolution Timer: Burst DMA Master timer update Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimBdmupr(pub u32);
    impl HrtimBdmupr {
        #[doc = "MCR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mcr(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "MCR register update enable"]
        #[inline(always)]
        pub const fn set_mcr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "MICR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn micr(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "MICR register update enable"]
        #[inline(always)]
        pub const fn set_micr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "MDIER register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mdier(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "MDIER register update enable"]
        #[inline(always)]
        pub const fn set_mdier(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "MCNT register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mcnt(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "MCNT register update enable"]
        #[inline(always)]
        pub const fn set_mcnt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "MPER register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mper(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "MPER register update enable"]
        #[inline(always)]
        pub const fn set_mper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "MREP register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mrep(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "MREP register update enable"]
        #[inline(always)]
        pub const fn set_mrep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "MCMP register X update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mcmp(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 6usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "MCMP register X update enable"]
        #[inline(always)]
        pub const fn set_mcmp(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 6usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimBdmupr {
        #[inline(always)]
        fn default() -> HrtimBdmupr {
            HrtimBdmupr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimBdmupr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimBdmupr")
                .field("mcr", &self.mcr())
                .field("micr", &self.micr())
                .field("mdier", &self.mdier())
                .field("mcnt", &self.mcnt())
                .field("mper", &self.mper())
                .field("mrep", &self.mrep())
                .field("mcmp[0]", &self.mcmp(0usize))
                .field("mcmp[1]", &self.mcmp(1usize))
                .field("mcmp[2]", &self.mcmp(2usize))
                .field("mcmp[3]", &self.mcmp(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimBdmupr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimBdmupr {{ mcr: {=bool:?}, micr: {=bool:?}, mdier: {=bool:?}, mcnt: {=bool:?}, mper: {=bool:?}, mrep: {=bool:?}, mcmp[0]: {=bool:?}, mcmp[1]: {=bool:?}, mcmp[2]: {=bool:?}, mcmp[3]: {=bool:?} }}",
                self.mcr(),
                self.micr(),
                self.mdier(),
                self.mcnt(),
                self.mper(),
                self.mrep(),
                self.mcmp(0usize),
                self.mcmp(1usize),
                self.mcmp(2usize),
                self.mcmp(3usize)
            )
        }
    }
    #[doc = "High Resolution Timer: Burst DMA Timer X update Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimBdtupr(pub u32);
    impl HrtimBdtupr {
        #[doc = "CR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cr(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CR register update enable"]
        #[inline(always)]
        pub const fn set_cr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "ICR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn icr(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "ICR register update enable"]
        #[inline(always)]
        pub const fn set_icr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DIER register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dier(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DIER register update enable"]
        #[inline(always)]
        pub const fn set_dier(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "CNT register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cnt(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "CNT register update enable"]
        #[inline(always)]
        pub const fn set_cnt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "PER register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn per(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "PER register update enable"]
        #[inline(always)]
        pub const fn set_per(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "REP register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rep(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "REP register update enable"]
        #[inline(always)]
        pub const fn set_rep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CMP register X update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cmp(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 6usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "CMP register X update enable"]
        #[inline(always)]
        pub const fn set_cmp(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 6usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "DTxR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timdtr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "DTxR register update enable"]
        #[inline(always)]
        pub const fn set_timdtr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SET1xR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timset1r(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "SET1xR register update enable"]
        #[inline(always)]
        pub const fn set_timset1r(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "RST1xR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timrst1r(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "RST1xR register update enable"]
        #[inline(always)]
        pub const fn set_timrst1r(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "SET2xR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timset2r(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "SET2xR register update enable"]
        #[inline(always)]
        pub const fn set_timset2r(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "RST2xR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timrst2r(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "RST2xR register update enable"]
        #[inline(always)]
        pub const fn set_timrst2r(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "EEFxR1 register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timeefr1(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "EEFxR1 register update enable"]
        #[inline(always)]
        pub const fn set_timeefr1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "EEFxR2 register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timeefr2(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "EEFxR2 register update enable"]
        #[inline(always)]
        pub const fn set_timeefr2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "RSTxR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timrstr(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "RSTxR register update enable"]
        #[inline(always)]
        pub const fn set_timrstr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "CHPxR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timchpr(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "CHPxR register update enable"]
        #[inline(always)]
        pub const fn set_timchpr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "OUTxR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timoutr(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "OUTxR register update enable"]
        #[inline(always)]
        pub const fn set_timoutr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "FLTxR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timfltr(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "FLTxR register update enable"]
        #[inline(always)]
        pub const fn set_timfltr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "CR2 register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timcr2(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "CR2 register update enable"]
        #[inline(always)]
        pub const fn set_timcr2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "EEFxR3 register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timeefr3(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "EEFxR3 register update enable"]
        #[inline(always)]
        pub const fn set_timeefr3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "EESELxR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timeeselr(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "EESELxR register update enable"]
        #[inline(always)]
        pub const fn set_timeeselr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "COTRGxR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timcotrgr(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "COTRGxR register update enable"]
        #[inline(always)]
        pub const fn set_timcotrgr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "COFExR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timcofer(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "COFExR register update enable"]
        #[inline(always)]
        pub const fn set_timcofer(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "CODExR register update enable"]
        #[must_use]
        #[inline(always)]
        pub const fn timcoder(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "CODExR register update enable"]
        #[inline(always)]
        pub const fn set_timcoder(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
    }
    impl Default for HrtimBdtupr {
        #[inline(always)]
        fn default() -> HrtimBdtupr {
            HrtimBdtupr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimBdtupr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimBdtupr")
                .field("cr", &self.cr())
                .field("icr", &self.icr())
                .field("dier", &self.dier())
                .field("cnt", &self.cnt())
                .field("per", &self.per())
                .field("rep", &self.rep())
                .field("cmp[0]", &self.cmp(0usize))
                .field("cmp[1]", &self.cmp(1usize))
                .field("cmp[2]", &self.cmp(2usize))
                .field("cmp[3]", &self.cmp(3usize))
                .field("timdtr", &self.timdtr())
                .field("timset1r", &self.timset1r())
                .field("timrst1r", &self.timrst1r())
                .field("timset2r", &self.timset2r())
                .field("timrst2r", &self.timrst2r())
                .field("timeefr1", &self.timeefr1())
                .field("timeefr2", &self.timeefr2())
                .field("timrstr", &self.timrstr())
                .field("timchpr", &self.timchpr())
                .field("timoutr", &self.timoutr())
                .field("timfltr", &self.timfltr())
                .field("timcr2", &self.timcr2())
                .field("timeefr3", &self.timeefr3())
                .field("timeeselr", &self.timeeselr())
                .field("timcotrgr", &self.timcotrgr())
                .field("timcofer", &self.timcofer())
                .field("timcoder", &self.timcoder())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimBdtupr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimBdtupr {{ cr: {=bool:?}, icr: {=bool:?}, dier: {=bool:?}, cnt: {=bool:?}, per: {=bool:?}, rep: {=bool:?}, cmp[0]: {=bool:?}, cmp[1]: {=bool:?}, cmp[2]: {=bool:?}, cmp[3]: {=bool:?}, timdtr: {=bool:?}, timset1r: {=bool:?}, timrst1r: {=bool:?}, timset2r: {=bool:?}, timrst2r: {=bool:?}, timeefr1: {=bool:?}, timeefr2: {=bool:?}, timrstr: {=bool:?}, timchpr: {=bool:?}, timoutr: {=bool:?}, timfltr: {=bool:?}, timcr2: {=bool:?}, timeefr3: {=bool:?}, timeeselr: {=bool:?}, timcotrgr: {=bool:?}, timcofer: {=bool:?}, timcoder: {=bool:?} }}",
                self.cr(),
                self.icr(),
                self.dier(),
                self.cnt(),
                self.per(),
                self.rep(),
                self.cmp(0usize),
                self.cmp(1usize),
                self.cmp(2usize),
                self.cmp(3usize),
                self.timdtr(),
                self.timset1r(),
                self.timrst1r(),
                self.timset2r(),
                self.timrst2r(),
                self.timeefr1(),
                self.timeefr2(),
                self.timrstr(),
                self.timchpr(),
                self.timoutr(),
                self.timfltr(),
                self.timcr2(),
                self.timeefr3(),
                self.timeeselr(),
                self.timcotrgr(),
                self.timcofer(),
                self.timcoder()
            )
        }
    }
    #[doc = "High Resolution Timer: Burst Mode Compare Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimBmcmpr(pub u32);
    impl HrtimBmcmpr {
        #[doc = "Burst mode compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn bmcmp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Burst mode compare value."]
        #[inline(always)]
        pub const fn set_bmcmp(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for HrtimBmcmpr {
        #[inline(always)]
        fn default() -> HrtimBmcmpr {
            HrtimBmcmpr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimBmcmpr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimBmcmpr").field("bmcmp", &self.bmcmp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimBmcmpr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "HrtimBmcmpr {{ bmcmp: {=u16:?} }}", self.bmcmp())
        }
    }
    #[doc = "High Resolution Timer: Burst Mode Control Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimBmcr(pub u32);
    impl HrtimBmcr {
        #[doc = "Burst Mode Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn bme(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Burst Mode Enable"]
        #[inline(always)]
        pub const fn set_bme(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Burst Mode Operating Mode"]
        #[must_use]
        #[inline(always)]
        pub const fn bmom(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Burst Mode Operating Mode"]
        #[inline(always)]
        pub const fn set_bmom(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Burst Mode Clock source"]
        #[must_use]
        #[inline(always)]
        pub const fn bmclk(&self) -> super::vals::Bmclk {
            let val = (self.0 >> 2usize) & 0x0f;
            super::vals::Bmclk::from_bits(val as u8)
        }
        #[doc = "Burst Mode Clock source"]
        #[inline(always)]
        pub const fn set_bmclk(&mut self, val: super::vals::Bmclk) {
            self.0 = (self.0 & !(0x0f << 2usize)) | (((val.to_bits() as u32) & 0x0f) << 2usize);
        }
        #[doc = "Burst Mode Prescaler"]
        #[must_use]
        #[inline(always)]
        pub const fn bmprsc(&self) -> super::vals::Bmprsc {
            let val = (self.0 >> 6usize) & 0x0f;
            super::vals::Bmprsc::from_bits(val as u8)
        }
        #[doc = "Burst Mode Prescaler"]
        #[inline(always)]
        pub const fn set_bmprsc(&mut self, val: super::vals::Bmprsc) {
            self.0 = (self.0 & !(0x0f << 6usize)) | (((val.to_bits() as u32) & 0x0f) << 6usize);
        }
        #[doc = "Burst Mode Preload Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn bmpren(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Burst Mode Preload Enable"]
        #[inline(always)]
        pub const fn set_bmpren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Master Timer Burst Mode"]
        #[must_use]
        #[inline(always)]
        pub const fn mtbm(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Master Timer Burst Mode"]
        #[inline(always)]
        pub const fn set_mtbm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Timer X Burst Mode"]
        #[must_use]
        #[inline(always)]
        pub const fn tbm(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 17usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X Burst Mode"]
        #[inline(always)]
        pub const fn set_tbm(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 17usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Burst Mode Status"]
        #[must_use]
        #[inline(always)]
        pub const fn bmstat(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Burst Mode Status"]
        #[inline(always)]
        pub const fn set_bmstat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for HrtimBmcr {
        #[inline(always)]
        fn default() -> HrtimBmcr {
            HrtimBmcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimBmcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimBmcr")
                .field("bme", &self.bme())
                .field("bmom", &self.bmom())
                .field("bmclk", &self.bmclk())
                .field("bmprsc", &self.bmprsc())
                .field("bmpren", &self.bmpren())
                .field("mtbm", &self.mtbm())
                .field("tbm[0]", &self.tbm(0usize))
                .field("tbm[1]", &self.tbm(1usize))
                .field("tbm[2]", &self.tbm(2usize))
                .field("tbm[3]", &self.tbm(3usize))
                .field("tbm[4]", &self.tbm(4usize))
                .field("tbm[5]", &self.tbm(5usize))
                .field("bmstat", &self.bmstat())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimBmcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimBmcr {{ bme: {=bool:?}, bmom: {=bool:?}, bmclk: {:?}, bmprsc: {:?}, bmpren: {=bool:?}, mtbm: {=bool:?}, tbm[0]: {=bool:?}, tbm[1]: {=bool:?}, tbm[2]: {=bool:?}, tbm[3]: {=bool:?}, tbm[4]: {=bool:?}, tbm[5]: {=bool:?}, bmstat: {=bool:?} }}",
                self.bme(),
                self.bmom(),
                self.bmclk(),
                self.bmprsc(),
                self.bmpren(),
                self.mtbm(),
                self.tbm(0usize),
                self.tbm(1usize),
                self.tbm(2usize),
                self.tbm(3usize),
                self.tbm(4usize),
                self.tbm(5usize),
                self.bmstat()
            )
        }
    }
    #[doc = "High Resolution Timer: Burst Mode Period Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimBmper(pub u32);
    impl HrtimBmper {
        #[doc = "Burst mode period."]
        #[must_use]
        #[inline(always)]
        pub const fn bmper(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Burst mode period."]
        #[inline(always)]
        pub const fn set_bmper(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for HrtimBmper {
        #[inline(always)]
        fn default() -> HrtimBmper {
            HrtimBmper(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimBmper {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimBmper").field("bmper", &self.bmper()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimBmper {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "HrtimBmper {{ bmper: {=u16:?} }}", self.bmper())
        }
    }
    #[doc = "High Resolution Timer: Burst Mode Trigger Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimBmtrgr(pub u32);
    impl HrtimBmtrgr {
        #[doc = "Software start"]
        #[must_use]
        #[inline(always)]
        pub const fn sw(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Software start"]
        #[inline(always)]
        pub const fn set_sw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Master reset or roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn mstrst(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Master reset or roll-over"]
        #[inline(always)]
        pub const fn set_mstrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Master repetition"]
        #[must_use]
        #[inline(always)]
        pub const fn mstrep(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Master repetition"]
        #[inline(always)]
        pub const fn set_mstrep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Master Compare X"]
        #[must_use]
        #[inline(always)]
        pub const fn mstcmp(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 3usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Master Compare X"]
        #[inline(always)]
        pub const fn set_mstcmp(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 3usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer A reset or roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn tarst(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Timer A reset or roll-over"]
        #[inline(always)]
        pub const fn set_tarst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Timer A repetition"]
        #[must_use]
        #[inline(always)]
        pub const fn tarep(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Timer A repetition"]
        #[inline(always)]
        pub const fn set_tarep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Timer A compare 1 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tacmp1(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Timer A compare 1 event"]
        #[inline(always)]
        pub const fn set_tacmp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Timer A compare 2 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tacmp2(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Timer A compare 2 event"]
        #[inline(always)]
        pub const fn set_tacmp2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Timer B reset or roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn tbrst(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Timer B reset or roll-over"]
        #[inline(always)]
        pub const fn set_tbrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Timer B repetition"]
        #[must_use]
        #[inline(always)]
        pub const fn tbrep(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Timer B repetition"]
        #[inline(always)]
        pub const fn set_tbrep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Timer B compare 1 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tbcmp1(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Timer B compare 1 event"]
        #[inline(always)]
        pub const fn set_tbcmp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Timer B compare 2 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tbcmp2(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Timer B compare 2 event"]
        #[inline(always)]
        pub const fn set_tbcmp2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Timer C reset or roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn tcrst(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Timer C reset or roll-over"]
        #[inline(always)]
        pub const fn set_tcrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Timer C repetition"]
        #[must_use]
        #[inline(always)]
        pub const fn tcrep(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Timer C repetition"]
        #[inline(always)]
        pub const fn set_tcrep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Timer C compare 1 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tccmp1(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Timer C compare 1 event"]
        #[inline(always)]
        pub const fn set_tccmp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Timer F reset or roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn tfrst(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Timer F reset or roll-over"]
        #[inline(always)]
        pub const fn set_tfrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Timer D reset or roll-over"]
        #[must_use]
        #[inline(always)]
        pub const fn tdrst(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Timer D reset or roll-over"]
        #[inline(always)]
        pub const fn set_tdrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Timer D repetition"]
        #[must_use]
        #[inline(always)]
        pub const fn tdrep(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Timer D repetition"]
        #[inline(always)]
        pub const fn set_tdrep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Timer F repetition"]
        #[must_use]
        #[inline(always)]
        pub const fn tfrep(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Timer F repetition"]
        #[inline(always)]
        pub const fn set_tfrep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Timer D compare 2 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tdcmp2(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Timer D compare 2 event"]
        #[inline(always)]
        pub const fn set_tdcmp2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Timer F compare 1 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tfcmp1(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Timer F compare 1 event"]
        #[inline(always)]
        pub const fn set_tfcmp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Timer E repetition"]
        #[must_use]
        #[inline(always)]
        pub const fn terep(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Timer E repetition"]
        #[inline(always)]
        pub const fn set_terep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Timer E compare 1 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tecmp1(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Timer E compare 1 event"]
        #[inline(always)]
        pub const fn set_tecmp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Timer E compare 2 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tecmp2(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Timer E compare 2 event"]
        #[inline(always)]
        pub const fn set_tecmp2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Timer A period following external event G"]
        #[must_use]
        #[inline(always)]
        pub const fn taeev7(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Timer A period following external event G"]
        #[inline(always)]
        pub const fn set_taeev7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Timer D period following external event H"]
        #[must_use]
        #[inline(always)]
        pub const fn tdeev8(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Timer D period following external event H"]
        #[inline(always)]
        pub const fn set_tdeev8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "External event G (TIMA filters applied)"]
        #[must_use]
        #[inline(always)]
        pub const fn eev7(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "External event G (TIMA filters applied)"]
        #[inline(always)]
        pub const fn set_eev7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "External event H (TIMD filters applied)"]
        #[must_use]
        #[inline(always)]
        pub const fn eev8(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "External event H (TIMD filters applied)"]
        #[inline(always)]
        pub const fn set_eev8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "On-chip event"]
        #[must_use]
        #[inline(always)]
        pub const fn ochpev(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "On-chip event"]
        #[inline(always)]
        pub const fn set_ochpev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for HrtimBmtrgr {
        #[inline(always)]
        fn default() -> HrtimBmtrgr {
            HrtimBmtrgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimBmtrgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimBmtrgr")
                .field("sw", &self.sw())
                .field("mstrst", &self.mstrst())
                .field("mstrep", &self.mstrep())
                .field("mstcmp[0]", &self.mstcmp(0usize))
                .field("mstcmp[1]", &self.mstcmp(1usize))
                .field("mstcmp[2]", &self.mstcmp(2usize))
                .field("mstcmp[3]", &self.mstcmp(3usize))
                .field("tarst", &self.tarst())
                .field("tarep", &self.tarep())
                .field("tacmp1", &self.tacmp1())
                .field("tacmp2", &self.tacmp2())
                .field("tbrst", &self.tbrst())
                .field("tbrep", &self.tbrep())
                .field("tbcmp1", &self.tbcmp1())
                .field("tbcmp2", &self.tbcmp2())
                .field("tcrst", &self.tcrst())
                .field("tcrep", &self.tcrep())
                .field("tccmp1", &self.tccmp1())
                .field("tfrst", &self.tfrst())
                .field("tdrst", &self.tdrst())
                .field("tdrep", &self.tdrep())
                .field("tfrep", &self.tfrep())
                .field("tdcmp2", &self.tdcmp2())
                .field("tfcmp1", &self.tfcmp1())
                .field("terep", &self.terep())
                .field("tecmp1", &self.tecmp1())
                .field("tecmp2", &self.tecmp2())
                .field("taeev7", &self.taeev7())
                .field("tdeev8", &self.tdeev8())
                .field("eev7", &self.eev7())
                .field("eev8", &self.eev8())
                .field("ochpev", &self.ochpev())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimBmtrgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimBmtrgr {{ sw: {=bool:?}, mstrst: {=bool:?}, mstrep: {=bool:?}, mstcmp[0]: {=bool:?}, mstcmp[1]: {=bool:?}, mstcmp[2]: {=bool:?}, mstcmp[3]: {=bool:?}, tarst: {=bool:?}, tarep: {=bool:?}, tacmp1: {=bool:?}, tacmp2: {=bool:?}, tbrst: {=bool:?}, tbrep: {=bool:?}, tbcmp1: {=bool:?}, tbcmp2: {=bool:?}, tcrst: {=bool:?}, tcrep: {=bool:?}, tccmp1: {=bool:?}, tfrst: {=bool:?}, tdrst: {=bool:?}, tdrep: {=bool:?}, tfrep: {=bool:?}, tdcmp2: {=bool:?}, tfcmp1: {=bool:?}, terep: {=bool:?}, tecmp1: {=bool:?}, tecmp2: {=bool:?}, taeev7: {=bool:?}, tdeev8: {=bool:?}, eev7: {=bool:?}, eev8: {=bool:?}, ochpev: {=bool:?} }}",
                self.sw(),
                self.mstrst(),
                self.mstrep(),
                self.mstcmp(0usize),
                self.mstcmp(1usize),
                self.mstcmp(2usize),
                self.mstcmp(3usize),
                self.tarst(),
                self.tarep(),
                self.tacmp1(),
                self.tacmp2(),
                self.tbrst(),
                self.tbrep(),
                self.tbcmp1(),
                self.tbcmp2(),
                self.tcrst(),
                self.tcrep(),
                self.tccmp1(),
                self.tfrst(),
                self.tdrst(),
                self.tdrep(),
                self.tfrep(),
                self.tdcmp2(),
                self.tfcmp1(),
                self.terep(),
                self.tecmp1(),
                self.tecmp2(),
                self.taeev7(),
                self.tdeev8(),
                self.eev7(),
                self.eev8(),
                self.ochpev()
            )
        }
    }
    #[doc = "High Resolution Timer: Control Register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimCr1(pub u32);
    impl HrtimCr1 {
        #[doc = "Master Update Disable"]
        #[must_use]
        #[inline(always)]
        pub const fn mudis(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Master Update Disable"]
        #[inline(always)]
        pub const fn set_mudis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Timer X Update Disable"]
        #[must_use]
        #[inline(always)]
        pub const fn tudis(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 1usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X Update Disable"]
        #[inline(always)]
        pub const fn set_tudis(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 1usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Remote master update disable"]
        #[must_use]
        #[inline(always)]
        pub const fn rmudis(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Remote master update disable"]
        #[inline(always)]
        pub const fn set_rmudis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Remote timer X update disable"]
        #[must_use]
        #[inline(always)]
        pub const fn rtudis(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 9usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Remote timer X update disable"]
        #[inline(always)]
        pub const fn set_rtudis(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 9usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "ADC Trigger X Update Source"]
        #[must_use]
        #[inline(always)]
        pub const fn adusrc(&self, n: usize) -> super::vals::Adusrc {
            assert!(n < 4usize);
            let offs = 16usize + n * 3usize;
            let val = (self.0 >> offs) & 0x07;
            super::vals::Adusrc::from_bits(val as u8)
        }
        #[doc = "ADC Trigger X Update Source"]
        #[inline(always)]
        pub const fn set_adusrc(&mut self, n: usize, val: super::vals::Adusrc) {
            assert!(n < 4usize);
            let offs = 16usize + n * 3usize;
            self.0 = (self.0 & !(0x07 << offs)) | (((val.to_bits() as u32) & 0x07) << offs);
        }
    }
    impl Default for HrtimCr1 {
        #[inline(always)]
        fn default() -> HrtimCr1 {
            HrtimCr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimCr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimCr1")
                .field("mudis", &self.mudis())
                .field("tudis[0]", &self.tudis(0usize))
                .field("tudis[1]", &self.tudis(1usize))
                .field("tudis[2]", &self.tudis(2usize))
                .field("tudis[3]", &self.tudis(3usize))
                .field("tudis[4]", &self.tudis(4usize))
                .field("tudis[5]", &self.tudis(5usize))
                .field("rmudis", &self.rmudis())
                .field("rtudis[0]", &self.rtudis(0usize))
                .field("rtudis[1]", &self.rtudis(1usize))
                .field("rtudis[2]", &self.rtudis(2usize))
                .field("rtudis[3]", &self.rtudis(3usize))
                .field("rtudis[4]", &self.rtudis(4usize))
                .field("rtudis[5]", &self.rtudis(5usize))
                .field("adusrc[0]", &self.adusrc(0usize))
                .field("adusrc[1]", &self.adusrc(1usize))
                .field("adusrc[2]", &self.adusrc(2usize))
                .field("adusrc[3]", &self.adusrc(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimCr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimCr1 {{ mudis: {=bool:?}, tudis[0]: {=bool:?}, tudis[1]: {=bool:?}, tudis[2]: {=bool:?}, tudis[3]: {=bool:?}, tudis[4]: {=bool:?}, tudis[5]: {=bool:?}, rmudis: {=bool:?}, rtudis[0]: {=bool:?}, rtudis[1]: {=bool:?}, rtudis[2]: {=bool:?}, rtudis[3]: {=bool:?}, rtudis[4]: {=bool:?}, rtudis[5]: {=bool:?}, adusrc[0]: {:?}, adusrc[1]: {:?}, adusrc[2]: {:?}, adusrc[3]: {:?} }}",
                self.mudis(),
                self.tudis(0usize),
                self.tudis(1usize),
                self.tudis(2usize),
                self.tudis(3usize),
                self.tudis(4usize),
                self.tudis(5usize),
                self.rmudis(),
                self.rtudis(0usize),
                self.rtudis(1usize),
                self.rtudis(2usize),
                self.rtudis(3usize),
                self.rtudis(4usize),
                self.rtudis(5usize),
                self.adusrc(0usize),
                self.adusrc(1usize),
                self.adusrc(2usize),
                self.adusrc(3usize)
            )
        }
    }
    #[doc = "High Resolution Timer: Control Register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimCr2(pub u32);
    impl HrtimCr2 {
        #[doc = "Master Timer Software Update"]
        #[must_use]
        #[inline(always)]
        pub const fn mswu(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Master Timer Software Update"]
        #[inline(always)]
        pub const fn set_mswu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Timer X Software Update"]
        #[must_use]
        #[inline(always)]
        pub const fn tswu(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 1usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X Software Update"]
        #[inline(always)]
        pub const fn set_tswu(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 1usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Master Counter Software Reset"]
        #[must_use]
        #[inline(always)]
        pub const fn mrst(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Master Counter Software Reset"]
        #[inline(always)]
        pub const fn set_mrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Timer X Counter Software Reset"]
        #[must_use]
        #[inline(always)]
        pub const fn trst(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 9usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X Counter Software Reset"]
        #[inline(always)]
        pub const fn set_trst(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 9usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Swap timer X outputs"]
        #[must_use]
        #[inline(always)]
        pub const fn swp(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Swap timer X outputs"]
        #[inline(always)]
        pub const fn set_swp(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "DMA burst source selection"]
        #[must_use]
        #[inline(always)]
        pub const fn dbss(&self) -> super::vals::Dbss {
            let val = (self.0 >> 24usize) & 0x07;
            super::vals::Dbss::from_bits(val as u8)
        }
        #[doc = "DMA burst source selection"]
        #[inline(always)]
        pub const fn set_dbss(&mut self, val: super::vals::Dbss) {
            self.0 = (self.0 & !(0x07 << 24usize)) | (((val.to_bits() as u32) & 0x07) << 24usize);
        }
    }
    impl Default for HrtimCr2 {
        #[inline(always)]
        fn default() -> HrtimCr2 {
            HrtimCr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimCr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimCr2")
                .field("mswu", &self.mswu())
                .field("tswu[0]", &self.tswu(0usize))
                .field("tswu[1]", &self.tswu(1usize))
                .field("tswu[2]", &self.tswu(2usize))
                .field("tswu[3]", &self.tswu(3usize))
                .field("tswu[4]", &self.tswu(4usize))
                .field("tswu[5]", &self.tswu(5usize))
                .field("mrst", &self.mrst())
                .field("trst[0]", &self.trst(0usize))
                .field("trst[1]", &self.trst(1usize))
                .field("trst[2]", &self.trst(2usize))
                .field("trst[3]", &self.trst(3usize))
                .field("trst[4]", &self.trst(4usize))
                .field("trst[5]", &self.trst(5usize))
                .field("swp[0]", &self.swp(0usize))
                .field("swp[1]", &self.swp(1usize))
                .field("swp[2]", &self.swp(2usize))
                .field("swp[3]", &self.swp(3usize))
                .field("swp[4]", &self.swp(4usize))
                .field("swp[5]", &self.swp(5usize))
                .field("dbss", &self.dbss())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimCr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimCr2 {{ mswu: {=bool:?}, tswu[0]: {=bool:?}, tswu[1]: {=bool:?}, tswu[2]: {=bool:?}, tswu[3]: {=bool:?}, tswu[4]: {=bool:?}, tswu[5]: {=bool:?}, mrst: {=bool:?}, trst[0]: {=bool:?}, trst[1]: {=bool:?}, trst[2]: {=bool:?}, trst[3]: {=bool:?}, trst[4]: {=bool:?}, trst[5]: {=bool:?}, swp[0]: {=bool:?}, swp[1]: {=bool:?}, swp[2]: {=bool:?}, swp[3]: {=bool:?}, swp[4]: {=bool:?}, swp[5]: {=bool:?}, dbss: {:?} }}",
                self.mswu(),
                self.tswu(0usize),
                self.tswu(1usize),
                self.tswu(2usize),
                self.tswu(3usize),
                self.tswu(4usize),
                self.tswu(5usize),
                self.mrst(),
                self.trst(0usize),
                self.trst(1usize),
                self.trst(2usize),
                self.trst(3usize),
                self.trst(4usize),
                self.trst(5usize),
                self.swp(0usize),
                self.swp(1usize),
                self.swp(2usize),
                self.swp(3usize),
                self.swp(4usize),
                self.swp(5usize),
                self.dbss()
            )
        }
    }
    #[doc = "HRTIM control register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimCr3(pub u32);
    impl HrtimCr3 {
        #[doc = "Remote master update disable authorization"]
        #[must_use]
        #[inline(always)]
        pub const fn rmudisa(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Remote master update disable authorization"]
        #[inline(always)]
        pub const fn set_rmudisa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Remote timer X update disable authorization"]
        #[must_use]
        #[inline(always)]
        pub const fn rtudisa(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 1usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Remote timer X update disable authorization"]
        #[inline(always)]
        pub const fn set_rtudisa(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 1usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimCr3 {
        #[inline(always)]
        fn default() -> HrtimCr3 {
            HrtimCr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimCr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimCr3")
                .field("rmudisa", &self.rmudisa())
                .field("rtudisa[0]", &self.rtudisa(0usize))
                .field("rtudisa[1]", &self.rtudisa(1usize))
                .field("rtudisa[2]", &self.rtudisa(2usize))
                .field("rtudisa[3]", &self.rtudisa(3usize))
                .field("rtudisa[4]", &self.rtudisa(4usize))
                .field("rtudisa[5]", &self.rtudisa(5usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimCr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimCr3 {{ rmudisa: {=bool:?}, rtudisa[0]: {=bool:?}, rtudisa[1]: {=bool:?}, rtudisa[2]: {=bool:?}, rtudisa[3]: {=bool:?}, rtudisa[4]: {=bool:?}, rtudisa[5]: {=bool:?} }}",
                self.rmudisa(),
                self.rtudisa(0usize),
                self.rtudisa(1usize),
                self.rtudisa(2usize),
                self.rtudisa(3usize),
                self.rtudisa(4usize),
                self.rtudisa(5usize)
            )
        }
    }
    #[doc = "High Resolution Timer: DLL Control Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimDllcr(pub u32);
    impl HrtimDllcr {
        #[doc = "DLL Calibration Start."]
        #[must_use]
        #[inline(always)]
        pub const fn cal(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DLL Calibration Start."]
        #[inline(always)]
        pub const fn set_cal(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DLL Calibration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn calen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DLL Calibration Enable."]
        #[inline(always)]
        pub const fn set_calen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DLL Calibration rate."]
        #[must_use]
        #[inline(always)]
        pub const fn calrte(&self) -> super::vals::Calrte {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Calrte::from_bits(val as u8)
        }
        #[doc = "DLL Calibration rate."]
        #[inline(always)]
        pub const fn set_calrte(&mut self, val: super::vals::Calrte) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
    }
    impl Default for HrtimDllcr {
        #[inline(always)]
        fn default() -> HrtimDllcr {
            HrtimDllcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimDllcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimDllcr")
                .field("cal", &self.cal())
                .field("calen", &self.calen())
                .field("calrte", &self.calrte())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimDllcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimDllcr {{ cal: {=bool:?}, calen: {=bool:?}, calrte: {:?} }}",
                self.cal(),
                self.calen(),
                self.calrte()
            )
        }
    }
    #[doc = "High Resolution Timer: External Events Control Register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimEecr1(pub u32);
    impl HrtimEecr1 {
        #[doc = "External Event X Source (bits 1:0)"]
        #[must_use]
        #[inline(always)]
        pub const fn eesrc(&self, n: usize) -> u8 {
            assert!(n < 5usize);
            let offs = 0usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x03;
            val as u8
        }
        #[doc = "External Event X Source (bits 1:0)"]
        #[inline(always)]
        pub const fn set_eesrc(&mut self, n: usize, val: u8) {
            assert!(n < 5usize);
            let offs = 0usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x03 << offs)) | (((val as u32) & 0x03) << offs);
        }
        #[doc = "External Event X Polarity"]
        #[must_use]
        #[inline(always)]
        pub const fn eepol(&self, n: usize) -> bool {
            assert!(n < 5usize);
            let offs = 2usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X Polarity"]
        #[inline(always)]
        pub const fn set_eepol(&mut self, n: usize, val: bool) {
            assert!(n < 5usize);
            let offs = 2usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "External Event X Sensitivity"]
        #[must_use]
        #[inline(always)]
        pub const fn eesns(&self, n: usize) -> super::vals::Eesns {
            assert!(n < 5usize);
            let offs = 3usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x03;
            super::vals::Eesns::from_bits(val as u8)
        }
        #[doc = "External Event X Sensitivity"]
        #[inline(always)]
        pub const fn set_eesns(&mut self, n: usize, val: super::vals::Eesns) {
            assert!(n < 5usize);
            let offs = 3usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
        #[doc = "External Event X Fast Mode"]
        #[must_use]
        #[inline(always)]
        pub const fn eefast(&self, n: usize) -> bool {
            assert!(n < 5usize);
            let offs = 5usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X Fast Mode"]
        #[inline(always)]
        pub const fn set_eefast(&mut self, n: usize, val: bool) {
            assert!(n < 5usize);
            let offs = 5usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimEecr1 {
        #[inline(always)]
        fn default() -> HrtimEecr1 {
            HrtimEecr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimEecr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimEecr1")
                .field("eesrc[0]", &self.eesrc(0usize))
                .field("eesrc[1]", &self.eesrc(1usize))
                .field("eesrc[2]", &self.eesrc(2usize))
                .field("eesrc[3]", &self.eesrc(3usize))
                .field("eesrc[4]", &self.eesrc(4usize))
                .field("eepol[0]", &self.eepol(0usize))
                .field("eepol[1]", &self.eepol(1usize))
                .field("eepol[2]", &self.eepol(2usize))
                .field("eepol[3]", &self.eepol(3usize))
                .field("eepol[4]", &self.eepol(4usize))
                .field("eesns[0]", &self.eesns(0usize))
                .field("eesns[1]", &self.eesns(1usize))
                .field("eesns[2]", &self.eesns(2usize))
                .field("eesns[3]", &self.eesns(3usize))
                .field("eesns[4]", &self.eesns(4usize))
                .field("eefast[0]", &self.eefast(0usize))
                .field("eefast[1]", &self.eefast(1usize))
                .field("eefast[2]", &self.eefast(2usize))
                .field("eefast[3]", &self.eefast(3usize))
                .field("eefast[4]", &self.eefast(4usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimEecr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimEecr1 {{ eesrc[0]: {=u8:?}, eesrc[1]: {=u8:?}, eesrc[2]: {=u8:?}, eesrc[3]: {=u8:?}, eesrc[4]: {=u8:?}, eepol[0]: {=bool:?}, eepol[1]: {=bool:?}, eepol[2]: {=bool:?}, eepol[3]: {=bool:?}, eepol[4]: {=bool:?}, eesns[0]: {:?}, eesns[1]: {:?}, eesns[2]: {:?}, eesns[3]: {:?}, eesns[4]: {:?}, eefast[0]: {=bool:?}, eefast[1]: {=bool:?}, eefast[2]: {=bool:?}, eefast[3]: {=bool:?}, eefast[4]: {=bool:?} }}",
                self.eesrc(0usize),
                self.eesrc(1usize),
                self.eesrc(2usize),
                self.eesrc(3usize),
                self.eesrc(4usize),
                self.eepol(0usize),
                self.eepol(1usize),
                self.eepol(2usize),
                self.eepol(3usize),
                self.eepol(4usize),
                self.eesns(0usize),
                self.eesns(1usize),
                self.eesns(2usize),
                self.eesns(3usize),
                self.eesns(4usize),
                self.eefast(0usize),
                self.eefast(1usize),
                self.eefast(2usize),
                self.eefast(3usize),
                self.eefast(4usize)
            )
        }
    }
    #[doc = "High Resolution Timer: External Events Control Register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimEecr2(pub u32);
    impl HrtimEecr2 {
        #[doc = "External Event X Source (bits 1:0)"]
        #[must_use]
        #[inline(always)]
        pub const fn eesrc(&self, n: usize) -> u8 {
            assert!(n < 5usize);
            let offs = 0usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x03;
            val as u8
        }
        #[doc = "External Event X Source (bits 1:0)"]
        #[inline(always)]
        pub const fn set_eesrc(&mut self, n: usize, val: u8) {
            assert!(n < 5usize);
            let offs = 0usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x03 << offs)) | (((val as u32) & 0x03) << offs);
        }
        #[doc = "External Event X Polarity"]
        #[must_use]
        #[inline(always)]
        pub const fn eepol(&self, n: usize) -> bool {
            assert!(n < 5usize);
            let offs = 2usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X Polarity"]
        #[inline(always)]
        pub const fn set_eepol(&mut self, n: usize, val: bool) {
            assert!(n < 5usize);
            let offs = 2usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "External Event X Sensitivity"]
        #[must_use]
        #[inline(always)]
        pub const fn eesns(&self, n: usize) -> super::vals::Eesns {
            assert!(n < 5usize);
            let offs = 3usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x03;
            super::vals::Eesns::from_bits(val as u8)
        }
        #[doc = "External Event X Sensitivity"]
        #[inline(always)]
        pub const fn set_eesns(&mut self, n: usize, val: super::vals::Eesns) {
            assert!(n < 5usize);
            let offs = 3usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
    }
    impl Default for HrtimEecr2 {
        #[inline(always)]
        fn default() -> HrtimEecr2 {
            HrtimEecr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimEecr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimEecr2")
                .field("eesrc[0]", &self.eesrc(0usize))
                .field("eesrc[1]", &self.eesrc(1usize))
                .field("eesrc[2]", &self.eesrc(2usize))
                .field("eesrc[3]", &self.eesrc(3usize))
                .field("eesrc[4]", &self.eesrc(4usize))
                .field("eepol[0]", &self.eepol(0usize))
                .field("eepol[1]", &self.eepol(1usize))
                .field("eepol[2]", &self.eepol(2usize))
                .field("eepol[3]", &self.eepol(3usize))
                .field("eepol[4]", &self.eepol(4usize))
                .field("eesns[0]", &self.eesns(0usize))
                .field("eesns[1]", &self.eesns(1usize))
                .field("eesns[2]", &self.eesns(2usize))
                .field("eesns[3]", &self.eesns(3usize))
                .field("eesns[4]", &self.eesns(4usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimEecr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimEecr2 {{ eesrc[0]: {=u8:?}, eesrc[1]: {=u8:?}, eesrc[2]: {=u8:?}, eesrc[3]: {=u8:?}, eesrc[4]: {=u8:?}, eepol[0]: {=bool:?}, eepol[1]: {=bool:?}, eepol[2]: {=bool:?}, eepol[3]: {=bool:?}, eepol[4]: {=bool:?}, eesns[0]: {:?}, eesns[1]: {:?}, eesns[2]: {:?}, eesns[3]: {:?}, eesns[4]: {:?} }}",
                self.eesrc(0usize),
                self.eesrc(1usize),
                self.eesrc(2usize),
                self.eesrc(3usize),
                self.eesrc(4usize),
                self.eepol(0usize),
                self.eepol(1usize),
                self.eepol(2usize),
                self.eepol(3usize),
                self.eepol(4usize),
                self.eesns(0usize),
                self.eesns(1usize),
                self.eesns(2usize),
                self.eesns(3usize),
                self.eesns(4usize)
            )
        }
    }
    #[doc = "High Resolution Timer: External Events Control Register 3"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimEecr3(pub u32);
    impl HrtimEecr3 {
        #[doc = "External Event X filter"]
        #[must_use]
        #[inline(always)]
        pub const fn eef(&self, n: usize) -> super::vals::Filter {
            assert!(n < 5usize);
            let offs = 0usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x0f;
            super::vals::Filter::from_bits(val as u8)
        }
        #[doc = "External Event X filter"]
        #[inline(always)]
        pub const fn set_eef(&mut self, n: usize, val: super::vals::Filter) {
            assert!(n < 5usize);
            let offs = 0usize + ([0usize, 6usize, 12usize, 18usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x0f << offs)) | (((val.to_bits() as u32) & 0x0f) << offs);
        }
        #[doc = "External Event Sampling Clock Division"]
        #[must_use]
        #[inline(always)]
        pub const fn eevsd(&self) -> super::vals::Samplingdiv {
            let val = (self.0 >> 30usize) & 0x03;
            super::vals::Samplingdiv::from_bits(val as u8)
        }
        #[doc = "External Event Sampling Clock Division"]
        #[inline(always)]
        pub const fn set_eevsd(&mut self, val: super::vals::Samplingdiv) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val.to_bits() as u32) & 0x03) << 30usize);
        }
    }
    impl Default for HrtimEecr3 {
        #[inline(always)]
        fn default() -> HrtimEecr3 {
            HrtimEecr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimEecr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimEecr3")
                .field("eef[0]", &self.eef(0usize))
                .field("eef[1]", &self.eef(1usize))
                .field("eef[2]", &self.eef(2usize))
                .field("eef[3]", &self.eef(3usize))
                .field("eef[4]", &self.eef(4usize))
                .field("eevsd", &self.eevsd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimEecr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimEecr3 {{ eef[0]: {:?}, eef[1]: {:?}, eef[2]: {:?}, eef[3]: {:?}, eef[4]: {:?}, eevsd: {:?} }}",
                self.eef(0usize),
                self.eef(1usize),
                self.eef(2usize),
                self.eef(3usize),
                self.eef(4usize),
                self.eevsd()
            )
        }
    }
    #[doc = "HRTIM timer external event control register 4."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimEecr4(pub u32);
    impl HrtimEecr4 {
        #[doc = "External Event X+11 Source (bits 1:0)"]
        #[must_use]
        #[inline(always)]
        pub const fn eesrc(&self, n: usize) -> u8 {
            assert!(n < 3usize);
            let offs = 0usize + ([0usize, 6usize, 12usize][n] as usize);
            let val = (self.0 >> offs) & 0x03;
            val as u8
        }
        #[doc = "External Event X+11 Source (bits 1:0)"]
        #[inline(always)]
        pub const fn set_eesrc(&mut self, n: usize, val: u8) {
            assert!(n < 3usize);
            let offs = 0usize + ([0usize, 6usize, 12usize][n] as usize);
            self.0 = (self.0 & !(0x03 << offs)) | (((val as u32) & 0x03) << offs);
        }
        #[doc = "External Event X+11 Polarity"]
        #[must_use]
        #[inline(always)]
        pub const fn eepol(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 2usize + ([0usize, 6usize, 12usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X+11 Polarity"]
        #[inline(always)]
        pub const fn set_eepol(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 2usize + ([0usize, 6usize, 12usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "External Event X+11 Sensitivity"]
        #[must_use]
        #[inline(always)]
        pub const fn eesns(&self, n: usize) -> super::vals::Eesns {
            assert!(n < 3usize);
            let offs = 3usize + ([0usize, 6usize, 12usize][n] as usize);
            let val = (self.0 >> offs) & 0x03;
            super::vals::Eesns::from_bits(val as u8)
        }
        #[doc = "External Event X+11 Sensitivity"]
        #[inline(always)]
        pub const fn set_eesns(&mut self, n: usize, val: super::vals::Eesns) {
            assert!(n < 3usize);
            let offs = 3usize + ([0usize, 6usize, 12usize][n] as usize);
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
        #[doc = "External Event X+11 Fast Mode"]
        #[must_use]
        #[inline(always)]
        pub const fn eefast(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 5usize + ([0usize, 6usize, 12usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X+11 Fast Mode"]
        #[inline(always)]
        pub const fn set_eefast(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 5usize + ([0usize, 6usize, 12usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimEecr4 {
        #[inline(always)]
        fn default() -> HrtimEecr4 {
            HrtimEecr4(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimEecr4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimEecr4")
                .field("eesrc[0]", &self.eesrc(0usize))
                .field("eesrc[1]", &self.eesrc(1usize))
                .field("eesrc[2]", &self.eesrc(2usize))
                .field("eepol[0]", &self.eepol(0usize))
                .field("eepol[1]", &self.eepol(1usize))
                .field("eepol[2]", &self.eepol(2usize))
                .field("eesns[0]", &self.eesns(0usize))
                .field("eesns[1]", &self.eesns(1usize))
                .field("eesns[2]", &self.eesns(2usize))
                .field("eefast[0]", &self.eefast(0usize))
                .field("eefast[1]", &self.eefast(1usize))
                .field("eefast[2]", &self.eefast(2usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimEecr4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimEecr4 {{ eesrc[0]: {=u8:?}, eesrc[1]: {=u8:?}, eesrc[2]: {=u8:?}, eepol[0]: {=bool:?}, eepol[1]: {=bool:?}, eepol[2]: {=bool:?}, eesns[0]: {:?}, eesns[1]: {:?}, eesns[2]: {:?}, eefast[0]: {=bool:?}, eefast[1]: {=bool:?}, eefast[2]: {=bool:?} }}",
                self.eesrc(0usize),
                self.eesrc(1usize),
                self.eesrc(2usize),
                self.eepol(0usize),
                self.eepol(1usize),
                self.eepol(2usize),
                self.eesns(0usize),
                self.eesns(1usize),
                self.eesns(2usize),
                self.eefast(0usize),
                self.eefast(1usize),
                self.eefast(2usize)
            )
        }
    }
    #[doc = "HRTIM timer external event control register 5."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimEecr5(pub u32);
    impl HrtimEecr5 {
        #[doc = "External Event X+14 Source (bits 1:0)"]
        #[must_use]
        #[inline(always)]
        pub const fn eesrc(&self, n: usize) -> u8 {
            assert!(n < 3usize);
            let offs = 0usize + ([0usize, 6usize, 12usize][n] as usize);
            let val = (self.0 >> offs) & 0x03;
            val as u8
        }
        #[doc = "External Event X+14 Source (bits 1:0)"]
        #[inline(always)]
        pub const fn set_eesrc(&mut self, n: usize, val: u8) {
            assert!(n < 3usize);
            let offs = 0usize + ([0usize, 6usize, 12usize][n] as usize);
            self.0 = (self.0 & !(0x03 << offs)) | (((val as u32) & 0x03) << offs);
        }
        #[doc = "External Event X+14 Polarity"]
        #[must_use]
        #[inline(always)]
        pub const fn eepol(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 2usize + ([0usize, 6usize, 12usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X+14 Polarity"]
        #[inline(always)]
        pub const fn set_eepol(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 2usize + ([0usize, 6usize, 12usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "External Event X+14 Sensitivity"]
        #[must_use]
        #[inline(always)]
        pub const fn eesns(&self, n: usize) -> super::vals::Eesns {
            assert!(n < 3usize);
            let offs = 3usize + ([0usize, 6usize, 12usize][n] as usize);
            let val = (self.0 >> offs) & 0x03;
            super::vals::Eesns::from_bits(val as u8)
        }
        #[doc = "External Event X+14 Sensitivity"]
        #[inline(always)]
        pub const fn set_eesns(&mut self, n: usize, val: super::vals::Eesns) {
            assert!(n < 3usize);
            let offs = 3usize + ([0usize, 6usize, 12usize][n] as usize);
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
    }
    impl Default for HrtimEecr5 {
        #[inline(always)]
        fn default() -> HrtimEecr5 {
            HrtimEecr5(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimEecr5 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimEecr5")
                .field("eesrc[0]", &self.eesrc(0usize))
                .field("eesrc[1]", &self.eesrc(1usize))
                .field("eesrc[2]", &self.eesrc(2usize))
                .field("eepol[0]", &self.eepol(0usize))
                .field("eepol[1]", &self.eepol(1usize))
                .field("eepol[2]", &self.eepol(2usize))
                .field("eesns[0]", &self.eesns(0usize))
                .field("eesns[1]", &self.eesns(1usize))
                .field("eesns[2]", &self.eesns(2usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimEecr5 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimEecr5 {{ eesrc[0]: {=u8:?}, eesrc[1]: {=u8:?}, eesrc[2]: {=u8:?}, eepol[0]: {=bool:?}, eepol[1]: {=bool:?}, eepol[2]: {=bool:?}, eesns[0]: {:?}, eesns[1]: {:?}, eesns[2]: {:?} }}",
                self.eesrc(0usize),
                self.eesrc(1usize),
                self.eesrc(2usize),
                self.eepol(0usize),
                self.eepol(1usize),
                self.eepol(2usize),
                self.eesns(0usize),
                self.eesns(1usize),
                self.eesns(2usize)
            )
        }
    }
    #[doc = "HRTIM timer external event control register 6."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimEecr6(pub u32);
    impl HrtimEecr6 {
        #[doc = "External Event X+14 filter"]
        #[must_use]
        #[inline(always)]
        pub const fn eef(&self, n: usize) -> super::vals::Filter {
            assert!(n < 3usize);
            let offs = 0usize + ([0usize, 6usize, 12usize][n] as usize);
            let val = (self.0 >> offs) & 0x0f;
            super::vals::Filter::from_bits(val as u8)
        }
        #[doc = "External Event X+14 filter"]
        #[inline(always)]
        pub const fn set_eef(&mut self, n: usize, val: super::vals::Filter) {
            assert!(n < 3usize);
            let offs = 0usize + ([0usize, 6usize, 12usize][n] as usize);
            self.0 = (self.0 & !(0x0f << offs)) | (((val.to_bits() as u32) & 0x0f) << offs);
        }
    }
    impl Default for HrtimEecr6 {
        #[inline(always)]
        fn default() -> HrtimEecr6 {
            HrtimEecr6(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimEecr6 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimEecr6")
                .field("eef[0]", &self.eef(0usize))
                .field("eef[1]", &self.eef(1usize))
                .field("eef[2]", &self.eef(2usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimEecr6 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimEecr6 {{ eef[0]: {:?}, eef[1]: {:?}, eef[2]: {:?} }}",
                self.eef(0usize),
                self.eef(1usize),
                self.eef(2usize)
            )
        }
    }
    #[doc = "HRTIM timer external event control register 7."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimEecr7(pub u32);
    impl HrtimEecr7 {
        #[doc = "External Event X source (bit 2)"]
        #[must_use]
        #[inline(always)]
        pub const fn eesrc_2(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X source (bit 2)"]
        #[inline(always)]
        pub const fn set_eesrc_2(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimEecr7 {
        #[inline(always)]
        fn default() -> HrtimEecr7 {
            HrtimEecr7(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimEecr7 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimEecr7")
                .field("eesrc_2[0]", &self.eesrc_2(0usize))
                .field("eesrc_2[1]", &self.eesrc_2(1usize))
                .field("eesrc_2[2]", &self.eesrc_2(2usize))
                .field("eesrc_2[3]", &self.eesrc_2(3usize))
                .field("eesrc_2[4]", &self.eesrc_2(4usize))
                .field("eesrc_2[5]", &self.eesrc_2(5usize))
                .field("eesrc_2[6]", &self.eesrc_2(6usize))
                .field("eesrc_2[7]", &self.eesrc_2(7usize))
                .field("eesrc_2[8]", &self.eesrc_2(8usize))
                .field("eesrc_2[9]", &self.eesrc_2(9usize))
                .field("eesrc_2[10]", &self.eesrc_2(10usize))
                .field("eesrc_2[11]", &self.eesrc_2(11usize))
                .field("eesrc_2[12]", &self.eesrc_2(12usize))
                .field("eesrc_2[13]", &self.eesrc_2(13usize))
                .field("eesrc_2[14]", &self.eesrc_2(14usize))
                .field("eesrc_2[15]", &self.eesrc_2(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimEecr7 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimEecr7 {{ eesrc_2[0]: {=bool:?}, eesrc_2[1]: {=bool:?}, eesrc_2[2]: {=bool:?}, eesrc_2[3]: {=bool:?}, eesrc_2[4]: {=bool:?}, eesrc_2[5]: {=bool:?}, eesrc_2[6]: {=bool:?}, eesrc_2[7]: {=bool:?}, eesrc_2[8]: {=bool:?}, eesrc_2[9]: {=bool:?}, eesrc_2[10]: {=bool:?}, eesrc_2[11]: {=bool:?}, eesrc_2[12]: {=bool:?}, eesrc_2[13]: {=bool:?}, eesrc_2[14]: {=bool:?}, eesrc_2[15]: {=bool:?} }}",
                self.eesrc_2(0usize),
                self.eesrc_2(1usize),
                self.eesrc_2(2usize),
                self.eesrc_2(3usize),
                self.eesrc_2(4usize),
                self.eesrc_2(5usize),
                self.eesrc_2(6usize),
                self.eesrc_2(7usize),
                self.eesrc_2(8usize),
                self.eesrc_2(9usize),
                self.eesrc_2(10usize),
                self.eesrc_2(11usize),
                self.eesrc_2(12usize),
                self.eesrc_2(13usize),
                self.eesrc_2(14usize),
                self.eesrc_2(15usize)
            )
        }
    }
    #[doc = "High Resolution Timer: Fault Input Register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimFltinr1(pub u32);
    impl HrtimFltinr1 {
        #[doc = "Fault X enable"]
        #[must_use]
        #[inline(always)]
        pub const fn flte(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X enable"]
        #[inline(always)]
        pub const fn set_flte(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X polarity"]
        #[must_use]
        #[inline(always)]
        pub const fn fltp(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 1usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X polarity"]
        #[inline(always)]
        pub const fn set_fltp(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 1usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X source bit 0"]
        #[must_use]
        #[inline(always)]
        pub const fn fltsrc(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 2usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X source bit 0"]
        #[inline(always)]
        pub const fn set_fltsrc(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 2usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X filter"]
        #[must_use]
        #[inline(always)]
        pub const fn fltf(&self, n: usize) -> super::vals::Filter {
            assert!(n < 4usize);
            let offs = 3usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x0f;
            super::vals::Filter::from_bits(val as u8)
        }
        #[doc = "Fault X filter"]
        #[inline(always)]
        pub const fn set_fltf(&mut self, n: usize, val: super::vals::Filter) {
            assert!(n < 4usize);
            let offs = 3usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x0f << offs)) | (((val.to_bits() as u32) & 0x0f) << offs);
        }
        #[doc = "Fault X Lock"]
        #[must_use]
        #[inline(always)]
        pub const fn fltlck(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 7usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X Lock"]
        #[inline(always)]
        pub const fn set_fltlck(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 7usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimFltinr1 {
        #[inline(always)]
        fn default() -> HrtimFltinr1 {
            HrtimFltinr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimFltinr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimFltinr1")
                .field("flte[0]", &self.flte(0usize))
                .field("flte[1]", &self.flte(1usize))
                .field("flte[2]", &self.flte(2usize))
                .field("flte[3]", &self.flte(3usize))
                .field("fltp[0]", &self.fltp(0usize))
                .field("fltp[1]", &self.fltp(1usize))
                .field("fltp[2]", &self.fltp(2usize))
                .field("fltp[3]", &self.fltp(3usize))
                .field("fltsrc[0]", &self.fltsrc(0usize))
                .field("fltsrc[1]", &self.fltsrc(1usize))
                .field("fltsrc[2]", &self.fltsrc(2usize))
                .field("fltsrc[3]", &self.fltsrc(3usize))
                .field("fltf[0]", &self.fltf(0usize))
                .field("fltf[1]", &self.fltf(1usize))
                .field("fltf[2]", &self.fltf(2usize))
                .field("fltf[3]", &self.fltf(3usize))
                .field("fltlck[0]", &self.fltlck(0usize))
                .field("fltlck[1]", &self.fltlck(1usize))
                .field("fltlck[2]", &self.fltlck(2usize))
                .field("fltlck[3]", &self.fltlck(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimFltinr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimFltinr1 {{ flte[0]: {=bool:?}, flte[1]: {=bool:?}, flte[2]: {=bool:?}, flte[3]: {=bool:?}, fltp[0]: {=bool:?}, fltp[1]: {=bool:?}, fltp[2]: {=bool:?}, fltp[3]: {=bool:?}, fltsrc[0]: {=bool:?}, fltsrc[1]: {=bool:?}, fltsrc[2]: {=bool:?}, fltsrc[3]: {=bool:?}, fltf[0]: {:?}, fltf[1]: {:?}, fltf[2]: {:?}, fltf[3]: {:?}, fltlck[0]: {=bool:?}, fltlck[1]: {=bool:?}, fltlck[2]: {=bool:?}, fltlck[3]: {=bool:?} }}",
                self.flte(0usize),
                self.flte(1usize),
                self.flte(2usize),
                self.flte(3usize),
                self.fltp(0usize),
                self.fltp(1usize),
                self.fltp(2usize),
                self.fltp(3usize),
                self.fltsrc(0usize),
                self.fltsrc(1usize),
                self.fltsrc(2usize),
                self.fltsrc(3usize),
                self.fltf(0usize),
                self.fltf(1usize),
                self.fltf(2usize),
                self.fltf(3usize),
                self.fltlck(0usize),
                self.fltlck(1usize),
                self.fltlck(2usize),
                self.fltlck(3usize)
            )
        }
    }
    #[doc = "High Resolution Timer: Fault Input Register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimFltinr2(pub u32);
    impl HrtimFltinr2 {
        #[doc = "Fault X+5 enable"]
        #[must_use]
        #[inline(always)]
        pub const fn flte(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 0usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+5 enable"]
        #[inline(always)]
        pub const fn set_flte(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 0usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X+5 polarity"]
        #[must_use]
        #[inline(always)]
        pub const fn fltp(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 1usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+5 polarity"]
        #[inline(always)]
        pub const fn set_fltp(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 1usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X+5 source bit 0"]
        #[must_use]
        #[inline(always)]
        pub const fn fltsrc(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 2usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+5 source bit 0"]
        #[inline(always)]
        pub const fn set_fltsrc(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 2usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X+5 filter"]
        #[must_use]
        #[inline(always)]
        pub const fn fltf(&self, n: usize) -> super::vals::Filter {
            assert!(n < 2usize);
            let offs = 3usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x0f;
            super::vals::Filter::from_bits(val as u8)
        }
        #[doc = "Fault X+5 filter"]
        #[inline(always)]
        pub const fn set_fltf(&mut self, n: usize, val: super::vals::Filter) {
            assert!(n < 2usize);
            let offs = 3usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x0f << offs)) | (((val.to_bits() as u32) & 0x0f) << offs);
        }
        #[doc = "Fault X+5 Lock"]
        #[must_use]
        #[inline(always)]
        pub const fn fltlck(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 7usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+5 Lock"]
        #[inline(always)]
        pub const fn set_fltlck(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 7usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X source bit 1"]
        #[must_use]
        #[inline(always)]
        pub const fn fltsrc_1(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X source bit 1"]
        #[inline(always)]
        pub const fn set_fltsrc_1(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault Sampling clock division"]
        #[must_use]
        #[inline(always)]
        pub const fn fltsd(&self) -> super::vals::Samplingdiv {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Samplingdiv::from_bits(val as u8)
        }
        #[doc = "Fault Sampling clock division"]
        #[inline(always)]
        pub const fn set_fltsd(&mut self, val: super::vals::Samplingdiv) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
    }
    impl Default for HrtimFltinr2 {
        #[inline(always)]
        fn default() -> HrtimFltinr2 {
            HrtimFltinr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimFltinr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimFltinr2")
                .field("flte[0]", &self.flte(0usize))
                .field("flte[1]", &self.flte(1usize))
                .field("fltp[0]", &self.fltp(0usize))
                .field("fltp[1]", &self.fltp(1usize))
                .field("fltsrc[0]", &self.fltsrc(0usize))
                .field("fltsrc[1]", &self.fltsrc(1usize))
                .field("fltf[0]", &self.fltf(0usize))
                .field("fltf[1]", &self.fltf(1usize))
                .field("fltlck[0]", &self.fltlck(0usize))
                .field("fltlck[1]", &self.fltlck(1usize))
                .field("fltsrc_1[0]", &self.fltsrc_1(0usize))
                .field("fltsrc_1[1]", &self.fltsrc_1(1usize))
                .field("fltsrc_1[2]", &self.fltsrc_1(2usize))
                .field("fltsrc_1[3]", &self.fltsrc_1(3usize))
                .field("fltsrc_1[4]", &self.fltsrc_1(4usize))
                .field("fltsrc_1[5]", &self.fltsrc_1(5usize))
                .field("fltsrc_1[6]", &self.fltsrc_1(6usize))
                .field("fltsrc_1[7]", &self.fltsrc_1(7usize))
                .field("fltsd", &self.fltsd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimFltinr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimFltinr2 {{ flte[0]: {=bool:?}, flte[1]: {=bool:?}, fltp[0]: {=bool:?}, fltp[1]: {=bool:?}, fltsrc[0]: {=bool:?}, fltsrc[1]: {=bool:?}, fltf[0]: {:?}, fltf[1]: {:?}, fltlck[0]: {=bool:?}, fltlck[1]: {=bool:?}, fltsrc_1[0]: {=bool:?}, fltsrc_1[1]: {=bool:?}, fltsrc_1[2]: {=bool:?}, fltsrc_1[3]: {=bool:?}, fltsrc_1[4]: {=bool:?}, fltsrc_1[5]: {=bool:?}, fltsrc_1[6]: {=bool:?}, fltsrc_1[7]: {=bool:?}, fltsd: {:?} }}",
                self.flte(0usize),
                self.flte(1usize),
                self.fltp(0usize),
                self.fltp(1usize),
                self.fltsrc(0usize),
                self.fltsrc(1usize),
                self.fltf(0usize),
                self.fltf(1usize),
                self.fltlck(0usize),
                self.fltlck(1usize),
                self.fltsrc_1(0usize),
                self.fltsrc_1(1usize),
                self.fltsrc_1(2usize),
                self.fltsrc_1(3usize),
                self.fltsrc_1(4usize),
                self.fltsrc_1(5usize),
                self.fltsrc_1(6usize),
                self.fltsrc_1(7usize),
                self.fltsd()
            )
        }
    }
    #[doc = "HRTIM fault input register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimFltinr3(pub u32);
    impl HrtimFltinr3 {
        #[doc = "Fault X blanking enable"]
        #[must_use]
        #[inline(always)]
        pub const fn fltblke(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X blanking enable"]
        #[inline(always)]
        pub const fn set_fltblke(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X blanking source"]
        #[must_use]
        #[inline(always)]
        pub const fn fltblks(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 1usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X blanking source"]
        #[inline(always)]
        pub const fn set_fltblks(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 1usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X counter"]
        #[must_use]
        #[inline(always)]
        pub const fn fltcnt(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 2usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x0f;
            val as u8
        }
        #[doc = "Fault X counter"]
        #[inline(always)]
        pub const fn set_fltcnt(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 2usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x0f << offs)) | (((val as u32) & 0x0f) << offs);
        }
        #[doc = "Fault X counter reset"]
        #[must_use]
        #[inline(always)]
        pub const fn fltcres(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 6usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X counter reset"]
        #[inline(always)]
        pub const fn set_fltcres(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 6usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X reset mode"]
        #[must_use]
        #[inline(always)]
        pub const fn fltrstm(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 7usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X reset mode"]
        #[inline(always)]
        pub const fn set_fltrstm(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 7usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimFltinr3 {
        #[inline(always)]
        fn default() -> HrtimFltinr3 {
            HrtimFltinr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimFltinr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimFltinr3")
                .field("fltblke[0]", &self.fltblke(0usize))
                .field("fltblke[1]", &self.fltblke(1usize))
                .field("fltblke[2]", &self.fltblke(2usize))
                .field("fltblke[3]", &self.fltblke(3usize))
                .field("fltblks[0]", &self.fltblks(0usize))
                .field("fltblks[1]", &self.fltblks(1usize))
                .field("fltblks[2]", &self.fltblks(2usize))
                .field("fltblks[3]", &self.fltblks(3usize))
                .field("fltcnt[0]", &self.fltcnt(0usize))
                .field("fltcnt[1]", &self.fltcnt(1usize))
                .field("fltcnt[2]", &self.fltcnt(2usize))
                .field("fltcnt[3]", &self.fltcnt(3usize))
                .field("fltcres[0]", &self.fltcres(0usize))
                .field("fltcres[1]", &self.fltcres(1usize))
                .field("fltcres[2]", &self.fltcres(2usize))
                .field("fltcres[3]", &self.fltcres(3usize))
                .field("fltrstm[0]", &self.fltrstm(0usize))
                .field("fltrstm[1]", &self.fltrstm(1usize))
                .field("fltrstm[2]", &self.fltrstm(2usize))
                .field("fltrstm[3]", &self.fltrstm(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimFltinr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimFltinr3 {{ fltblke[0]: {=bool:?}, fltblke[1]: {=bool:?}, fltblke[2]: {=bool:?}, fltblke[3]: {=bool:?}, fltblks[0]: {=bool:?}, fltblks[1]: {=bool:?}, fltblks[2]: {=bool:?}, fltblks[3]: {=bool:?}, fltcnt[0]: {=u8:?}, fltcnt[1]: {=u8:?}, fltcnt[2]: {=u8:?}, fltcnt[3]: {=u8:?}, fltcres[0]: {=bool:?}, fltcres[1]: {=bool:?}, fltcres[2]: {=bool:?}, fltcres[3]: {=bool:?}, fltrstm[0]: {=bool:?}, fltrstm[1]: {=bool:?}, fltrstm[2]: {=bool:?}, fltrstm[3]: {=bool:?} }}",
                self.fltblke(0usize),
                self.fltblke(1usize),
                self.fltblke(2usize),
                self.fltblke(3usize),
                self.fltblks(0usize),
                self.fltblks(1usize),
                self.fltblks(2usize),
                self.fltblks(3usize),
                self.fltcnt(0usize),
                self.fltcnt(1usize),
                self.fltcnt(2usize),
                self.fltcnt(3usize),
                self.fltcres(0usize),
                self.fltcres(1usize),
                self.fltcres(2usize),
                self.fltcres(3usize),
                self.fltrstm(0usize),
                self.fltrstm(1usize),
                self.fltrstm(2usize),
                self.fltrstm(3usize)
            )
        }
    }
    #[doc = "HRTIM fault input register 4."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimFltinr4(pub u32);
    impl HrtimFltinr4 {
        #[doc = "Fault X+5 blanking enable"]
        #[must_use]
        #[inline(always)]
        pub const fn fltblke(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+5 blanking enable"]
        #[inline(always)]
        pub const fn set_fltblke(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X+5 blanking source"]
        #[must_use]
        #[inline(always)]
        pub const fn fltblks(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 1usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+5 blanking source"]
        #[inline(always)]
        pub const fn set_fltblks(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 1usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X+5 counter"]
        #[must_use]
        #[inline(always)]
        pub const fn fltcnt(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 2usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x0f;
            val as u8
        }
        #[doc = "Fault X+5 counter"]
        #[inline(always)]
        pub const fn set_fltcnt(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 2usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x0f << offs)) | (((val as u32) & 0x0f) << offs);
        }
        #[doc = "Fault X+5 counter reset"]
        #[must_use]
        #[inline(always)]
        pub const fn fltcres(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 6usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+5 counter reset"]
        #[inline(always)]
        pub const fn set_fltcres(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 6usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X+5 reset mode"]
        #[must_use]
        #[inline(always)]
        pub const fn fltrstm(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 7usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+5 reset mode"]
        #[inline(always)]
        pub const fn set_fltrstm(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 7usize + ([0usize, 8usize, 16usize, 24usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimFltinr4 {
        #[inline(always)]
        fn default() -> HrtimFltinr4 {
            HrtimFltinr4(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimFltinr4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimFltinr4")
                .field("fltblke[0]", &self.fltblke(0usize))
                .field("fltblke[1]", &self.fltblke(1usize))
                .field("fltblke[2]", &self.fltblke(2usize))
                .field("fltblke[3]", &self.fltblke(3usize))
                .field("fltblks[0]", &self.fltblks(0usize))
                .field("fltblks[1]", &self.fltblks(1usize))
                .field("fltblks[2]", &self.fltblks(2usize))
                .field("fltblks[3]", &self.fltblks(3usize))
                .field("fltcnt[0]", &self.fltcnt(0usize))
                .field("fltcnt[1]", &self.fltcnt(1usize))
                .field("fltcnt[2]", &self.fltcnt(2usize))
                .field("fltcnt[3]", &self.fltcnt(3usize))
                .field("fltcres[0]", &self.fltcres(0usize))
                .field("fltcres[1]", &self.fltcres(1usize))
                .field("fltcres[2]", &self.fltcres(2usize))
                .field("fltcres[3]", &self.fltcres(3usize))
                .field("fltrstm[0]", &self.fltrstm(0usize))
                .field("fltrstm[1]", &self.fltrstm(1usize))
                .field("fltrstm[2]", &self.fltrstm(2usize))
                .field("fltrstm[3]", &self.fltrstm(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimFltinr4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimFltinr4 {{ fltblke[0]: {=bool:?}, fltblke[1]: {=bool:?}, fltblke[2]: {=bool:?}, fltblke[3]: {=bool:?}, fltblks[0]: {=bool:?}, fltblks[1]: {=bool:?}, fltblks[2]: {=bool:?}, fltblks[3]: {=bool:?}, fltcnt[0]: {=u8:?}, fltcnt[1]: {=u8:?}, fltcnt[2]: {=u8:?}, fltcnt[3]: {=u8:?}, fltcres[0]: {=bool:?}, fltcres[1]: {=bool:?}, fltcres[2]: {=bool:?}, fltcres[3]: {=bool:?}, fltrstm[0]: {=bool:?}, fltrstm[1]: {=bool:?}, fltrstm[2]: {=bool:?}, fltrstm[3]: {=bool:?} }}",
                self.fltblke(0usize),
                self.fltblke(1usize),
                self.fltblke(2usize),
                self.fltblke(3usize),
                self.fltblks(0usize),
                self.fltblks(1usize),
                self.fltblks(2usize),
                self.fltblks(3usize),
                self.fltcnt(0usize),
                self.fltcnt(1usize),
                self.fltcnt(2usize),
                self.fltcnt(3usize),
                self.fltcres(0usize),
                self.fltcres(1usize),
                self.fltcres(2usize),
                self.fltcres(3usize),
                self.fltrstm(0usize),
                self.fltrstm(1usize),
                self.fltrstm(2usize),
                self.fltrstm(3usize)
            )
        }
    }
    #[doc = "HRTIM fault input register 5."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimFltinr5(pub u32);
    impl HrtimFltinr5 {
        #[doc = "Fault X+7 enable"]
        #[must_use]
        #[inline(always)]
        pub const fn flte(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 0usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+7 enable"]
        #[inline(always)]
        pub const fn set_flte(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 0usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X+7 polarity"]
        #[must_use]
        #[inline(always)]
        pub const fn fltp(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 1usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+7 polarity"]
        #[inline(always)]
        pub const fn set_fltp(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 1usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X+7 source bit 0"]
        #[must_use]
        #[inline(always)]
        pub const fn fltsrc(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 2usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+7 source bit 0"]
        #[inline(always)]
        pub const fn set_fltsrc(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 2usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault X+7 filter"]
        #[must_use]
        #[inline(always)]
        pub const fn fltf(&self, n: usize) -> super::vals::Filter {
            assert!(n < 2usize);
            let offs = 3usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x0f;
            super::vals::Filter::from_bits(val as u8)
        }
        #[doc = "Fault X+7 filter"]
        #[inline(always)]
        pub const fn set_fltf(&mut self, n: usize, val: super::vals::Filter) {
            assert!(n < 2usize);
            let offs = 3usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x0f << offs)) | (((val.to_bits() as u32) & 0x0f) << offs);
        }
        #[doc = "Fault X+7 Lock"]
        #[must_use]
        #[inline(always)]
        pub const fn fltlck(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 7usize + ([0usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X+7 Lock"]
        #[inline(always)]
        pub const fn set_fltlck(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 7usize + ([0usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimFltinr5 {
        #[inline(always)]
        fn default() -> HrtimFltinr5 {
            HrtimFltinr5(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimFltinr5 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimFltinr5")
                .field("flte[0]", &self.flte(0usize))
                .field("flte[1]", &self.flte(1usize))
                .field("fltp[0]", &self.fltp(0usize))
                .field("fltp[1]", &self.fltp(1usize))
                .field("fltsrc[0]", &self.fltsrc(0usize))
                .field("fltsrc[1]", &self.fltsrc(1usize))
                .field("fltf[0]", &self.fltf(0usize))
                .field("fltf[1]", &self.fltf(1usize))
                .field("fltlck[0]", &self.fltlck(0usize))
                .field("fltlck[1]", &self.fltlck(1usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimFltinr5 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimFltinr5 {{ flte[0]: {=bool:?}, flte[1]: {=bool:?}, fltp[0]: {=bool:?}, fltp[1]: {=bool:?}, fltsrc[0]: {=bool:?}, fltsrc[1]: {=bool:?}, fltf[0]: {:?}, fltf[1]: {:?}, fltlck[0]: {=bool:?}, fltlck[1]: {=bool:?} }}",
                self.flte(0usize),
                self.flte(1usize),
                self.fltp(0usize),
                self.fltp(1usize),
                self.fltsrc(0usize),
                self.fltsrc(1usize),
                self.fltf(0usize),
                self.fltf(1usize),
                self.fltlck(0usize),
                self.fltlck(1usize)
            )
        }
    }
    #[doc = "High Resolution Timer: Interrupt Clear Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimIcr(pub u32);
    impl HrtimIcr {
        #[doc = "Fault X Interrupt Flag Clear (index 5..7 = faults 6..8)"]
        #[must_use]
        #[inline(always)]
        pub const fn flt(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + ([0usize, 1usize, 2usize, 3usize, 4usize, 6usize, 7usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X Interrupt Flag Clear (index 5..7 = faults 6..8)"]
        #[inline(always)]
        pub const fn set_flt(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + ([0usize, 1usize, 2usize, 3usize, 4usize, 6usize, 7usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "System Fault Interrupt Flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn sysflt(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "System Fault Interrupt Flag Clear"]
        #[inline(always)]
        pub const fn set_sysflt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "DLL Ready Interrupt Flag Clear (not available on STM32H7P)"]
        #[must_use]
        #[inline(always)]
        pub const fn dllrdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "DLL Ready Interrupt Flag Clear (not available on STM32H7P)"]
        #[inline(always)]
        pub const fn set_dllrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Burst Mode Period Interrupt Flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn bmper(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Burst Mode Period Interrupt Flag Clear"]
        #[inline(always)]
        pub const fn set_bmper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for HrtimIcr {
        #[inline(always)]
        fn default() -> HrtimIcr {
            HrtimIcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimIcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimIcr")
                .field("flt[0]", &self.flt(0usize))
                .field("flt[1]", &self.flt(1usize))
                .field("flt[2]", &self.flt(2usize))
                .field("flt[3]", &self.flt(3usize))
                .field("flt[4]", &self.flt(4usize))
                .field("flt[5]", &self.flt(5usize))
                .field("flt[6]", &self.flt(6usize))
                .field("flt[7]", &self.flt(7usize))
                .field("sysflt", &self.sysflt())
                .field("dllrdy", &self.dllrdy())
                .field("bmper", &self.bmper())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimIcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimIcr {{ flt[0]: {=bool:?}, flt[1]: {=bool:?}, flt[2]: {=bool:?}, flt[3]: {=bool:?}, flt[4]: {=bool:?}, flt[5]: {=bool:?}, flt[6]: {=bool:?}, flt[7]: {=bool:?}, sysflt: {=bool:?}, dllrdy: {=bool:?}, bmper: {=bool:?} }}",
                self.flt(0usize),
                self.flt(1usize),
                self.flt(2usize),
                self.flt(3usize),
                self.flt(4usize),
                self.flt(5usize),
                self.flt(6usize),
                self.flt(7usize),
                self.sysflt(),
                self.dllrdy(),
                self.bmper()
            )
        }
    }
    #[doc = "High Resolution Timer: Interrupt Enable Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimIer(pub u32);
    impl HrtimIer {
        #[doc = "Fault X Interrupt Flag Enable (index 5..7 = faults 6..8)"]
        #[must_use]
        #[inline(always)]
        pub const fn flt(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + ([0usize, 1usize, 2usize, 3usize, 4usize, 6usize, 7usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X Interrupt Flag Enable (index 5..7 = faults 6..8)"]
        #[inline(always)]
        pub const fn set_flt(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + ([0usize, 1usize, 2usize, 3usize, 4usize, 6usize, 7usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "System Fault Interrupt Flag Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn sysflt(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "System Fault Interrupt Flag Enable"]
        #[inline(always)]
        pub const fn set_sysflt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "DLL Ready Interrupt Flag Enable (not available on STM32H7P)"]
        #[must_use]
        #[inline(always)]
        pub const fn dllrdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "DLL Ready Interrupt Flag Enable (not available on STM32H7P)"]
        #[inline(always)]
        pub const fn set_dllrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Burst Mode Period Interrupt Flag Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn bmper(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Burst Mode Period Interrupt Flag Enable"]
        #[inline(always)]
        pub const fn set_bmper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for HrtimIer {
        #[inline(always)]
        fn default() -> HrtimIer {
            HrtimIer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimIer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimIer")
                .field("flt[0]", &self.flt(0usize))
                .field("flt[1]", &self.flt(1usize))
                .field("flt[2]", &self.flt(2usize))
                .field("flt[3]", &self.flt(3usize))
                .field("flt[4]", &self.flt(4usize))
                .field("flt[5]", &self.flt(5usize))
                .field("flt[6]", &self.flt(6usize))
                .field("flt[7]", &self.flt(7usize))
                .field("sysflt", &self.sysflt())
                .field("dllrdy", &self.dllrdy())
                .field("bmper", &self.bmper())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimIer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimIer {{ flt[0]: {=bool:?}, flt[1]: {=bool:?}, flt[2]: {=bool:?}, flt[3]: {=bool:?}, flt[4]: {=bool:?}, flt[5]: {=bool:?}, flt[6]: {=bool:?}, flt[7]: {=bool:?}, sysflt: {=bool:?}, dllrdy: {=bool:?}, bmper: {=bool:?} }}",
                self.flt(0usize),
                self.flt(1usize),
                self.flt(2usize),
                self.flt(3usize),
                self.flt(4usize),
                self.flt(5usize),
                self.flt(6usize),
                self.flt(7usize),
                self.sysflt(),
                self.dllrdy(),
                self.bmper()
            )
        }
    }
    #[doc = "High Resolution Timer: Interrupt Status Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimIsr(pub u32);
    impl HrtimIsr {
        #[doc = "Fault X Interrupt Flag (index 5..7 = faults 6..8)"]
        #[must_use]
        #[inline(always)]
        pub const fn flt(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + ([0usize, 1usize, 2usize, 3usize, 4usize, 6usize, 7usize, 8usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X Interrupt Flag (index 5..7 = faults 6..8)"]
        #[inline(always)]
        pub const fn set_flt(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + ([0usize, 1usize, 2usize, 3usize, 4usize, 6usize, 7usize, 8usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "System Fault Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn sysflt(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "System Fault Interrupt Flag"]
        #[inline(always)]
        pub const fn set_sysflt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "DLL Ready Interrupt Flag (not available on STM32H7P)"]
        #[must_use]
        #[inline(always)]
        pub const fn dllrdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "DLL Ready Interrupt Flag (not available on STM32H7P)"]
        #[inline(always)]
        pub const fn set_dllrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Burst Mode Period Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn bmper(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Burst Mode Period Interrupt Flag"]
        #[inline(always)]
        pub const fn set_bmper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for HrtimIsr {
        #[inline(always)]
        fn default() -> HrtimIsr {
            HrtimIsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimIsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimIsr")
                .field("flt[0]", &self.flt(0usize))
                .field("flt[1]", &self.flt(1usize))
                .field("flt[2]", &self.flt(2usize))
                .field("flt[3]", &self.flt(3usize))
                .field("flt[4]", &self.flt(4usize))
                .field("flt[5]", &self.flt(5usize))
                .field("flt[6]", &self.flt(6usize))
                .field("flt[7]", &self.flt(7usize))
                .field("sysflt", &self.sysflt())
                .field("dllrdy", &self.dllrdy())
                .field("bmper", &self.bmper())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimIsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimIsr {{ flt[0]: {=bool:?}, flt[1]: {=bool:?}, flt[2]: {=bool:?}, flt[3]: {=bool:?}, flt[4]: {=bool:?}, flt[5]: {=bool:?}, flt[6]: {=bool:?}, flt[7]: {=bool:?}, sysflt: {=bool:?}, dllrdy: {=bool:?}, bmper: {=bool:?} }}",
                self.flt(0usize),
                self.flt(1usize),
                self.flt(2usize),
                self.flt(3usize),
                self.flt(4usize),
                self.flt(5usize),
                self.flt(6usize),
                self.flt(7usize),
                self.sysflt(),
                self.dllrdy(),
                self.bmper()
            )
        }
    }
    #[doc = "High Resolution Timer: Output Disable Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimOdisr(pub u32);
    impl HrtimOdisr {
        #[doc = "Timer X output 1 disable."]
        #[must_use]
        #[inline(always)]
        pub const fn t1odis(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X output 1 disable."]
        #[inline(always)]
        pub const fn set_t1odis(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer X output 2 disable."]
        #[must_use]
        #[inline(always)]
        pub const fn t2odis(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 1usize + n * 2usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X output 2 disable."]
        #[inline(always)]
        pub const fn set_t2odis(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 1usize + n * 2usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimOdisr {
        #[inline(always)]
        fn default() -> HrtimOdisr {
            HrtimOdisr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimOdisr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimOdisr")
                .field("t1odis[0]", &self.t1odis(0usize))
                .field("t1odis[1]", &self.t1odis(1usize))
                .field("t1odis[2]", &self.t1odis(2usize))
                .field("t1odis[3]", &self.t1odis(3usize))
                .field("t1odis[4]", &self.t1odis(4usize))
                .field("t1odis[5]", &self.t1odis(5usize))
                .field("t2odis[0]", &self.t2odis(0usize))
                .field("t2odis[1]", &self.t2odis(1usize))
                .field("t2odis[2]", &self.t2odis(2usize))
                .field("t2odis[3]", &self.t2odis(3usize))
                .field("t2odis[4]", &self.t2odis(4usize))
                .field("t2odis[5]", &self.t2odis(5usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimOdisr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimOdisr {{ t1odis[0]: {=bool:?}, t1odis[1]: {=bool:?}, t1odis[2]: {=bool:?}, t1odis[3]: {=bool:?}, t1odis[4]: {=bool:?}, t1odis[5]: {=bool:?}, t2odis[0]: {=bool:?}, t2odis[1]: {=bool:?}, t2odis[2]: {=bool:?}, t2odis[3]: {=bool:?}, t2odis[4]: {=bool:?}, t2odis[5]: {=bool:?} }}",
                self.t1odis(0usize),
                self.t1odis(1usize),
                self.t1odis(2usize),
                self.t1odis(3usize),
                self.t1odis(4usize),
                self.t1odis(5usize),
                self.t2odis(0usize),
                self.t2odis(1usize),
                self.t2odis(2usize),
                self.t2odis(3usize),
                self.t2odis(4usize),
                self.t2odis(5usize)
            )
        }
    }
    #[doc = "High Resolution Timer: Output Disable Status Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimOdsr(pub u32);
    impl HrtimOdsr {
        #[doc = "Timer X output 1 disable status."]
        #[must_use]
        #[inline(always)]
        pub const fn t1odis(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X output 1 disable status."]
        #[inline(always)]
        pub const fn set_t1odis(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer X output 2 disable status."]
        #[must_use]
        #[inline(always)]
        pub const fn t2odis(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 1usize + n * 2usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X output 2 disable status."]
        #[inline(always)]
        pub const fn set_t2odis(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 1usize + n * 2usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimOdsr {
        #[inline(always)]
        fn default() -> HrtimOdsr {
            HrtimOdsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimOdsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimOdsr")
                .field("t1odis[0]", &self.t1odis(0usize))
                .field("t1odis[1]", &self.t1odis(1usize))
                .field("t1odis[2]", &self.t1odis(2usize))
                .field("t1odis[3]", &self.t1odis(3usize))
                .field("t1odis[4]", &self.t1odis(4usize))
                .field("t1odis[5]", &self.t1odis(5usize))
                .field("t2odis[0]", &self.t2odis(0usize))
                .field("t2odis[1]", &self.t2odis(1usize))
                .field("t2odis[2]", &self.t2odis(2usize))
                .field("t2odis[3]", &self.t2odis(3usize))
                .field("t2odis[4]", &self.t2odis(4usize))
                .field("t2odis[5]", &self.t2odis(5usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimOdsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimOdsr {{ t1odis[0]: {=bool:?}, t1odis[1]: {=bool:?}, t1odis[2]: {=bool:?}, t1odis[3]: {=bool:?}, t1odis[4]: {=bool:?}, t1odis[5]: {=bool:?}, t2odis[0]: {=bool:?}, t2odis[1]: {=bool:?}, t2odis[2]: {=bool:?}, t2odis[3]: {=bool:?}, t2odis[4]: {=bool:?}, t2odis[5]: {=bool:?} }}",
                self.t1odis(0usize),
                self.t1odis(1usize),
                self.t1odis(2usize),
                self.t1odis(3usize),
                self.t1odis(4usize),
                self.t1odis(5usize),
                self.t2odis(0usize),
                self.t2odis(1usize),
                self.t2odis(2usize),
                self.t2odis(3usize),
                self.t2odis(4usize),
                self.t2odis(5usize)
            )
        }
    }
    #[doc = "High Resolution Timer: Output Enable Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimOenr(pub u32);
    impl HrtimOenr {
        #[doc = "Timer X output 1 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn t1oen(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X output 1 enable."]
        #[inline(always)]
        pub const fn set_t1oen(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer X output 2 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn t2oen(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 1usize + n * 2usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X output 2 enable."]
        #[inline(always)]
        pub const fn set_t2oen(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 1usize + n * 2usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HrtimOenr {
        #[inline(always)]
        fn default() -> HrtimOenr {
            HrtimOenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimOenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimOenr")
                .field("t1oen[0]", &self.t1oen(0usize))
                .field("t1oen[1]", &self.t1oen(1usize))
                .field("t1oen[2]", &self.t1oen(2usize))
                .field("t1oen[3]", &self.t1oen(3usize))
                .field("t1oen[4]", &self.t1oen(4usize))
                .field("t1oen[5]", &self.t1oen(5usize))
                .field("t2oen[0]", &self.t2oen(0usize))
                .field("t2oen[1]", &self.t2oen(1usize))
                .field("t2oen[2]", &self.t2oen(2usize))
                .field("t2oen[3]", &self.t2oen(3usize))
                .field("t2oen[4]", &self.t2oen(4usize))
                .field("t2oen[5]", &self.t2oen(5usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimOenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimOenr {{ t1oen[0]: {=bool:?}, t1oen[1]: {=bool:?}, t1oen[2]: {=bool:?}, t1oen[3]: {=bool:?}, t1oen[4]: {=bool:?}, t1oen[5]: {=bool:?}, t2oen[0]: {=bool:?}, t2oen[1]: {=bool:?}, t2oen[2]: {=bool:?}, t2oen[3]: {=bool:?}, t2oen[4]: {=bool:?}, t2oen[5]: {=bool:?} }}",
                self.t1oen(0usize),
                self.t1oen(1usize),
                self.t1oen(2usize),
                self.t1oen(3usize),
                self.t1oen(4usize),
                self.t1oen(5usize),
                self.t2oen(0usize),
                self.t2oen(1usize),
                self.t2oen(2usize),
                self.t2oen(3usize),
                self.t2oen(4usize),
                self.t2oen(5usize)
            )
        }
    }
    #[doc = "HRTIM option register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HrtimOr(pub u32);
    impl HrtimOr {
        #[doc = "Burst mode trigger selection (STM32G5). On STM32H7P this bit is HSPBKSEL (HSP break selection)"]
        #[must_use]
        #[inline(always)]
        pub const fn bmtrgsel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Burst mode trigger selection (STM32G5). On STM32H7P this bit is HSPBKSEL (HSP break selection)"]
        #[inline(always)]
        pub const fn set_bmtrgsel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Update enable selection (STM32G5 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn updensel(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Update enable selection (STM32G5 only)"]
        #[inline(always)]
        pub const fn set_updensel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Synchronization input selection (STM32G5 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn insyncsel(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization input selection (STM32G5 only)"]
        #[inline(always)]
        pub const fn set_insyncsel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for HrtimOr {
        #[inline(always)]
        fn default() -> HrtimOr {
            HrtimOr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HrtimOr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HrtimOr")
                .field("bmtrgsel", &self.bmtrgsel())
                .field("updensel", &self.updensel())
                .field("insyncsel", &self.insyncsel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HrtimOr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HrtimOr {{ bmtrgsel: {=bool:?}, updensel: {=bool:?}, insyncsel: {=bool:?} }}",
                self.bmtrgsel(),
                self.updensel(),
                self.insyncsel()
            )
        }
    }
    #[doc = "Master Timer Compare X Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mcmp(pub u32);
    impl Mcmp {
        #[doc = "Master timer compare X value."]
        #[must_use]
        #[inline(always)]
        pub const fn mcmp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Master timer compare X value."]
        #[inline(always)]
        pub const fn set_mcmp(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Mcmp {
        #[inline(always)]
        fn default() -> Mcmp {
            Mcmp(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mcmp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mcmp").field("mcmp", &self.mcmp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mcmp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Mcmp {{ mcmp: {=u16:?} }}", self.mcmp())
        }
    }
    #[doc = "Master Timer Counter Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mcntr(pub u32);
    impl Mcntr {
        #[doc = "Counter value."]
        #[must_use]
        #[inline(always)]
        pub const fn mcnt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Counter value."]
        #[inline(always)]
        pub const fn set_mcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Mcntr {
        #[inline(always)]
        fn default() -> Mcntr {
            Mcntr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mcntr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mcntr").field("mcnt", &self.mcnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mcntr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Mcntr {{ mcnt: {=u16:?} }}", self.mcnt())
        }
    }
    #[doc = "Master Timer Control Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mcr(pub u32);
    impl Mcr {
        #[doc = "Master Clock prescaler"]
        #[must_use]
        #[inline(always)]
        pub const fn ckpsc(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Master Clock prescaler"]
        #[inline(always)]
        pub const fn set_ckpsc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[doc = "Master Continuous mode"]
        #[must_use]
        #[inline(always)]
        pub const fn cont(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Master Continuous mode"]
        #[inline(always)]
        pub const fn set_cont(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Master Re-triggerable mode"]
        #[must_use]
        #[inline(always)]
        pub const fn retrig(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Master Re-triggerable mode"]
        #[inline(always)]
        pub const fn set_retrig(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Half mode."]
        #[must_use]
        #[inline(always)]
        pub const fn half(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Half mode."]
        #[inline(always)]
        pub const fn set_half(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Interleaved mode."]
        #[must_use]
        #[inline(always)]
        pub const fn intlvd(&self) -> super::vals::Intlvd {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Intlvd::from_bits(val as u8)
        }
        #[doc = "Interleaved mode."]
        #[inline(always)]
        pub const fn set_intlvd(&mut self, val: super::vals::Intlvd) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "Synchronization input"]
        #[must_use]
        #[inline(always)]
        pub const fn syncin(&self) -> super::vals::Syncin {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Syncin::from_bits(val as u8)
        }
        #[doc = "Synchronization input"]
        #[inline(always)]
        pub const fn set_syncin(&mut self, val: super::vals::Syncin) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Synchronization Resets Master"]
        #[must_use]
        #[inline(always)]
        pub const fn syncrstm(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization Resets Master"]
        #[inline(always)]
        pub const fn set_syncrstm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Synchronization Starts Master"]
        #[must_use]
        #[inline(always)]
        pub const fn syncstrtm(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization Starts Master"]
        #[inline(always)]
        pub const fn set_syncstrtm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Synchronization output"]
        #[must_use]
        #[inline(always)]
        pub const fn syncout(&self) -> super::vals::Syncout {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Syncout::from_bits(val as u8)
        }
        #[doc = "Synchronization output"]
        #[inline(always)]
        pub const fn set_syncout(&mut self, val: super::vals::Syncout) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Synchronization source"]
        #[must_use]
        #[inline(always)]
        pub const fn syncsrc(&self) -> super::vals::Syncsrc {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Syncsrc::from_bits(val as u8)
        }
        #[doc = "Synchronization source"]
        #[inline(always)]
        pub const fn set_syncsrc(&mut self, val: super::vals::Syncsrc) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "Master Timer Counter enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mcen(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Master Timer Counter enable"]
        #[inline(always)]
        pub const fn set_mcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Timer X counter enable"]
        #[must_use]
        #[inline(always)]
        pub const fn tcen(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 17usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X counter enable"]
        #[inline(always)]
        pub const fn set_tcen(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 17usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "DAC Synchronization"]
        #[must_use]
        #[inline(always)]
        pub const fn dacsync(&self) -> super::vals::Dacsync {
            let val = (self.0 >> 25usize) & 0x03;
            super::vals::Dacsync::from_bits(val as u8)
        }
        #[doc = "DAC Synchronization"]
        #[inline(always)]
        pub const fn set_dacsync(&mut self, val: super::vals::Dacsync) {
            self.0 = (self.0 & !(0x03 << 25usize)) | (((val.to_bits() as u32) & 0x03) << 25usize);
        }
        #[doc = "Preload enable"]
        #[must_use]
        #[inline(always)]
        pub const fn preen(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Preload enable"]
        #[inline(always)]
        pub const fn set_preen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Master Timer Repetition update"]
        #[must_use]
        #[inline(always)]
        pub const fn mrepu(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Master Timer Repetition update"]
        #[inline(always)]
        pub const fn set_mrepu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Burst DMA Update"]
        #[must_use]
        #[inline(always)]
        pub const fn brstdma(&self) -> super::vals::Brstdma {
            let val = (self.0 >> 30usize) & 0x03;
            super::vals::Brstdma::from_bits(val as u8)
        }
        #[doc = "Burst DMA Update"]
        #[inline(always)]
        pub const fn set_brstdma(&mut self, val: super::vals::Brstdma) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val.to_bits() as u32) & 0x03) << 30usize);
        }
    }
    impl Default for Mcr {
        #[inline(always)]
        fn default() -> Mcr {
            Mcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mcr")
                .field("ckpsc", &self.ckpsc())
                .field("cont", &self.cont())
                .field("retrig", &self.retrig())
                .field("half", &self.half())
                .field("intlvd", &self.intlvd())
                .field("syncin", &self.syncin())
                .field("syncrstm", &self.syncrstm())
                .field("syncstrtm", &self.syncstrtm())
                .field("syncout", &self.syncout())
                .field("syncsrc", &self.syncsrc())
                .field("mcen", &self.mcen())
                .field("tcen[0]", &self.tcen(0usize))
                .field("tcen[1]", &self.tcen(1usize))
                .field("tcen[2]", &self.tcen(2usize))
                .field("tcen[3]", &self.tcen(3usize))
                .field("tcen[4]", &self.tcen(4usize))
                .field("tcen[5]", &self.tcen(5usize))
                .field("dacsync", &self.dacsync())
                .field("preen", &self.preen())
                .field("mrepu", &self.mrepu())
                .field("brstdma", &self.brstdma())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mcr {{ ckpsc: {=u8:?}, cont: {=bool:?}, retrig: {=bool:?}, half: {=bool:?}, intlvd: {:?}, syncin: {:?}, syncrstm: {=bool:?}, syncstrtm: {=bool:?}, syncout: {:?}, syncsrc: {:?}, mcen: {=bool:?}, tcen[0]: {=bool:?}, tcen[1]: {=bool:?}, tcen[2]: {=bool:?}, tcen[3]: {=bool:?}, tcen[4]: {=bool:?}, tcen[5]: {=bool:?}, dacsync: {:?}, preen: {=bool:?}, mrepu: {=bool:?}, brstdma: {:?} }}",
                self.ckpsc(),
                self.cont(),
                self.retrig(),
                self.half(),
                self.intlvd(),
                self.syncin(),
                self.syncrstm(),
                self.syncstrtm(),
                self.syncout(),
                self.syncsrc(),
                self.mcen(),
                self.tcen(0usize),
                self.tcen(1usize),
                self.tcen(2usize),
                self.tcen(3usize),
                self.tcen(4usize),
                self.tcen(5usize),
                self.dacsync(),
                self.preen(),
                self.mrepu(),
                self.brstdma()
            )
        }
    }
    #[doc = "Master Timer DMA / Interrupt Enable Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mdier(pub u32);
    impl Mdier {
        #[doc = "Master Compare X Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mcmpie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Master Compare X Interrupt Enable"]
        #[inline(always)]
        pub const fn set_mcmpie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Master repetition interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mrepie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Master repetition interrupt enable."]
        #[inline(always)]
        pub const fn set_mrepie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Sync input interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn syncie(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Sync input interrupt enable."]
        #[inline(always)]
        pub const fn set_syncie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Master update interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mupdie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Master update interrupt enable."]
        #[inline(always)]
        pub const fn set_mupdie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Master Compare X DMA request Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mcmpde(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Master Compare X DMA request Enable"]
        #[inline(always)]
        pub const fn set_mcmpde(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Master repetition DMA request enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mrepde(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Master repetition DMA request enable."]
        #[inline(always)]
        pub const fn set_mrepde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Sync input DMA request enable."]
        #[must_use]
        #[inline(always)]
        pub const fn syncde(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Sync input DMA request enable."]
        #[inline(always)]
        pub const fn set_syncde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Master update DMA request enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mupdde(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Master update DMA request enable."]
        #[inline(always)]
        pub const fn set_mupdde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Mdier {
        #[inline(always)]
        fn default() -> Mdier {
            Mdier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mdier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mdier")
                .field("mcmpie[0]", &self.mcmpie(0usize))
                .field("mcmpie[1]", &self.mcmpie(1usize))
                .field("mcmpie[2]", &self.mcmpie(2usize))
                .field("mcmpie[3]", &self.mcmpie(3usize))
                .field("mrepie", &self.mrepie())
                .field("syncie", &self.syncie())
                .field("mupdie", &self.mupdie())
                .field("mcmpde[0]", &self.mcmpde(0usize))
                .field("mcmpde[1]", &self.mcmpde(1usize))
                .field("mcmpde[2]", &self.mcmpde(2usize))
                .field("mcmpde[3]", &self.mcmpde(3usize))
                .field("mrepde", &self.mrepde())
                .field("syncde", &self.syncde())
                .field("mupdde", &self.mupdde())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mdier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mdier {{ mcmpie[0]: {=bool:?}, mcmpie[1]: {=bool:?}, mcmpie[2]: {=bool:?}, mcmpie[3]: {=bool:?}, mrepie: {=bool:?}, syncie: {=bool:?}, mupdie: {=bool:?}, mcmpde[0]: {=bool:?}, mcmpde[1]: {=bool:?}, mcmpde[2]: {=bool:?}, mcmpde[3]: {=bool:?}, mrepde: {=bool:?}, syncde: {=bool:?}, mupdde: {=bool:?} }}",
                self.mcmpie(0usize),
                self.mcmpie(1usize),
                self.mcmpie(2usize),
                self.mcmpie(3usize),
                self.mrepie(),
                self.syncie(),
                self.mupdie(),
                self.mcmpde(0usize),
                self.mcmpde(1usize),
                self.mcmpde(2usize),
                self.mcmpde(3usize),
                self.mrepde(),
                self.syncde(),
                self.mupdde()
            )
        }
    }
    #[doc = "Master Timer Interrupt Clear Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Micr(pub u32);
    impl Micr {
        #[doc = "Master Compare X Interrupt flag clear"]
        #[must_use]
        #[inline(always)]
        pub const fn mcmpc(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Master Compare X Interrupt flag clear"]
        #[inline(always)]
        pub const fn set_mcmpc(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Repetition interrupt flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn mrepc(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Repetition interrupt flag clear."]
        #[inline(always)]
        pub const fn set_mrepc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Sync input interrupt flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn syncc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Sync input interrupt flag clear."]
        #[inline(always)]
        pub const fn set_syncc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Master update interrupt flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn mupdc(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Master update interrupt flag clear."]
        #[inline(always)]
        pub const fn set_mupdc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for Micr {
        #[inline(always)]
        fn default() -> Micr {
            Micr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Micr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Micr")
                .field("mcmpc[0]", &self.mcmpc(0usize))
                .field("mcmpc[1]", &self.mcmpc(1usize))
                .field("mcmpc[2]", &self.mcmpc(2usize))
                .field("mcmpc[3]", &self.mcmpc(3usize))
                .field("mrepc", &self.mrepc())
                .field("syncc", &self.syncc())
                .field("mupdc", &self.mupdc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Micr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Micr {{ mcmpc[0]: {=bool:?}, mcmpc[1]: {=bool:?}, mcmpc[2]: {=bool:?}, mcmpc[3]: {=bool:?}, mrepc: {=bool:?}, syncc: {=bool:?}, mupdc: {=bool:?} }}",
                self.mcmpc(0usize),
                self.mcmpc(1usize),
                self.mcmpc(2usize),
                self.mcmpc(3usize),
                self.mrepc(),
                self.syncc(),
                self.mupdc()
            )
        }
    }
    #[doc = "Master Timer Interrupt Status Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Misr(pub u32);
    impl Misr {
        #[doc = "Master Compare X Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn mcmp(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Master Compare X Interrupt Flag"]
        #[inline(always)]
        pub const fn set_mcmp(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Master repetition interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn mrep(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Master repetition interrupt flag."]
        #[inline(always)]
        pub const fn set_mrep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Sync input interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn sync(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Sync input interrupt flag."]
        #[inline(always)]
        pub const fn set_sync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Master update interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn mupd(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Master update interrupt flag."]
        #[inline(always)]
        pub const fn set_mupd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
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
                .field("mcmp[0]", &self.mcmp(0usize))
                .field("mcmp[1]", &self.mcmp(1usize))
                .field("mcmp[2]", &self.mcmp(2usize))
                .field("mcmp[3]", &self.mcmp(3usize))
                .field("mrep", &self.mrep())
                .field("sync", &self.sync())
                .field("mupd", &self.mupd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Misr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Misr {{ mcmp[0]: {=bool:?}, mcmp[1]: {=bool:?}, mcmp[2]: {=bool:?}, mcmp[3]: {=bool:?}, mrep: {=bool:?}, sync: {=bool:?}, mupd: {=bool:?} }}",
                self.mcmp(0usize),
                self.mcmp(1usize),
                self.mcmp(2usize),
                self.mcmp(3usize),
                self.mrep(),
                self.sync(),
                self.mupd()
            )
        }
    }
    #[doc = "Master Timer Period Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mper(pub u32);
    impl Mper {
        #[doc = "Master timer period value."]
        #[must_use]
        #[inline(always)]
        pub const fn mper(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Master timer period value."]
        #[inline(always)]
        pub const fn set_mper(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Mper {
        #[inline(always)]
        fn default() -> Mper {
            Mper(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mper {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mper").field("mper", &self.mper()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mper {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Mper {{ mper: {=u16:?} }}", self.mper())
        }
    }
    #[doc = "Master Timer Repetition Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mrep(pub u32);
    impl Mrep {
        #[doc = "Master timer repetition period value."]
        #[must_use]
        #[inline(always)]
        pub const fn mrep(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Master timer repetition period value."]
        #[inline(always)]
        pub const fn set_mrep(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Mrep {
        #[inline(always)]
        fn default() -> Mrep {
            Mrep(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mrep {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mrep").field("mrep", &self.mrep()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mrep {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Mrep {{ mrep: {=u8:?} }}", self.mrep())
        }
    }
    #[doc = "Timerx Capture X Control Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxccr(pub u32);
    impl Timxccr {
        #[doc = "Software Capture"]
        #[must_use]
        #[inline(always)]
        pub const fn swcpt(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Software Capture"]
        #[inline(always)]
        pub const fn set_swcpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Update Capture"]
        #[must_use]
        #[inline(always)]
        pub const fn updcpt(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Update Capture"]
        #[inline(always)]
        pub const fn set_updcpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "External Event X Capture"]
        #[must_use]
        #[inline(always)]
        pub const fn exevcpt(&self, n: usize) -> bool {
            assert!(n < 10usize);
            let offs = 2usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X Capture"]
        #[inline(always)]
        pub const fn set_exevcpt(&mut self, n: usize, val: bool) {
            assert!(n < 10usize);
            let offs = 2usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer A output 1 set (timer F in timer A)"]
        #[must_use]
        #[inline(always)]
        pub const fn twset(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Timer A output 1 set (timer F in timer A)"]
        #[inline(always)]
        pub const fn set_twset(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Timer A output 1 reset (timer F in timer A)"]
        #[must_use]
        #[inline(always)]
        pub const fn twrst(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Timer A output 1 reset (timer F in timer A)"]
        #[inline(always)]
        pub const fn set_twrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Timer A compare X (timer F in timer A)"]
        #[must_use]
        #[inline(always)]
        pub const fn twcmp(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 14usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer A compare X (timer F in timer A)"]
        #[inline(always)]
        pub const fn set_twcmp(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 14usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer B output 1 set (timer F in timer B)"]
        #[must_use]
        #[inline(always)]
        pub const fn txset(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Timer B output 1 set (timer F in timer B)"]
        #[inline(always)]
        pub const fn set_txset(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Timer B output 1 reset (timer F in timer B)"]
        #[must_use]
        #[inline(always)]
        pub const fn txrst(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Timer B output 1 reset (timer F in timer B)"]
        #[inline(always)]
        pub const fn set_txrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Timer B compare X (timer F in timer B)"]
        #[must_use]
        #[inline(always)]
        pub const fn txcmp(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 18usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer B compare X (timer F in timer B)"]
        #[inline(always)]
        pub const fn set_txcmp(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 18usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer C output 1 set (timer F in timer C)"]
        #[must_use]
        #[inline(always)]
        pub const fn tyset(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Timer C output 1 set (timer F in timer C)"]
        #[inline(always)]
        pub const fn set_tyset(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Timer C output 1 reset (timer F in timer C)"]
        #[must_use]
        #[inline(always)]
        pub const fn tyrst(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Timer C output 1 reset (timer F in timer C)"]
        #[inline(always)]
        pub const fn set_tyrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Timer C compare X (timer F in timer C)"]
        #[must_use]
        #[inline(always)]
        pub const fn tycmp(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 22usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer C compare X (timer F in timer C)"]
        #[inline(always)]
        pub const fn set_tycmp(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 22usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer D output 1 set (timer F in timer D)"]
        #[must_use]
        #[inline(always)]
        pub const fn tzset(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Timer D output 1 set (timer F in timer D)"]
        #[inline(always)]
        pub const fn set_tzset(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Timer D output 1 reset (timer F in timer D)"]
        #[must_use]
        #[inline(always)]
        pub const fn tzrst(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Timer D output 1 reset (timer F in timer D)"]
        #[inline(always)]
        pub const fn set_tzrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Timer D compare X (timer F in timer D)"]
        #[must_use]
        #[inline(always)]
        pub const fn tzcmp(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 26usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer D compare X (timer F in timer D)"]
        #[inline(always)]
        pub const fn set_tzcmp(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 26usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer E output 1 set (timer F in timer E)"]
        #[must_use]
        #[inline(always)]
        pub const fn ttset(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Timer E output 1 set (timer F in timer E)"]
        #[inline(always)]
        pub const fn set_ttset(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Timer E output 1 reset (timer F in timer E)"]
        #[must_use]
        #[inline(always)]
        pub const fn ttrst(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Timer E output 1 reset (timer F in timer E)"]
        #[inline(always)]
        pub const fn set_ttrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Timer E compare X (timer F in timer E)"]
        #[must_use]
        #[inline(always)]
        pub const fn ttcmp(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 30usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer E compare X (timer F in timer E)"]
        #[inline(always)]
        pub const fn set_ttcmp(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 30usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Timxccr {
        #[inline(always)]
        fn default() -> Timxccr {
            Timxccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxccr")
                .field("swcpt", &self.swcpt())
                .field("updcpt", &self.updcpt())
                .field("exevcpt[0]", &self.exevcpt(0usize))
                .field("exevcpt[1]", &self.exevcpt(1usize))
                .field("exevcpt[2]", &self.exevcpt(2usize))
                .field("exevcpt[3]", &self.exevcpt(3usize))
                .field("exevcpt[4]", &self.exevcpt(4usize))
                .field("exevcpt[5]", &self.exevcpt(5usize))
                .field("exevcpt[6]", &self.exevcpt(6usize))
                .field("exevcpt[7]", &self.exevcpt(7usize))
                .field("exevcpt[8]", &self.exevcpt(8usize))
                .field("exevcpt[9]", &self.exevcpt(9usize))
                .field("twset", &self.twset())
                .field("twrst", &self.twrst())
                .field("twcmp[0]", &self.twcmp(0usize))
                .field("twcmp[1]", &self.twcmp(1usize))
                .field("txset", &self.txset())
                .field("txrst", &self.txrst())
                .field("txcmp[0]", &self.txcmp(0usize))
                .field("txcmp[1]", &self.txcmp(1usize))
                .field("tyset", &self.tyset())
                .field("tyrst", &self.tyrst())
                .field("tycmp[0]", &self.tycmp(0usize))
                .field("tycmp[1]", &self.tycmp(1usize))
                .field("tzset", &self.tzset())
                .field("tzrst", &self.tzrst())
                .field("tzcmp[0]", &self.tzcmp(0usize))
                .field("tzcmp[1]", &self.tzcmp(1usize))
                .field("ttset", &self.ttset())
                .field("ttrst", &self.ttrst())
                .field("ttcmp[0]", &self.ttcmp(0usize))
                .field("ttcmp[1]", &self.ttcmp(1usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxccr {{ swcpt: {=bool:?}, updcpt: {=bool:?}, exevcpt[0]: {=bool:?}, exevcpt[1]: {=bool:?}, exevcpt[2]: {=bool:?}, exevcpt[3]: {=bool:?}, exevcpt[4]: {=bool:?}, exevcpt[5]: {=bool:?}, exevcpt[6]: {=bool:?}, exevcpt[7]: {=bool:?}, exevcpt[8]: {=bool:?}, exevcpt[9]: {=bool:?}, twset: {=bool:?}, twrst: {=bool:?}, twcmp[0]: {=bool:?}, twcmp[1]: {=bool:?}, txset: {=bool:?}, txrst: {=bool:?}, txcmp[0]: {=bool:?}, txcmp[1]: {=bool:?}, tyset: {=bool:?}, tyrst: {=bool:?}, tycmp[0]: {=bool:?}, tycmp[1]: {=bool:?}, tzset: {=bool:?}, tzrst: {=bool:?}, tzcmp[0]: {=bool:?}, tzcmp[1]: {=bool:?}, ttset: {=bool:?}, ttrst: {=bool:?}, ttcmp[0]: {=bool:?}, ttcmp[1]: {=bool:?} }}",
                self.swcpt(),
                self.updcpt(),
                self.exevcpt(0usize),
                self.exevcpt(1usize),
                self.exevcpt(2usize),
                self.exevcpt(3usize),
                self.exevcpt(4usize),
                self.exevcpt(5usize),
                self.exevcpt(6usize),
                self.exevcpt(7usize),
                self.exevcpt(8usize),
                self.exevcpt(9usize),
                self.twset(),
                self.twrst(),
                self.twcmp(0usize),
                self.twcmp(1usize),
                self.txset(),
                self.txrst(),
                self.txcmp(0usize),
                self.txcmp(1usize),
                self.tyset(),
                self.tyrst(),
                self.tycmp(0usize),
                self.tycmp(1usize),
                self.tzset(),
                self.tzrst(),
                self.tzcmp(0usize),
                self.tzcmp(1usize),
                self.ttset(),
                self.ttrst(),
                self.ttcmp(0usize),
                self.ttcmp(1usize)
            )
        }
    }
    #[doc = "Timerx Chopper Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxchp(pub u32);
    impl Timxchp {
        #[doc = "Timer x carrier frequency value."]
        #[must_use]
        #[inline(always)]
        pub const fn carfrq(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Timer x carrier frequency value."]
        #[inline(always)]
        pub const fn set_carfrq(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Timer x chopper duty cycle value."]
        #[must_use]
        #[inline(always)]
        pub const fn cardty(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x07;
            val as u8
        }
        #[doc = "Timer x chopper duty cycle value."]
        #[inline(always)]
        pub const fn set_cardty(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
        }
        #[doc = "Timer x start pulsewidth."]
        #[must_use]
        #[inline(always)]
        pub const fn strtpw(&self) -> u8 {
            let val = (self.0 >> 7usize) & 0x0f;
            val as u8
        }
        #[doc = "Timer x start pulsewidth."]
        #[inline(always)]
        pub const fn set_strtpw(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 7usize)) | (((val as u32) & 0x0f) << 7usize);
        }
    }
    impl Default for Timxchp {
        #[inline(always)]
        fn default() -> Timxchp {
            Timxchp(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxchp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxchp")
                .field("carfrq", &self.carfrq())
                .field("cardty", &self.cardty())
                .field("strtpw", &self.strtpw())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxchp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxchp {{ carfrq: {=u8:?}, cardty: {=u8:?}, strtpw: {=u8:?} }}",
                self.carfrq(),
                self.cardty(),
                self.strtpw()
            )
        }
    }
    #[doc = "Timerx Compare X Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxcmp(pub u32);
    impl Timxcmp {
        #[doc = "Timer x compare X value."]
        #[must_use]
        #[inline(always)]
        pub const fn cmp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Timer x compare X value."]
        #[inline(always)]
        pub const fn set_cmp(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Timxcmp {
        #[inline(always)]
        fn default() -> Timxcmp {
            Timxcmp(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxcmp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxcmp").field("cmp", &self.cmp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxcmp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Timxcmp {{ cmp: {=u16:?} }}", self.cmp())
        }
    }
    #[doc = "Timerx Compare X Compound Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxcmpc(pub u32);
    impl Timxcmpc {
        #[doc = "Timer x compare 1 value"]
        #[must_use]
        #[inline(always)]
        pub const fn cmp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Timer x compare 1 value"]
        #[inline(always)]
        pub const fn set_cmp(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Timer x repetition value aliased from HRTIM_REPx register."]
        #[must_use]
        #[inline(always)]
        pub const fn rep(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Timer x repetition value aliased from HRTIM_REPx register."]
        #[inline(always)]
        pub const fn set_rep(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
    }
    impl Default for Timxcmpc {
        #[inline(always)]
        fn default() -> Timxcmpc {
            Timxcmpc(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxcmpc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxcmpc")
                .field("cmp", &self.cmp())
                .field("rep", &self.rep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxcmpc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Timxcmpc {{ cmp: {=u16:?}, rep: {=u8:?} }}", self.cmp(), self.rep())
        }
    }
    #[doc = "Timerx Counter Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxcnt(pub u32);
    impl Timxcnt {
        #[doc = "Timer x counter value."]
        #[must_use]
        #[inline(always)]
        pub const fn cnt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Timer x counter value."]
        #[inline(always)]
        pub const fn set_cnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Timxcnt {
        #[inline(always)]
        fn default() -> Timxcnt {
            Timxcnt(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxcnt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxcnt").field("cnt", &self.cnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxcnt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Timxcnt {{ cnt: {=u16:?} }}", self.cnt())
        }
    }
    #[doc = "HRTIM timer x crossbar override delayed fault event register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxcode(pub u32);
    impl Timxcode {
        #[doc = "Delayed 1 Fault duration."]
        #[must_use]
        #[inline(always)]
        pub const fn dly1fltd(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "Delayed 1 Fault duration."]
        #[inline(always)]
        pub const fn set_dly1fltd(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Delayed 2 Fault duration."]
        #[must_use]
        #[inline(always)]
        pub const fn dly2fltd(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x01ff;
            val as u16
        }
        #[doc = "Delayed 2 Fault duration."]
        #[inline(always)]
        pub const fn set_dly2fltd(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 16usize)) | (((val as u32) & 0x01ff) << 16usize);
        }
    }
    impl Default for Timxcode {
        #[inline(always)]
        fn default() -> Timxcode {
            Timxcode(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxcode {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxcode")
                .field("dly1fltd", &self.dly1fltd())
                .field("dly2fltd", &self.dly2fltd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxcode {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxcode {{ dly1fltd: {=u16:?}, dly2fltd: {=u16:?} }}",
                self.dly1fltd(),
                self.dly2fltd()
            )
        }
    }
    #[doc = "HRTIM timer x crossbar override forcing event register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxcofe(pub u32);
    impl Timxcofe {
        #[doc = "Crossbar override force mode output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn cofma(&self) -> super::vals::Cofm {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Cofm::from_bits(val as u8)
        }
        #[doc = "Crossbar override force mode output 1."]
        #[inline(always)]
        pub const fn set_cofma(&mut self, val: super::vals::Cofm) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "External event A forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevafrca(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "External event A forces output 1."]
        #[inline(always)]
        pub const fn set_eevafrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "External event B forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevbfrca(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "External event B forces output 1."]
        #[inline(always)]
        pub const fn set_eevbfrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "External event C forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevcfrca(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "External event C forces output 1."]
        #[inline(always)]
        pub const fn set_eevcfrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "External event D forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevdfrca(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "External event D forces output 1."]
        #[inline(always)]
        pub const fn set_eevdfrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "External event E forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevefrca(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "External event E forces output 1."]
        #[inline(always)]
        pub const fn set_eevefrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "External event F forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevffrca(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "External event F forces output 1."]
        #[inline(always)]
        pub const fn set_eevffrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "External event G forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevgfrca(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "External event G forces output 1."]
        #[inline(always)]
        pub const fn set_eevgfrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "External event H forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevhfrca(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "External event H forces output 1."]
        #[inline(always)]
        pub const fn set_eevhfrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "External event I forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevifrca(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "External event I forces output 1."]
        #[inline(always)]
        pub const fn set_eevifrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "External event J forces output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn eevjfrca(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "External event J forces output 1."]
        #[inline(always)]
        pub const fn set_eevjfrca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Crossbar override force mode output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn cofmb(&self) -> super::vals::Cofm {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Cofm::from_bits(val as u8)
        }
        #[doc = "Crossbar override force mode output 2."]
        #[inline(always)]
        pub const fn set_cofmb(&mut self, val: super::vals::Cofm) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "External event A forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevafrcb(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "External event A forces output 2."]
        #[inline(always)]
        pub const fn set_eevafrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "External event B forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevbfrcb(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "External event B forces output 2."]
        #[inline(always)]
        pub const fn set_eevbfrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "External event C forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevcfrcb(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "External event C forces output 2."]
        #[inline(always)]
        pub const fn set_eevcfrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "External event D forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevdfrcb(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "External event D forces output 2."]
        #[inline(always)]
        pub const fn set_eevdfrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "External event E forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevefrcb(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "External event E forces output 2."]
        #[inline(always)]
        pub const fn set_eevefrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "External event F forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevffrcb(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "External event F forces output 2."]
        #[inline(always)]
        pub const fn set_eevffrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "External event G forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevgfrcb(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "External event G forces output 2."]
        #[inline(always)]
        pub const fn set_eevgfrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "External event H forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevhfrcb(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "External event H forces output 2."]
        #[inline(always)]
        pub const fn set_eevhfrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "External event I forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevifrcb(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "External event I forces output 2."]
        #[inline(always)]
        pub const fn set_eevifrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "External event J forces output 2."]
        #[must_use]
        #[inline(always)]
        pub const fn eevjfrcb(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "External event J forces output 2."]
        #[inline(always)]
        pub const fn set_eevjfrcb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
    }
    impl Default for Timxcofe {
        #[inline(always)]
        fn default() -> Timxcofe {
            Timxcofe(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxcofe {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxcofe")
                .field("cofma", &self.cofma())
                .field("eevafrca", &self.eevafrca())
                .field("eevbfrca", &self.eevbfrca())
                .field("eevcfrca", &self.eevcfrca())
                .field("eevdfrca", &self.eevdfrca())
                .field("eevefrca", &self.eevefrca())
                .field("eevffrca", &self.eevffrca())
                .field("eevgfrca", &self.eevgfrca())
                .field("eevhfrca", &self.eevhfrca())
                .field("eevifrca", &self.eevifrca())
                .field("eevjfrca", &self.eevjfrca())
                .field("cofmb", &self.cofmb())
                .field("eevafrcb", &self.eevafrcb())
                .field("eevbfrcb", &self.eevbfrcb())
                .field("eevcfrcb", &self.eevcfrcb())
                .field("eevdfrcb", &self.eevdfrcb())
                .field("eevefrcb", &self.eevefrcb())
                .field("eevffrcb", &self.eevffrcb())
                .field("eevgfrcb", &self.eevgfrcb())
                .field("eevhfrcb", &self.eevhfrcb())
                .field("eevifrcb", &self.eevifrcb())
                .field("eevjfrcb", &self.eevjfrcb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxcofe {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxcofe {{ cofma: {:?}, eevafrca: {=bool:?}, eevbfrca: {=bool:?}, eevcfrca: {=bool:?}, eevdfrca: {=bool:?}, eevefrca: {=bool:?}, eevffrca: {=bool:?}, eevgfrca: {=bool:?}, eevhfrca: {=bool:?}, eevifrca: {=bool:?}, eevjfrca: {=bool:?}, cofmb: {:?}, eevafrcb: {=bool:?}, eevbfrcb: {=bool:?}, eevcfrcb: {=bool:?}, eevdfrcb: {=bool:?}, eevefrcb: {=bool:?}, eevffrcb: {=bool:?}, eevgfrcb: {=bool:?}, eevhfrcb: {=bool:?}, eevifrcb: {=bool:?}, eevjfrcb: {=bool:?} }}",
                self.cofma(),
                self.eevafrca(),
                self.eevbfrca(),
                self.eevcfrca(),
                self.eevdfrca(),
                self.eevefrca(),
                self.eevffrca(),
                self.eevgfrca(),
                self.eevhfrca(),
                self.eevifrca(),
                self.eevjfrca(),
                self.cofmb(),
                self.eevafrcb(),
                self.eevbfrcb(),
                self.eevcfrcb(),
                self.eevdfrcb(),
                self.eevefrcb(),
                self.eevffrcb(),
                self.eevgfrcb(),
                self.eevhfrcb(),
                self.eevifrcb(),
                self.eevjfrcb()
            )
        }
    }
    #[doc = "HRTIM timer x crossbar override trigger register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxcotrg(pub u32);
    impl Timxcotrg {
        #[doc = "Software trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn swt(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Software trigger."]
        #[inline(always)]
        pub const fn set_swt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "FLT1 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "FLT1 trigger."]
        #[inline(always)]
        pub const fn set_flt1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "FLT2 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "FLT2 trigger."]
        #[inline(always)]
        pub const fn set_flt2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "FLT3 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "FLT3 trigger."]
        #[inline(always)]
        pub const fn set_flt3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "FLT4 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt4(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "FLT4 trigger."]
        #[inline(always)]
        pub const fn set_flt4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "FLT5 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt5(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "FLT5 trigger."]
        #[inline(always)]
        pub const fn set_flt5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "FLT6 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt6(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "FLT6 trigger."]
        #[inline(always)]
        pub const fn set_flt6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "FLT7 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt7(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "FLT7 trigger."]
        #[inline(always)]
        pub const fn set_flt7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "FLT8 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt8(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "FLT8 trigger."]
        #[inline(always)]
        pub const fn set_flt8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "FLT1A2 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt1a2(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "FLT1A2 trigger."]
        #[inline(always)]
        pub const fn set_flt1a2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "FLT2A3 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt2a3(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "FLT2A3 trigger."]
        #[inline(always)]
        pub const fn set_flt2a3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "FLT3A4 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt3a4(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "FLT3A4 trigger."]
        #[inline(always)]
        pub const fn set_flt3a4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "FLT4A5 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt4a5(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "FLT4A5 trigger."]
        #[inline(always)]
        pub const fn set_flt4a5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "FLT5A6 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt5a6(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "FLT5A6 trigger."]
        #[inline(always)]
        pub const fn set_flt5a6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "FLT6A7 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt6a7(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "FLT6A7 trigger."]
        #[inline(always)]
        pub const fn set_flt6a7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "FLT7A8 trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn flt7a8(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "FLT7A8 trigger."]
        #[inline(always)]
        pub const fn set_flt7a8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "EEVA trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eeva(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "EEVA trigger."]
        #[inline(always)]
        pub const fn set_eeva(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "EEVB trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eevb(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "EEVB trigger."]
        #[inline(always)]
        pub const fn set_eevb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "EEVC trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eevc(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "EEVC trigger."]
        #[inline(always)]
        pub const fn set_eevc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "EEVD trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eevd(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "EEVD trigger."]
        #[inline(always)]
        pub const fn set_eevd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "EEVE trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eeve(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "EEVE trigger."]
        #[inline(always)]
        pub const fn set_eeve(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "EEVF trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eevf(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "EEVF trigger."]
        #[inline(always)]
        pub const fn set_eevf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "EEVG trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eevg(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "EEVG trigger."]
        #[inline(always)]
        pub const fn set_eevg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "EEVH trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eevh(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "EEVH trigger."]
        #[inline(always)]
        pub const fn set_eevh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "EEVI trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eevi(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "EEVI trigger."]
        #[inline(always)]
        pub const fn set_eevi(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "EEVJ trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn eevj(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "EEVJ trigger."]
        #[inline(always)]
        pub const fn set_eevj(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "External trigger 0."]
        #[must_use]
        #[inline(always)]
        pub const fn ext_trg0(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "External trigger 0."]
        #[inline(always)]
        pub const fn set_ext_trg0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "External trigger 1."]
        #[must_use]
        #[inline(always)]
        pub const fn ext_trg1(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "External trigger 1."]
        #[inline(always)]
        pub const fn set_ext_trg1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "External trigger 2."]
        #[must_use]
        #[inline(always)]
        pub const fn ext_trg2(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "External trigger 2."]
        #[inline(always)]
        pub const fn set_ext_trg2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "External trigger 3."]
        #[must_use]
        #[inline(always)]
        pub const fn ext_trg3(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "External trigger 3."]
        #[inline(always)]
        pub const fn set_ext_trg3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "External trigger 4."]
        #[must_use]
        #[inline(always)]
        pub const fn ext_trg4(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "External trigger 4."]
        #[inline(always)]
        pub const fn set_ext_trg4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "External trigger 5."]
        #[must_use]
        #[inline(always)]
        pub const fn ext_trg5(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "External trigger 5."]
        #[inline(always)]
        pub const fn set_ext_trg5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Timxcotrg {
        #[inline(always)]
        fn default() -> Timxcotrg {
            Timxcotrg(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxcotrg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxcotrg")
                .field("swt", &self.swt())
                .field("flt1", &self.flt1())
                .field("flt2", &self.flt2())
                .field("flt3", &self.flt3())
                .field("flt4", &self.flt4())
                .field("flt5", &self.flt5())
                .field("flt6", &self.flt6())
                .field("flt7", &self.flt7())
                .field("flt8", &self.flt8())
                .field("flt1a2", &self.flt1a2())
                .field("flt2a3", &self.flt2a3())
                .field("flt3a4", &self.flt3a4())
                .field("flt4a5", &self.flt4a5())
                .field("flt5a6", &self.flt5a6())
                .field("flt6a7", &self.flt6a7())
                .field("flt7a8", &self.flt7a8())
                .field("eeva", &self.eeva())
                .field("eevb", &self.eevb())
                .field("eevc", &self.eevc())
                .field("eevd", &self.eevd())
                .field("eeve", &self.eeve())
                .field("eevf", &self.eevf())
                .field("eevg", &self.eevg())
                .field("eevh", &self.eevh())
                .field("eevi", &self.eevi())
                .field("eevj", &self.eevj())
                .field("ext_trg0", &self.ext_trg0())
                .field("ext_trg1", &self.ext_trg1())
                .field("ext_trg2", &self.ext_trg2())
                .field("ext_trg3", &self.ext_trg3())
                .field("ext_trg4", &self.ext_trg4())
                .field("ext_trg5", &self.ext_trg5())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxcotrg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxcotrg {{ swt: {=bool:?}, flt1: {=bool:?}, flt2: {=bool:?}, flt3: {=bool:?}, flt4: {=bool:?}, flt5: {=bool:?}, flt6: {=bool:?}, flt7: {=bool:?}, flt8: {=bool:?}, flt1a2: {=bool:?}, flt2a3: {=bool:?}, flt3a4: {=bool:?}, flt4a5: {=bool:?}, flt5a6: {=bool:?}, flt6a7: {=bool:?}, flt7a8: {=bool:?}, eeva: {=bool:?}, eevb: {=bool:?}, eevc: {=bool:?}, eevd: {=bool:?}, eeve: {=bool:?}, eevf: {=bool:?}, eevg: {=bool:?}, eevh: {=bool:?}, eevi: {=bool:?}, eevj: {=bool:?}, ext_trg0: {=bool:?}, ext_trg1: {=bool:?}, ext_trg2: {=bool:?}, ext_trg3: {=bool:?}, ext_trg4: {=bool:?}, ext_trg5: {=bool:?} }}",
                self.swt(),
                self.flt1(),
                self.flt2(),
                self.flt3(),
                self.flt4(),
                self.flt5(),
                self.flt6(),
                self.flt7(),
                self.flt8(),
                self.flt1a2(),
                self.flt2a3(),
                self.flt3a4(),
                self.flt4a5(),
                self.flt5a6(),
                self.flt6a7(),
                self.flt7a8(),
                self.eeva(),
                self.eevb(),
                self.eevc(),
                self.eevd(),
                self.eeve(),
                self.eevf(),
                self.eevg(),
                self.eevh(),
                self.eevi(),
                self.eevj(),
                self.ext_trg0(),
                self.ext_trg1(),
                self.ext_trg2(),
                self.ext_trg3(),
                self.ext_trg4(),
                self.ext_trg5()
            )
        }
    }
    #[doc = "Timerx Capture X Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxcpt(pub u32);
    impl Timxcpt {
        #[doc = "Timerx Capture X value"]
        #[must_use]
        #[inline(always)]
        pub const fn cpt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Timerx Capture X value"]
        #[inline(always)]
        pub const fn set_cpt(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Timer x capture X direction status (up-down mode)"]
        #[must_use]
        #[inline(always)]
        pub const fn dir(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Timer x capture X direction status (up-down mode)"]
        #[inline(always)]
        pub const fn set_dir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Timxcpt {
        #[inline(always)]
        fn default() -> Timxcpt {
            Timxcpt(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxcpt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxcpt")
                .field("cpt", &self.cpt())
                .field("dir", &self.dir())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxcpt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Timxcpt {{ cpt: {=u16:?}, dir: {=bool:?} }}", self.cpt(), self.dir())
        }
    }
    #[doc = "Timerx Control Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxcr(pub u32);
    impl Timxcr {
        #[doc = "HRTIM Timer x Clock prescaler"]
        #[must_use]
        #[inline(always)]
        pub const fn ckpsc(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "HRTIM Timer x Clock prescaler"]
        #[inline(always)]
        pub const fn set_ckpsc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[doc = "Continuous mode"]
        #[must_use]
        #[inline(always)]
        pub const fn cont(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Continuous mode"]
        #[inline(always)]
        pub const fn set_cont(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Re-triggerable mode"]
        #[must_use]
        #[inline(always)]
        pub const fn retrig(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Re-triggerable mode"]
        #[inline(always)]
        pub const fn set_retrig(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Half mode enable"]
        #[must_use]
        #[inline(always)]
        pub const fn half(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Half mode enable"]
        #[inline(always)]
        pub const fn set_half(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Push-Pull mode enable"]
        #[must_use]
        #[inline(always)]
        pub const fn pshpll(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Push-Pull mode enable"]
        #[inline(always)]
        pub const fn set_pshpll(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Interleaved mode"]
        #[must_use]
        #[inline(always)]
        pub const fn intlvd(&self) -> super::vals::Intlvd {
            let val = (self.0 >> 7usize) & 0x03;
            super::vals::Intlvd::from_bits(val as u8)
        }
        #[doc = "Interleaved mode"]
        #[inline(always)]
        pub const fn set_intlvd(&mut self, val: super::vals::Intlvd) {
            self.0 = (self.0 & !(0x03 << 7usize)) | (((val.to_bits() as u32) & 0x03) << 7usize);
        }
        #[doc = "Re-synchronized update"]
        #[must_use]
        #[inline(always)]
        pub const fn rsyncu(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Re-synchronized update"]
        #[inline(always)]
        pub const fn set_rsyncu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Synchronization Resets Timer X"]
        #[must_use]
        #[inline(always)]
        pub const fn syncrst(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization Resets Timer X"]
        #[inline(always)]
        pub const fn set_syncrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Synchronization Starts Timer X"]
        #[must_use]
        #[inline(always)]
        pub const fn syncstrt(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronization Starts Timer X"]
        #[inline(always)]
        pub const fn set_syncstrt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Delayed CMP2 mode"]
        #[must_use]
        #[inline(always)]
        pub const fn delcmp2(&self) -> super::vals::Delcmp {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Delcmp::from_bits(val as u8)
        }
        #[doc = "Delayed CMP2 mode"]
        #[inline(always)]
        pub const fn set_delcmp2(&mut self, val: super::vals::Delcmp) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Delayed CMP4 mode"]
        #[must_use]
        #[inline(always)]
        pub const fn delcmp4(&self) -> super::vals::Delcmp {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Delcmp::from_bits(val as u8)
        }
        #[doc = "Delayed CMP4 mode"]
        #[inline(always)]
        pub const fn set_delcmp4(&mut self, val: super::vals::Delcmp) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "Timer X update"]
        #[must_use]
        #[inline(always)]
        pub const fn tu(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 16usize + ([3usize, 4usize, 5usize, 6usize, 7usize, 0usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X update"]
        #[inline(always)]
        pub const fn set_tu(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 16usize + ([3usize, 4usize, 5usize, 6usize, 7usize, 0usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer X Repetition update"]
        #[must_use]
        #[inline(always)]
        pub const fn repu(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Timer X Repetition update"]
        #[inline(always)]
        pub const fn set_repu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Timer X reset update"]
        #[must_use]
        #[inline(always)]
        pub const fn rstu(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Timer X reset update"]
        #[inline(always)]
        pub const fn set_rstu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Master Timer update"]
        #[must_use]
        #[inline(always)]
        pub const fn mstu(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Master Timer update"]
        #[inline(always)]
        pub const fn set_mstu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "DAC Synchronization"]
        #[must_use]
        #[inline(always)]
        pub const fn dacsync(&self) -> super::vals::Dacsync {
            let val = (self.0 >> 25usize) & 0x03;
            super::vals::Dacsync::from_bits(val as u8)
        }
        #[doc = "DAC Synchronization"]
        #[inline(always)]
        pub const fn set_dacsync(&mut self, val: super::vals::Dacsync) {
            self.0 = (self.0 & !(0x03 << 25usize)) | (((val.to_bits() as u32) & 0x03) << 25usize);
        }
        #[doc = "Preload enable"]
        #[must_use]
        #[inline(always)]
        pub const fn preen(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Preload enable"]
        #[inline(always)]
        pub const fn set_preen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Update Gating"]
        #[must_use]
        #[inline(always)]
        pub const fn updgat(&self) -> super::vals::Updgat {
            let val = (self.0 >> 28usize) & 0x0f;
            super::vals::Updgat::from_bits(val as u8)
        }
        #[doc = "Update Gating"]
        #[inline(always)]
        pub const fn set_updgat(&mut self, val: super::vals::Updgat) {
            self.0 = (self.0 & !(0x0f << 28usize)) | (((val.to_bits() as u32) & 0x0f) << 28usize);
        }
    }
    impl Default for Timxcr {
        #[inline(always)]
        fn default() -> Timxcr {
            Timxcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxcr")
                .field("ckpsc", &self.ckpsc())
                .field("cont", &self.cont())
                .field("retrig", &self.retrig())
                .field("half", &self.half())
                .field("pshpll", &self.pshpll())
                .field("intlvd", &self.intlvd())
                .field("rsyncu", &self.rsyncu())
                .field("syncrst", &self.syncrst())
                .field("syncstrt", &self.syncstrt())
                .field("delcmp2", &self.delcmp2())
                .field("delcmp4", &self.delcmp4())
                .field("tu[0]", &self.tu(0usize))
                .field("tu[1]", &self.tu(1usize))
                .field("tu[2]", &self.tu(2usize))
                .field("tu[3]", &self.tu(3usize))
                .field("tu[4]", &self.tu(4usize))
                .field("tu[5]", &self.tu(5usize))
                .field("repu", &self.repu())
                .field("rstu", &self.rstu())
                .field("mstu", &self.mstu())
                .field("dacsync", &self.dacsync())
                .field("preen", &self.preen())
                .field("updgat", &self.updgat())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxcr {{ ckpsc: {=u8:?}, cont: {=bool:?}, retrig: {=bool:?}, half: {=bool:?}, pshpll: {=bool:?}, intlvd: {:?}, rsyncu: {=bool:?}, syncrst: {=bool:?}, syncstrt: {=bool:?}, delcmp2: {:?}, delcmp4: {:?}, tu[0]: {=bool:?}, tu[1]: {=bool:?}, tu[2]: {=bool:?}, tu[3]: {=bool:?}, tu[4]: {=bool:?}, tu[5]: {=bool:?}, repu: {=bool:?}, rstu: {=bool:?}, mstu: {=bool:?}, dacsync: {:?}, preen: {=bool:?}, updgat: {:?} }}",
                self.ckpsc(),
                self.cont(),
                self.retrig(),
                self.half(),
                self.pshpll(),
                self.intlvd(),
                self.rsyncu(),
                self.syncrst(),
                self.syncstrt(),
                self.delcmp2(),
                self.delcmp4(),
                self.tu(0usize),
                self.tu(1usize),
                self.tu(2usize),
                self.tu(3usize),
                self.tu(4usize),
                self.tu(5usize),
                self.repu(),
                self.rstu(),
                self.mstu(),
                self.dacsync(),
                self.preen(),
                self.updgat()
            )
        }
    }
    #[doc = "HRTIM Timer X Control Register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxcr2(pub u32);
    impl Timxcr2 {
        #[doc = "Dual channel DAC trigger enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dcde(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Dual channel DAC trigger enable."]
        #[inline(always)]
        pub const fn set_dcde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Dual channel DAC Step trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn dcds(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Dual channel DAC Step trigger."]
        #[inline(always)]
        pub const fn set_dcds(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Dual channel DAC reset trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn dcdr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Dual channel DAC reset trigger."]
        #[inline(always)]
        pub const fn set_dcdr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Up-Down mode."]
        #[must_use]
        #[inline(always)]
        pub const fn udm(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Up-Down mode."]
        #[inline(always)]
        pub const fn set_udm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Roll-over mode."]
        #[must_use]
        #[inline(always)]
        pub const fn rom(&self) -> super::vals::Rom {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Rom::from_bits(val as u8)
        }
        #[doc = "Roll-over mode."]
        #[inline(always)]
        pub const fn set_rom(&mut self, val: super::vals::Rom) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "Output roll-over mode."]
        #[must_use]
        #[inline(always)]
        pub const fn outrom(&self) -> super::vals::Rom {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Rom::from_bits(val as u8)
        }
        #[doc = "Output roll-over mode."]
        #[inline(always)]
        pub const fn set_outrom(&mut self, val: super::vals::Rom) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "ADC roll-over mode."]
        #[must_use]
        #[inline(always)]
        pub const fn adrom(&self) -> super::vals::Rom {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Rom::from_bits(val as u8)
        }
        #[doc = "ADC roll-over mode."]
        #[inline(always)]
        pub const fn set_adrom(&mut self, val: super::vals::Rom) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "Burst mode roll-over mode."]
        #[must_use]
        #[inline(always)]
        pub const fn bmrom(&self) -> super::vals::Rom {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Rom::from_bits(val as u8)
        }
        #[doc = "Burst mode roll-over mode."]
        #[inline(always)]
        pub const fn set_bmrom(&mut self, val: super::vals::Rom) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Fault and event roll-over mode."]
        #[must_use]
        #[inline(always)]
        pub const fn ferom(&self) -> super::vals::Rom {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Rom::from_bits(val as u8)
        }
        #[doc = "Fault and event roll-over mode."]
        #[inline(always)]
        pub const fn set_ferom(&mut self, val: super::vals::Rom) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "Greater than compare 1 PWM mode."]
        #[must_use]
        #[inline(always)]
        pub const fn gtcmp1(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Greater than compare 1 PWM mode."]
        #[inline(always)]
        pub const fn set_gtcmp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Greater than compare 3 PWM mode."]
        #[must_use]
        #[inline(always)]
        pub const fn gtcmp3(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Greater than compare 3 PWM mode."]
        #[inline(always)]
        pub const fn set_gtcmp3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Triggered-half mode."]
        #[must_use]
        #[inline(always)]
        pub const fn trghlf(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Triggered-half mode."]
        #[inline(always)]
        pub const fn set_trghlf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Triggered-half timeout mode."]
        #[must_use]
        #[inline(always)]
        pub const fn trghlft(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Triggered-half timeout mode."]
        #[inline(always)]
        pub const fn set_trghlft(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "ADC trigger for channel 1."]
        #[must_use]
        #[inline(always)]
        pub const fn adctrgch1(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger for channel 1."]
        #[inline(always)]
        pub const fn set_adctrgch1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "ADC trigger for channel 2."]
        #[must_use]
        #[inline(always)]
        pub const fn adctrgch2(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "ADC trigger for channel 2."]
        #[inline(always)]
        pub const fn set_adctrgch2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Crossbar override enable."]
        #[must_use]
        #[inline(always)]
        pub const fn coe(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar override enable."]
        #[inline(always)]
        pub const fn set_coe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Crossbar override rearm."]
        #[must_use]
        #[inline(always)]
        pub const fn cor(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar override rearm."]
        #[inline(always)]
        pub const fn set_cor(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Crossbar override mode."]
        #[must_use]
        #[inline(always)]
        pub const fn com(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar override mode."]
        #[inline(always)]
        pub const fn set_com(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Dual channel DAC crossbar override enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dcdcoe(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Dual channel DAC crossbar override enable."]
        #[inline(always)]
        pub const fn set_dcdcoe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
    }
    impl Default for Timxcr2 {
        #[inline(always)]
        fn default() -> Timxcr2 {
            Timxcr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxcr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxcr2")
                .field("dcde", &self.dcde())
                .field("dcds", &self.dcds())
                .field("dcdr", &self.dcdr())
                .field("udm", &self.udm())
                .field("rom", &self.rom())
                .field("outrom", &self.outrom())
                .field("adrom", &self.adrom())
                .field("bmrom", &self.bmrom())
                .field("ferom", &self.ferom())
                .field("gtcmp1", &self.gtcmp1())
                .field("gtcmp3", &self.gtcmp3())
                .field("trghlf", &self.trghlf())
                .field("trghlft", &self.trghlft())
                .field("adctrgch1", &self.adctrgch1())
                .field("adctrgch2", &self.adctrgch2())
                .field("coe", &self.coe())
                .field("cor", &self.cor())
                .field("com", &self.com())
                .field("dcdcoe", &self.dcdcoe())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxcr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxcr2 {{ dcde: {=bool:?}, dcds: {=bool:?}, dcdr: {=bool:?}, udm: {=bool:?}, rom: {:?}, outrom: {:?}, adrom: {:?}, bmrom: {:?}, ferom: {:?}, gtcmp1: {=bool:?}, gtcmp3: {=bool:?}, trghlf: {=bool:?}, trghlft: {=bool:?}, adctrgch1: {=bool:?}, adctrgch2: {=bool:?}, coe: {=bool:?}, cor: {=bool:?}, com: {=bool:?}, dcdcoe: {=bool:?} }}",
                self.dcde(),
                self.dcds(),
                self.dcdr(),
                self.udm(),
                self.rom(),
                self.outrom(),
                self.adrom(),
                self.bmrom(),
                self.ferom(),
                self.gtcmp1(),
                self.gtcmp3(),
                self.trghlf(),
                self.trghlft(),
                self.adctrgch1(),
                self.adctrgch2(),
                self.coe(),
                self.cor(),
                self.com(),
                self.dcdcoe()
            )
        }
    }
    #[doc = "Timerx DMA / Interrupt Enable Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxdier(pub u32);
    impl Timxdier {
        #[doc = "Compare X Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cmpie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Compare X Interrupt Enable"]
        #[inline(always)]
        pub const fn set_cmpie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Repetition Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn repie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Repetition Interrupt Enable"]
        #[inline(always)]
        pub const fn set_repie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Crossbar Override Trigger interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cotie(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar Override Trigger interrupt enable."]
        #[inline(always)]
        pub const fn set_cotie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Update Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn updie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Update Interrupt Enable"]
        #[inline(always)]
        pub const fn set_updie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Capture Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cptie(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 7usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Capture Interrupt Enable"]
        #[inline(always)]
        pub const fn set_cptie(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 7usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Set Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn setrie(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 9usize + ([0usize, 2usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Set Interrupt Enable"]
        #[inline(always)]
        pub const fn set_setrie(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 9usize + ([0usize, 2usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Reset Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rstrie(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 10usize + ([0usize, 2usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Reset Interrupt Enable"]
        #[inline(always)]
        pub const fn set_rstrie(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 10usize + ([0usize, 2usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Reset/roll-over Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rstie(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Reset/roll-over Interrupt Enable"]
        #[inline(always)]
        pub const fn set_rstie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Delayed Protection Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dlyprtie(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Delayed Protection Interrupt Enable"]
        #[inline(always)]
        pub const fn set_dlyprtie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Crossbar override rearm delay elapsed interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cordeie(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar override rearm delay elapsed interrupt enable."]
        #[inline(always)]
        pub const fn set_cordeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Compare X DMA request Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cmpde(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Compare X DMA request Enable"]
        #[inline(always)]
        pub const fn set_cmpde(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Repetition DMA request Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn repde(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Repetition DMA request Enable"]
        #[inline(always)]
        pub const fn set_repde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Crossbar Override Trigger DMA request enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cotde(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar Override Trigger DMA request enable."]
        #[inline(always)]
        pub const fn set_cotde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Update DMA request Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn updde(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Update DMA request Enable"]
        #[inline(always)]
        pub const fn set_updde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Capture X DMA request Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cptde(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 23usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Capture X DMA request Enable"]
        #[inline(always)]
        pub const fn set_cptde(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 23usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Set DMA request Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn setrde(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 25usize + ([0usize, 2usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Set DMA request Enable"]
        #[inline(always)]
        pub const fn set_setrde(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 25usize + ([0usize, 2usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Reset DMA request Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rstrde(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 26usize + ([0usize, 2usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Reset DMA request Enable"]
        #[inline(always)]
        pub const fn set_rstrde(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 26usize + ([0usize, 2usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Reset/roll-over DMA request Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rstde(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Reset/roll-over DMA request Enable"]
        #[inline(always)]
        pub const fn set_rstde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Delayed Protection DMA request Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dlyprtde(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Delayed Protection DMA request Enable"]
        #[inline(always)]
        pub const fn set_dlyprtde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Crossbar override rearm delay elapsed DMA request enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cordede(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar override rearm delay elapsed DMA request enable."]
        #[inline(always)]
        pub const fn set_cordede(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Timxdier {
        #[inline(always)]
        fn default() -> Timxdier {
            Timxdier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxdier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxdier")
                .field("cmpie[0]", &self.cmpie(0usize))
                .field("cmpie[1]", &self.cmpie(1usize))
                .field("cmpie[2]", &self.cmpie(2usize))
                .field("cmpie[3]", &self.cmpie(3usize))
                .field("repie", &self.repie())
                .field("cotie", &self.cotie())
                .field("updie", &self.updie())
                .field("cptie[0]", &self.cptie(0usize))
                .field("cptie[1]", &self.cptie(1usize))
                .field("setrie[0]", &self.setrie(0usize))
                .field("setrie[1]", &self.setrie(1usize))
                .field("rstrie[0]", &self.rstrie(0usize))
                .field("rstrie[1]", &self.rstrie(1usize))
                .field("rstie", &self.rstie())
                .field("dlyprtie", &self.dlyprtie())
                .field("cordeie", &self.cordeie())
                .field("cmpde[0]", &self.cmpde(0usize))
                .field("cmpde[1]", &self.cmpde(1usize))
                .field("cmpde[2]", &self.cmpde(2usize))
                .field("cmpde[3]", &self.cmpde(3usize))
                .field("repde", &self.repde())
                .field("cotde", &self.cotde())
                .field("updde", &self.updde())
                .field("cptde[0]", &self.cptde(0usize))
                .field("cptde[1]", &self.cptde(1usize))
                .field("setrde[0]", &self.setrde(0usize))
                .field("setrde[1]", &self.setrde(1usize))
                .field("rstrde[0]", &self.rstrde(0usize))
                .field("rstrde[1]", &self.rstrde(1usize))
                .field("rstde", &self.rstde())
                .field("dlyprtde", &self.dlyprtde())
                .field("cordede", &self.cordede())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxdier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxdier {{ cmpie[0]: {=bool:?}, cmpie[1]: {=bool:?}, cmpie[2]: {=bool:?}, cmpie[3]: {=bool:?}, repie: {=bool:?}, cotie: {=bool:?}, updie: {=bool:?}, cptie[0]: {=bool:?}, cptie[1]: {=bool:?}, setrie[0]: {=bool:?}, setrie[1]: {=bool:?}, rstrie[0]: {=bool:?}, rstrie[1]: {=bool:?}, rstie: {=bool:?}, dlyprtie: {=bool:?}, cordeie: {=bool:?}, cmpde[0]: {=bool:?}, cmpde[1]: {=bool:?}, cmpde[2]: {=bool:?}, cmpde[3]: {=bool:?}, repde: {=bool:?}, cotde: {=bool:?}, updde: {=bool:?}, cptde[0]: {=bool:?}, cptde[1]: {=bool:?}, setrde[0]: {=bool:?}, setrde[1]: {=bool:?}, rstrde[0]: {=bool:?}, rstrde[1]: {=bool:?}, rstde: {=bool:?}, dlyprtde: {=bool:?}, cordede: {=bool:?} }}",
                self.cmpie(0usize),
                self.cmpie(1usize),
                self.cmpie(2usize),
                self.cmpie(3usize),
                self.repie(),
                self.cotie(),
                self.updie(),
                self.cptie(0usize),
                self.cptie(1usize),
                self.setrie(0usize),
                self.setrie(1usize),
                self.rstrie(0usize),
                self.rstrie(1usize),
                self.rstie(),
                self.dlyprtie(),
                self.cordeie(),
                self.cmpde(0usize),
                self.cmpde(1usize),
                self.cmpde(2usize),
                self.cmpde(3usize),
                self.repde(),
                self.cotde(),
                self.updde(),
                self.cptde(0usize),
                self.cptde(1usize),
                self.setrde(0usize),
                self.setrde(1usize),
                self.rstrde(0usize),
                self.rstrde(1usize),
                self.rstde(),
                self.dlyprtde(),
                self.cordede()
            )
        }
    }
    #[doc = "Timerx Deadtime Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxdt(pub u32);
    impl Timxdt {
        #[doc = "Deadtime rising value timer x."]
        #[must_use]
        #[inline(always)]
        pub const fn dtr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "Deadtime rising value timer x."]
        #[inline(always)]
        pub const fn set_dtr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Sign deadtime rising value timer x."]
        #[must_use]
        #[inline(always)]
        pub const fn sdtr(&self) -> super::vals::Sdt {
            let val = (self.0 >> 9usize) & 0x01;
            super::vals::Sdt::from_bits(val as u8)
        }
        #[doc = "Sign deadtime rising value timer x."]
        #[inline(always)]
        pub const fn set_sdtr(&mut self, val: super::vals::Sdt) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
        }
        #[doc = "Deadtime prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprsc(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x07;
            val as u8
        }
        #[doc = "Deadtime prescaler."]
        #[inline(always)]
        pub const fn set_dtprsc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 10usize)) | (((val as u32) & 0x07) << 10usize);
        }
        #[doc = "Deadtime rising sign lock timer x."]
        #[must_use]
        #[inline(always)]
        pub const fn dtrslk(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Deadtime rising sign lock timer x."]
        #[inline(always)]
        pub const fn set_dtrslk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Deadtime rising lock timer x."]
        #[must_use]
        #[inline(always)]
        pub const fn dtrlk(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Deadtime rising lock timer x."]
        #[inline(always)]
        pub const fn set_dtrlk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Deadtime falling value timer x."]
        #[must_use]
        #[inline(always)]
        pub const fn dtf(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x01ff;
            val as u16
        }
        #[doc = "Deadtime falling value timer x."]
        #[inline(always)]
        pub const fn set_dtf(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 16usize)) | (((val as u32) & 0x01ff) << 16usize);
        }
        #[doc = "Sign deadtime falling value timer x."]
        #[must_use]
        #[inline(always)]
        pub const fn sdtf(&self) -> super::vals::Sdt {
            let val = (self.0 >> 25usize) & 0x01;
            super::vals::Sdt::from_bits(val as u8)
        }
        #[doc = "Sign deadtime falling value timer x."]
        #[inline(always)]
        pub const fn set_sdtf(&mut self, val: super::vals::Sdt) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val.to_bits() as u32) & 0x01) << 25usize);
        }
        #[doc = "Deadtime mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dtm(&self) -> super::vals::Dtm {
            let val = (self.0 >> 26usize) & 0x03;
            super::vals::Dtm::from_bits(val as u8)
        }
        #[doc = "Deadtime mode."]
        #[inline(always)]
        pub const fn set_dtm(&mut self, val: super::vals::Dtm) {
            self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
        }
        #[doc = "Deadtime falling sign lock timer x."]
        #[must_use]
        #[inline(always)]
        pub const fn dtfslk(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Deadtime falling sign lock timer x."]
        #[inline(always)]
        pub const fn set_dtfslk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Deadtime falling lock timer x."]
        #[must_use]
        #[inline(always)]
        pub const fn dtflk(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Deadtime falling lock timer x."]
        #[inline(always)]
        pub const fn set_dtflk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Timxdt {
        #[inline(always)]
        fn default() -> Timxdt {
            Timxdt(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxdt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxdt")
                .field("dtr", &self.dtr())
                .field("sdtr", &self.sdtr())
                .field("dtprsc", &self.dtprsc())
                .field("dtrslk", &self.dtrslk())
                .field("dtrlk", &self.dtrlk())
                .field("dtf", &self.dtf())
                .field("sdtf", &self.sdtf())
                .field("dtm", &self.dtm())
                .field("dtfslk", &self.dtfslk())
                .field("dtflk", &self.dtflk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxdt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxdt {{ dtr: {=u16:?}, sdtr: {:?}, dtprsc: {=u8:?}, dtrslk: {=bool:?}, dtrlk: {=bool:?}, dtf: {=u16:?}, sdtf: {:?}, dtm: {:?}, dtfslk: {=bool:?}, dtflk: {=bool:?} }}",
                self.dtr(),
                self.sdtr(),
                self.dtprsc(),
                self.dtrslk(),
                self.dtrlk(),
                self.dtf(),
                self.sdtf(),
                self.dtm(),
                self.dtfslk(),
                self.dtflk()
            )
        }
    }
    #[doc = "Timer X External Event Filtering Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxeef(pub u32);
    impl Timxeef {
        #[doc = "External Event X latch"]
        #[must_use]
        #[inline(always)]
        pub const fn ltch(&self, n: usize) -> bool {
            assert!(n < 5usize);
            let offs = 0usize + n * 6usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X latch"]
        #[inline(always)]
        pub const fn set_ltch(&mut self, n: usize, val: bool) {
            assert!(n < 5usize);
            let offs = 0usize + n * 6usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "External Event X filter"]
        #[must_use]
        #[inline(always)]
        pub const fn fltr(&self, n: usize) -> super::vals::Eefltr {
            assert!(n < 5usize);
            let offs = 1usize + n * 6usize;
            let val = (self.0 >> offs) & 0x1f;
            super::vals::Eefltr::from_bits(val as u8)
        }
        #[doc = "External Event X filter"]
        #[inline(always)]
        pub const fn set_fltr(&mut self, n: usize, val: super::vals::Eefltr) {
            assert!(n < 5usize);
            let offs = 1usize + n * 6usize;
            self.0 = (self.0 & !(0x1f << offs)) | (((val.to_bits() as u32) & 0x1f) << offs);
        }
    }
    impl Default for Timxeef {
        #[inline(always)]
        fn default() -> Timxeef {
            Timxeef(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxeef {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxeef")
                .field("ltch[0]", &self.ltch(0usize))
                .field("ltch[1]", &self.ltch(1usize))
                .field("ltch[2]", &self.ltch(2usize))
                .field("ltch[3]", &self.ltch(3usize))
                .field("ltch[4]", &self.ltch(4usize))
                .field("fltr[0]", &self.fltr(0usize))
                .field("fltr[1]", &self.fltr(1usize))
                .field("fltr[2]", &self.fltr(2usize))
                .field("fltr[3]", &self.fltr(3usize))
                .field("fltr[4]", &self.fltr(4usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxeef {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxeef {{ ltch[0]: {=bool:?}, ltch[1]: {=bool:?}, ltch[2]: {=bool:?}, ltch[3]: {=bool:?}, ltch[4]: {=bool:?}, fltr[0]: {:?}, fltr[1]: {:?}, fltr[2]: {:?}, fltr[3]: {:?}, fltr[4]: {:?} }}",
                self.ltch(0usize),
                self.ltch(1usize),
                self.ltch(2usize),
                self.ltch(3usize),
                self.ltch(4usize),
                self.fltr(0usize),
                self.fltr(1usize),
                self.fltr(2usize),
                self.fltr(3usize),
                self.fltr(4usize)
            )
        }
    }
    #[doc = "HRTIM timer x external event filtering register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxeefr3(pub u32);
    impl Timxeefr3 {
        #[doc = "External event Y counter enable."]
        #[must_use]
        #[inline(always)]
        pub const fn eevyce(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "External event Y counter enable."]
        #[inline(always)]
        pub const fn set_eevyce(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "External event Y counter reset."]
        #[must_use]
        #[inline(always)]
        pub const fn eevycres(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "External event Y counter reset."]
        #[inline(always)]
        pub const fn set_eevycres(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "External event Y reset mode."]
        #[must_use]
        #[inline(always)]
        pub const fn eevyrstm(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "External event Y reset mode."]
        #[inline(always)]
        pub const fn set_eevyrstm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "External event Y Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn eevysel(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "External event Y Selection."]
        #[inline(always)]
        pub const fn set_eevysel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "External event Y counter."]
        #[must_use]
        #[inline(always)]
        pub const fn eevycnt(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "External event Y counter."]
        #[inline(always)]
        pub const fn set_eevycnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "External event Z counter enable."]
        #[must_use]
        #[inline(always)]
        pub const fn eevzce(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "External event Z counter enable."]
        #[inline(always)]
        pub const fn set_eevzce(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "External event Z counter reset."]
        #[must_use]
        #[inline(always)]
        pub const fn eevzcres(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "External event Z counter reset."]
        #[inline(always)]
        pub const fn set_eevzcres(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "External event Z reset mode."]
        #[must_use]
        #[inline(always)]
        pub const fn eevzrstm(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "External event Z reset mode."]
        #[inline(always)]
        pub const fn set_eevzrstm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "External event Z selection."]
        #[must_use]
        #[inline(always)]
        pub const fn eevzsel(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x0f;
            val as u8
        }
        #[doc = "External event Z selection."]
        #[inline(always)]
        pub const fn set_eevzsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
        }
        #[doc = "External event Z counter."]
        #[must_use]
        #[inline(always)]
        pub const fn eevzcnt(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x3f;
            val as u8
        }
        #[doc = "External event Z counter."]
        #[inline(always)]
        pub const fn set_eevzcnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 24usize)) | (((val as u32) & 0x3f) << 24usize);
        }
    }
    impl Default for Timxeefr3 {
        #[inline(always)]
        fn default() -> Timxeefr3 {
            Timxeefr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxeefr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxeefr3")
                .field("eevyce", &self.eevyce())
                .field("eevycres", &self.eevycres())
                .field("eevyrstm", &self.eevyrstm())
                .field("eevysel", &self.eevysel())
                .field("eevycnt", &self.eevycnt())
                .field("eevzce", &self.eevzce())
                .field("eevzcres", &self.eevzcres())
                .field("eevzrstm", &self.eevzrstm())
                .field("eevzsel", &self.eevzsel())
                .field("eevzcnt", &self.eevzcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxeefr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxeefr3 {{ eevyce: {=bool:?}, eevycres: {=bool:?}, eevyrstm: {=bool:?}, eevysel: {=u8:?}, eevycnt: {=u8:?}, eevzce: {=bool:?}, eevzcres: {=bool:?}, eevzrstm: {=bool:?}, eevzsel: {=u8:?}, eevzcnt: {=u8:?} }}",
                self.eevyce(),
                self.eevycres(),
                self.eevyrstm(),
                self.eevysel(),
                self.eevycnt(),
                self.eevzce(),
                self.eevzcres(),
                self.eevzrstm(),
                self.eevzsel(),
                self.eevzcnt()
            )
        }
    }
    #[doc = "HRTIM timer x external event selection register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxeesel(pub u32);
    impl Timxeesel {
        #[doc = "External event A selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevasel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event A selection"]
        #[inline(always)]
        pub const fn set_eevasel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "External event B selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevbsel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 3usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event B selection"]
        #[inline(always)]
        pub const fn set_eevbsel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
        }
        #[doc = "External event C selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevcsel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event C selection"]
        #[inline(always)]
        pub const fn set_eevcsel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "External event D selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevdsel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 9usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event D selection"]
        #[inline(always)]
        pub const fn set_eevdsel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 9usize)) | (((val.to_bits() as u32) & 0x03) << 9usize);
        }
        #[doc = "External event E selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevesel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event E selection"]
        #[inline(always)]
        pub const fn set_eevesel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "External event F selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevfsel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event F selection"]
        #[inline(always)]
        pub const fn set_eevfsel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "External event G selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevgsel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 19usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event G selection"]
        #[inline(always)]
        pub const fn set_eevgsel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 19usize)) | (((val.to_bits() as u32) & 0x03) << 19usize);
        }
        #[doc = "External event H selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevhsel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 22usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event H selection"]
        #[inline(always)]
        pub const fn set_eevhsel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
        }
        #[doc = "External event I selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevisel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 25usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event I selection"]
        #[inline(always)]
        pub const fn set_eevisel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 25usize)) | (((val.to_bits() as u32) & 0x03) << 25usize);
        }
        #[doc = "External event J selection"]
        #[must_use]
        #[inline(always)]
        pub const fn eevjsel(&self) -> super::vals::Eevsel {
            let val = (self.0 >> 28usize) & 0x03;
            super::vals::Eevsel::from_bits(val as u8)
        }
        #[doc = "External event J selection"]
        #[inline(always)]
        pub const fn set_eevjsel(&mut self, val: super::vals::Eevsel) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val.to_bits() as u32) & 0x03) << 28usize);
        }
    }
    impl Default for Timxeesel {
        #[inline(always)]
        fn default() -> Timxeesel {
            Timxeesel(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxeesel {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxeesel")
                .field("eevasel", &self.eevasel())
                .field("eevbsel", &self.eevbsel())
                .field("eevcsel", &self.eevcsel())
                .field("eevdsel", &self.eevdsel())
                .field("eevesel", &self.eevesel())
                .field("eevfsel", &self.eevfsel())
                .field("eevgsel", &self.eevgsel())
                .field("eevhsel", &self.eevhsel())
                .field("eevisel", &self.eevisel())
                .field("eevjsel", &self.eevjsel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxeesel {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxeesel {{ eevasel: {:?}, eevbsel: {:?}, eevcsel: {:?}, eevdsel: {:?}, eevesel: {:?}, eevfsel: {:?}, eevgsel: {:?}, eevhsel: {:?}, eevisel: {:?}, eevjsel: {:?} }}",
                self.eevasel(),
                self.eevbsel(),
                self.eevcsel(),
                self.eevdsel(),
                self.eevesel(),
                self.eevfsel(),
                self.eevgsel(),
                self.eevhsel(),
                self.eevisel(),
                self.eevjsel()
            )
        }
    }
    #[doc = "Timerx Fault Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxflt(pub u32);
    impl Timxflt {
        #[doc = "Fault X enable"]
        #[must_use]
        #[inline(always)]
        pub const fn flten(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Fault X enable"]
        #[inline(always)]
        pub const fn set_flten(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Fault 1 AND Fault 2 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn flt1a2en(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Fault 1 AND Fault 2 enable."]
        #[inline(always)]
        pub const fn set_flt1a2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Fault 2 AND Fault 3 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn flt2a3en(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Fault 2 AND Fault 3 enable."]
        #[inline(always)]
        pub const fn set_flt2a3en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Fault 3 AND Fault 4 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn flt3a4en(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Fault 3 AND Fault 4 enable."]
        #[inline(always)]
        pub const fn set_flt3a4en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Fault 4 AND Fault 5 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn flt4a5en(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Fault 4 AND Fault 5 enable."]
        #[inline(always)]
        pub const fn set_flt4a5en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Fault 5 AND Fault 6 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn flt5a6en(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Fault 5 AND Fault 6 enable."]
        #[inline(always)]
        pub const fn set_flt5a6en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Fault 6 AND Fault 7 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn flt6a7en(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Fault 6 AND Fault 7 enable."]
        #[inline(always)]
        pub const fn set_flt6a7en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Fault 7 AND Fault 8 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn flt7a8en(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Fault 7 AND Fault 8 enable."]
        #[inline(always)]
        pub const fn set_flt7a8en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Fault sources Lock"]
        #[must_use]
        #[inline(always)]
        pub const fn fltlck(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Fault sources Lock"]
        #[inline(always)]
        pub const fn set_fltlck(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Timxflt {
        #[inline(always)]
        fn default() -> Timxflt {
            Timxflt(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxflt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxflt")
                .field("flten[0]", &self.flten(0usize))
                .field("flten[1]", &self.flten(1usize))
                .field("flten[2]", &self.flten(2usize))
                .field("flten[3]", &self.flten(3usize))
                .field("flten[4]", &self.flten(4usize))
                .field("flten[5]", &self.flten(5usize))
                .field("flten[6]", &self.flten(6usize))
                .field("flten[7]", &self.flten(7usize))
                .field("flt1a2en", &self.flt1a2en())
                .field("flt2a3en", &self.flt2a3en())
                .field("flt3a4en", &self.flt3a4en())
                .field("flt4a5en", &self.flt4a5en())
                .field("flt5a6en", &self.flt5a6en())
                .field("flt6a7en", &self.flt6a7en())
                .field("flt7a8en", &self.flt7a8en())
                .field("fltlck", &self.fltlck())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxflt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxflt {{ flten[0]: {=bool:?}, flten[1]: {=bool:?}, flten[2]: {=bool:?}, flten[3]: {=bool:?}, flten[4]: {=bool:?}, flten[5]: {=bool:?}, flten[6]: {=bool:?}, flten[7]: {=bool:?}, flt1a2en: {=bool:?}, flt2a3en: {=bool:?}, flt3a4en: {=bool:?}, flt4a5en: {=bool:?}, flt5a6en: {=bool:?}, flt6a7en: {=bool:?}, flt7a8en: {=bool:?}, fltlck: {=bool:?} }}",
                self.flten(0usize),
                self.flten(1usize),
                self.flten(2usize),
                self.flten(3usize),
                self.flten(4usize),
                self.flten(5usize),
                self.flten(6usize),
                self.flten(7usize),
                self.flt1a2en(),
                self.flt2a3en(),
                self.flt3a4en(),
                self.flt4a5en(),
                self.flt5a6en(),
                self.flt6a7en(),
                self.flt7a8en(),
                self.fltlck()
            )
        }
    }
    #[doc = "Timerx Interrupt Clear Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxicr(pub u32);
    impl Timxicr {
        #[doc = "Compare X Interrupt flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn cmpc(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Compare X Interrupt flag Clear"]
        #[inline(always)]
        pub const fn set_cmpc(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Repetition Interrupt flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn repc(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Repetition Interrupt flag Clear"]
        #[inline(always)]
        pub const fn set_repc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Crossbar Override Trigger flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cotc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar Override Trigger flag clear."]
        #[inline(always)]
        pub const fn set_cotc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Update Interrupt flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn updc(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Update Interrupt flag Clear"]
        #[inline(always)]
        pub const fn set_updc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Capture X Interrupt flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn cptc(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 7usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Capture X Interrupt flag Clear"]
        #[inline(always)]
        pub const fn set_cptc(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 7usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Set flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn setrc(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 9usize + ([0usize, 2usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Set flag Clear"]
        #[inline(always)]
        pub const fn set_setrc(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 9usize + ([0usize, 2usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Reset flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn rstrc(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 10usize + ([0usize, 2usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Reset flag Clear"]
        #[inline(always)]
        pub const fn set_rstrc(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 10usize + ([0usize, 2usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Reset Interrupt flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn rstc(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Reset Interrupt flag Clear"]
        #[inline(always)]
        pub const fn set_rstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Delayed Protection Flag Clear"]
        #[must_use]
        #[inline(always)]
        pub const fn dlyprtc(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Delayed Protection Flag Clear"]
        #[inline(always)]
        pub const fn set_dlyprtc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Crossbar Override Rearm Delay Elapsed flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cordec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar Override Rearm Delay Elapsed flag clear."]
        #[inline(always)]
        pub const fn set_cordec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Timxicr {
        #[inline(always)]
        fn default() -> Timxicr {
            Timxicr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxicr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxicr")
                .field("cmpc[0]", &self.cmpc(0usize))
                .field("cmpc[1]", &self.cmpc(1usize))
                .field("cmpc[2]", &self.cmpc(2usize))
                .field("cmpc[3]", &self.cmpc(3usize))
                .field("repc", &self.repc())
                .field("cotc", &self.cotc())
                .field("updc", &self.updc())
                .field("cptc[0]", &self.cptc(0usize))
                .field("cptc[1]", &self.cptc(1usize))
                .field("setrc[0]", &self.setrc(0usize))
                .field("setrc[1]", &self.setrc(1usize))
                .field("rstrc[0]", &self.rstrc(0usize))
                .field("rstrc[1]", &self.rstrc(1usize))
                .field("rstc", &self.rstc())
                .field("dlyprtc", &self.dlyprtc())
                .field("cordec", &self.cordec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxicr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxicr {{ cmpc[0]: {=bool:?}, cmpc[1]: {=bool:?}, cmpc[2]: {=bool:?}, cmpc[3]: {=bool:?}, repc: {=bool:?}, cotc: {=bool:?}, updc: {=bool:?}, cptc[0]: {=bool:?}, cptc[1]: {=bool:?}, setrc[0]: {=bool:?}, setrc[1]: {=bool:?}, rstrc[0]: {=bool:?}, rstrc[1]: {=bool:?}, rstc: {=bool:?}, dlyprtc: {=bool:?}, cordec: {=bool:?} }}",
                self.cmpc(0usize),
                self.cmpc(1usize),
                self.cmpc(2usize),
                self.cmpc(3usize),
                self.repc(),
                self.cotc(),
                self.updc(),
                self.cptc(0usize),
                self.cptc(1usize),
                self.setrc(0usize),
                self.setrc(1usize),
                self.rstrc(0usize),
                self.rstrc(1usize),
                self.rstc(),
                self.dlyprtc(),
                self.cordec()
            )
        }
    }
    #[doc = "Timerx Interrupt Status Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxisr(pub u32);
    impl Timxisr {
        #[doc = "Compare X Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn cmp(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Compare X Interrupt Flag"]
        #[inline(always)]
        pub const fn set_cmp(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Repetition Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn rep(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Repetition Interrupt Flag"]
        #[inline(always)]
        pub const fn set_rep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Crossbar Override Trigger flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cot(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar Override Trigger flag."]
        #[inline(always)]
        pub const fn set_cot(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Update Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn upd(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Update Interrupt Flag"]
        #[inline(always)]
        pub const fn set_upd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Capture X Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn cpt(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 7usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Capture X Interrupt Flag"]
        #[inline(always)]
        pub const fn set_cpt(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 7usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Set Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn setr(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 9usize + ([0usize, 2usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Set Interrupt Flag"]
        #[inline(always)]
        pub const fn set_setr(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 9usize + ([0usize, 2usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Reset Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn rstr(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 10usize + ([0usize, 2usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Reset Interrupt Flag"]
        #[inline(always)]
        pub const fn set_rstr(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 10usize + ([0usize, 2usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Reset Interrupt Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn rst(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Reset Interrupt Flag"]
        #[inline(always)]
        pub const fn set_rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Delayed Protection Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn dlyprt(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Delayed Protection Flag"]
        #[inline(always)]
        pub const fn set_dlyprt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Crossbar Override Rearm Delay Elapsed flag."]
        #[must_use]
        #[inline(always)]
        pub const fn corde(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar Override Rearm Delay Elapsed flag."]
        #[inline(always)]
        pub const fn set_corde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Current Push Pull Status"]
        #[must_use]
        #[inline(always)]
        pub const fn cppstat(&self) -> super::vals::Cppstat {
            let val = (self.0 >> 16usize) & 0x01;
            super::vals::Cppstat::from_bits(val as u8)
        }
        #[doc = "Current Push Pull Status"]
        #[inline(always)]
        pub const fn set_cppstat(&mut self, val: super::vals::Cppstat) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val.to_bits() as u32) & 0x01) << 16usize);
        }
        #[doc = "Idle Push Pull Status"]
        #[must_use]
        #[inline(always)]
        pub const fn ippstat(&self) -> super::vals::Ippstat {
            let val = (self.0 >> 17usize) & 0x01;
            super::vals::Ippstat::from_bits(val as u8)
        }
        #[doc = "Idle Push Pull Status"]
        #[inline(always)]
        pub const fn set_ippstat(&mut self, val: super::vals::Ippstat) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val.to_bits() as u32) & 0x01) << 17usize);
        }
        #[doc = "Output X State"]
        #[must_use]
        #[inline(always)]
        pub const fn ostat(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 18usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X State"]
        #[inline(always)]
        pub const fn set_ostat(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 18usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Copy"]
        #[must_use]
        #[inline(always)]
        pub const fn ocpy(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 20usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Copy"]
        #[inline(always)]
        pub const fn set_ocpy(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 20usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Crossbar Override status."]
        #[must_use]
        #[inline(always)]
        pub const fn cos(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar Override status."]
        #[inline(always)]
        pub const fn set_cos(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Crossbar Override Trigger status."]
        #[must_use]
        #[inline(always)]
        pub const fn cots(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Crossbar Override Trigger status."]
        #[inline(always)]
        pub const fn set_cots(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Timxisr {
        #[inline(always)]
        fn default() -> Timxisr {
            Timxisr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxisr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxisr")
                .field("cmp[0]", &self.cmp(0usize))
                .field("cmp[1]", &self.cmp(1usize))
                .field("cmp[2]", &self.cmp(2usize))
                .field("cmp[3]", &self.cmp(3usize))
                .field("rep", &self.rep())
                .field("cot", &self.cot())
                .field("upd", &self.upd())
                .field("cpt[0]", &self.cpt(0usize))
                .field("cpt[1]", &self.cpt(1usize))
                .field("setr[0]", &self.setr(0usize))
                .field("setr[1]", &self.setr(1usize))
                .field("rstr[0]", &self.rstr(0usize))
                .field("rstr[1]", &self.rstr(1usize))
                .field("rst", &self.rst())
                .field("dlyprt", &self.dlyprt())
                .field("corde", &self.corde())
                .field("cppstat", &self.cppstat())
                .field("ippstat", &self.ippstat())
                .field("ostat[0]", &self.ostat(0usize))
                .field("ostat[1]", &self.ostat(1usize))
                .field("ocpy[0]", &self.ocpy(0usize))
                .field("ocpy[1]", &self.ocpy(1usize))
                .field("cos", &self.cos())
                .field("cots", &self.cots())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxisr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxisr {{ cmp[0]: {=bool:?}, cmp[1]: {=bool:?}, cmp[2]: {=bool:?}, cmp[3]: {=bool:?}, rep: {=bool:?}, cot: {=bool:?}, upd: {=bool:?}, cpt[0]: {=bool:?}, cpt[1]: {=bool:?}, setr[0]: {=bool:?}, setr[1]: {=bool:?}, rstr[0]: {=bool:?}, rstr[1]: {=bool:?}, rst: {=bool:?}, dlyprt: {=bool:?}, corde: {=bool:?}, cppstat: {:?}, ippstat: {:?}, ostat[0]: {=bool:?}, ostat[1]: {=bool:?}, ocpy[0]: {=bool:?}, ocpy[1]: {=bool:?}, cos: {=bool:?}, cots: {=bool:?} }}",
                self.cmp(0usize),
                self.cmp(1usize),
                self.cmp(2usize),
                self.cmp(3usize),
                self.rep(),
                self.cot(),
                self.upd(),
                self.cpt(0usize),
                self.cpt(1usize),
                self.setr(0usize),
                self.setr(1usize),
                self.rstr(0usize),
                self.rstr(1usize),
                self.rst(),
                self.dlyprt(),
                self.corde(),
                self.cppstat(),
                self.ippstat(),
                self.ostat(0usize),
                self.ostat(1usize),
                self.ocpy(0usize),
                self.ocpy(1usize),
                self.cos(),
                self.cots()
            )
        }
    }
    #[doc = "Timerx Output Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxoutr(pub u32);
    impl Timxoutr {
        #[doc = "Output X polarity"]
        #[must_use]
        #[inline(always)]
        pub const fn pol(&self, n: usize) -> super::vals::Pol {
            assert!(n < 2usize);
            let offs = 1usize + ([0usize, 16usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            super::vals::Pol::from_bits(val as u8)
        }
        #[doc = "Output X polarity"]
        #[inline(always)]
        pub const fn set_pol(&mut self, n: usize, val: super::vals::Pol) {
            assert!(n < 2usize);
            let offs = 1usize + ([0usize, 16usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
        #[doc = "Output X Idle mode"]
        #[must_use]
        #[inline(always)]
        pub const fn idlem(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 2usize + ([0usize, 16usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Idle mode"]
        #[inline(always)]
        pub const fn set_idlem(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 2usize + ([0usize, 16usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Idle State"]
        #[must_use]
        #[inline(always)]
        pub const fn idles(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 3usize + ([0usize, 16usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Idle State"]
        #[inline(always)]
        pub const fn set_idles(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 3usize + ([0usize, 16usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Fault state"]
        #[must_use]
        #[inline(always)]
        pub const fn fault(&self, n: usize) -> super::vals::Fault {
            assert!(n < 2usize);
            let offs = 4usize + ([0usize, 16usize][n] as usize);
            let val = (self.0 >> offs) & 0x03;
            super::vals::Fault::from_bits(val as u8)
        }
        #[doc = "Output X Fault state"]
        #[inline(always)]
        pub const fn set_fault(&mut self, n: usize, val: super::vals::Fault) {
            assert!(n < 2usize);
            let offs = 4usize + ([0usize, 16usize][n] as usize);
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
        #[doc = "Output X Chopper enable"]
        #[must_use]
        #[inline(always)]
        pub const fn chp(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 6usize + ([0usize, 16usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Chopper enable"]
        #[inline(always)]
        pub const fn set_chp(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 6usize + ([0usize, 16usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Output X Deadtime upon burst mode Idle entry"]
        #[must_use]
        #[inline(always)]
        pub const fn didl(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 7usize + ([0usize, 16usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output X Deadtime upon burst mode Idle entry"]
        #[inline(always)]
        pub const fn set_didl(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 7usize + ([0usize, 16usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Deadtime enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dten(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Deadtime enable"]
        #[inline(always)]
        pub const fn set_dten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Delayed Protection Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dlyprten(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Delayed Protection Enable"]
        #[inline(always)]
        pub const fn set_dlyprten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Delayed Protection"]
        #[must_use]
        #[inline(always)]
        pub const fn dlyprt(&self) -> super::vals::Dlyprt {
            let val = (self.0 >> 10usize) & 0x07;
            super::vals::Dlyprt::from_bits(val as u8)
        }
        #[doc = "Delayed Protection"]
        #[inline(always)]
        pub const fn set_dlyprt(&mut self, val: super::vals::Dlyprt) {
            self.0 = (self.0 & !(0x07 << 10usize)) | (((val.to_bits() as u32) & 0x07) << 10usize);
        }
        #[doc = "Balanced Idle Automatic Resume."]
        #[must_use]
        #[inline(always)]
        pub const fn biar(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Balanced Idle Automatic Resume."]
        #[inline(always)]
        pub const fn set_biar(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for Timxoutr {
        #[inline(always)]
        fn default() -> Timxoutr {
            Timxoutr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxoutr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxoutr")
                .field("pol[0]", &self.pol(0usize))
                .field("pol[1]", &self.pol(1usize))
                .field("idlem[0]", &self.idlem(0usize))
                .field("idlem[1]", &self.idlem(1usize))
                .field("idles[0]", &self.idles(0usize))
                .field("idles[1]", &self.idles(1usize))
                .field("fault[0]", &self.fault(0usize))
                .field("fault[1]", &self.fault(1usize))
                .field("chp[0]", &self.chp(0usize))
                .field("chp[1]", &self.chp(1usize))
                .field("didl[0]", &self.didl(0usize))
                .field("didl[1]", &self.didl(1usize))
                .field("dten", &self.dten())
                .field("dlyprten", &self.dlyprten())
                .field("dlyprt", &self.dlyprt())
                .field("biar", &self.biar())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxoutr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxoutr {{ pol[0]: {:?}, pol[1]: {:?}, idlem[0]: {=bool:?}, idlem[1]: {=bool:?}, idles[0]: {=bool:?}, idles[1]: {=bool:?}, fault[0]: {:?}, fault[1]: {:?}, chp[0]: {=bool:?}, chp[1]: {=bool:?}, didl[0]: {=bool:?}, didl[1]: {=bool:?}, dten: {=bool:?}, dlyprten: {=bool:?}, dlyprt: {:?}, biar: {=bool:?} }}",
                self.pol(0usize),
                self.pol(1usize),
                self.idlem(0usize),
                self.idlem(1usize),
                self.idles(0usize),
                self.idles(1usize),
                self.fault(0usize),
                self.fault(1usize),
                self.chp(0usize),
                self.chp(1usize),
                self.didl(0usize),
                self.didl(1usize),
                self.dten(),
                self.dlyprten(),
                self.dlyprt(),
                self.biar()
            )
        }
    }
    #[doc = "Timerx Period Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxper(pub u32);
    impl Timxper {
        #[doc = "Timer X Period value"]
        #[must_use]
        #[inline(always)]
        pub const fn per(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Timer X Period value"]
        #[inline(always)]
        pub const fn set_per(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Timxper {
        #[inline(always)]
        fn default() -> Timxper {
            Timxper(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxper {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxper").field("per", &self.per()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxper {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Timxper {{ per: {=u16:?} }}", self.per())
        }
    }
    #[doc = "Timer X Repetition Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxrep(pub u32);
    impl Timxrep {
        #[doc = "Timer X Repetition counter value"]
        #[must_use]
        #[inline(always)]
        pub const fn rep(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Timer X Repetition counter value"]
        #[inline(always)]
        pub const fn set_rep(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Timxrep {
        #[inline(always)]
        fn default() -> Timxrep {
            Timxrep(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxrep {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxrep").field("rep", &self.rep()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxrep {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Timxrep {{ rep: {=u8:?} }}", self.rep())
        }
    }
    #[doc = "Timerx Reset Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxrst(pub u32);
    impl Timxrst {
        #[doc = "Timer X compare 1 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tcmp1(&self, n: usize) -> bool {
            assert!(n < 5usize);
            let offs = 0usize + ([19usize, 22usize, 25usize, 28usize, 0usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X compare 1 event"]
        #[inline(always)]
        pub const fn set_tcmp1(&mut self, n: usize, val: bool) {
            assert!(n < 5usize);
            let offs = 0usize + ([19usize, 22usize, 25usize, 28usize, 0usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer X Update reset"]
        #[must_use]
        #[inline(always)]
        pub const fn updt(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Timer X Update reset"]
        #[inline(always)]
        pub const fn set_updt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Timer X compare 2 (index 0) / compare 4 (index 1) reset"]
        #[must_use]
        #[inline(always)]
        pub const fn cmp(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 2usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X compare 2 (index 0) / compare 4 (index 1) reset"]
        #[inline(always)]
        pub const fn set_cmp(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 2usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Master timer Period"]
        #[must_use]
        #[inline(always)]
        pub const fn mstper(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Master timer Period"]
        #[inline(always)]
        pub const fn set_mstper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Master compare X"]
        #[must_use]
        #[inline(always)]
        pub const fn mstcmp(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 5usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Master compare X"]
        #[inline(always)]
        pub const fn set_mstcmp(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 5usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "External Event X"]
        #[must_use]
        #[inline(always)]
        pub const fn extevnt(&self, n: usize) -> bool {
            assert!(n < 10usize);
            let offs = 9usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X"]
        #[inline(always)]
        pub const fn set_extevnt(&mut self, n: usize, val: bool) {
            assert!(n < 10usize);
            let offs = 9usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer X compare 2 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tcmp2(&self, n: usize) -> bool {
            assert!(n < 5usize);
            let offs = 20usize + ([0usize, 3usize, 6usize, 9usize, 11usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X compare 2 event"]
        #[inline(always)]
        pub const fn set_tcmp2(&mut self, n: usize, val: bool) {
            assert!(n < 5usize);
            let offs = 20usize + ([0usize, 3usize, 6usize, 9usize, 11usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer X compare 4 event"]
        #[must_use]
        #[inline(always)]
        pub const fn tcmp4(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 21usize + ([0usize, 3usize, 6usize, 9usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X compare 4 event"]
        #[inline(always)]
        pub const fn set_tcmp4(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 21usize + ([0usize, 3usize, 6usize, 9usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Timxrst {
        #[inline(always)]
        fn default() -> Timxrst {
            Timxrst(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxrst {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxrst")
                .field("tcmp1[0]", &self.tcmp1(0usize))
                .field("tcmp1[1]", &self.tcmp1(1usize))
                .field("tcmp1[2]", &self.tcmp1(2usize))
                .field("tcmp1[3]", &self.tcmp1(3usize))
                .field("tcmp1[4]", &self.tcmp1(4usize))
                .field("updt", &self.updt())
                .field("cmp[0]", &self.cmp(0usize))
                .field("cmp[1]", &self.cmp(1usize))
                .field("mstper", &self.mstper())
                .field("mstcmp[0]", &self.mstcmp(0usize))
                .field("mstcmp[1]", &self.mstcmp(1usize))
                .field("mstcmp[2]", &self.mstcmp(2usize))
                .field("mstcmp[3]", &self.mstcmp(3usize))
                .field("extevnt[0]", &self.extevnt(0usize))
                .field("extevnt[1]", &self.extevnt(1usize))
                .field("extevnt[2]", &self.extevnt(2usize))
                .field("extevnt[3]", &self.extevnt(3usize))
                .field("extevnt[4]", &self.extevnt(4usize))
                .field("extevnt[5]", &self.extevnt(5usize))
                .field("extevnt[6]", &self.extevnt(6usize))
                .field("extevnt[7]", &self.extevnt(7usize))
                .field("extevnt[8]", &self.extevnt(8usize))
                .field("extevnt[9]", &self.extevnt(9usize))
                .field("tcmp2[0]", &self.tcmp2(0usize))
                .field("tcmp2[1]", &self.tcmp2(1usize))
                .field("tcmp2[2]", &self.tcmp2(2usize))
                .field("tcmp2[3]", &self.tcmp2(3usize))
                .field("tcmp2[4]", &self.tcmp2(4usize))
                .field("tcmp4[0]", &self.tcmp4(0usize))
                .field("tcmp4[1]", &self.tcmp4(1usize))
                .field("tcmp4[2]", &self.tcmp4(2usize))
                .field("tcmp4[3]", &self.tcmp4(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxrst {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxrst {{ tcmp1[0]: {=bool:?}, tcmp1[1]: {=bool:?}, tcmp1[2]: {=bool:?}, tcmp1[3]: {=bool:?}, tcmp1[4]: {=bool:?}, updt: {=bool:?}, cmp[0]: {=bool:?}, cmp[1]: {=bool:?}, mstper: {=bool:?}, mstcmp[0]: {=bool:?}, mstcmp[1]: {=bool:?}, mstcmp[2]: {=bool:?}, mstcmp[3]: {=bool:?}, extevnt[0]: {=bool:?}, extevnt[1]: {=bool:?}, extevnt[2]: {=bool:?}, extevnt[3]: {=bool:?}, extevnt[4]: {=bool:?}, extevnt[5]: {=bool:?}, extevnt[6]: {=bool:?}, extevnt[7]: {=bool:?}, extevnt[8]: {=bool:?}, extevnt[9]: {=bool:?}, tcmp2[0]: {=bool:?}, tcmp2[1]: {=bool:?}, tcmp2[2]: {=bool:?}, tcmp2[3]: {=bool:?}, tcmp2[4]: {=bool:?}, tcmp4[0]: {=bool:?}, tcmp4[1]: {=bool:?}, tcmp4[2]: {=bool:?}, tcmp4[3]: {=bool:?} }}",
                self.tcmp1(0usize),
                self.tcmp1(1usize),
                self.tcmp1(2usize),
                self.tcmp1(3usize),
                self.tcmp1(4usize),
                self.updt(),
                self.cmp(0usize),
                self.cmp(1usize),
                self.mstper(),
                self.mstcmp(0usize),
                self.mstcmp(1usize),
                self.mstcmp(2usize),
                self.mstcmp(3usize),
                self.extevnt(0usize),
                self.extevnt(1usize),
                self.extevnt(2usize),
                self.extevnt(3usize),
                self.extevnt(4usize),
                self.extevnt(5usize),
                self.extevnt(6usize),
                self.extevnt(7usize),
                self.extevnt(8usize),
                self.extevnt(9usize),
                self.tcmp2(0usize),
                self.tcmp2(1usize),
                self.tcmp2(2usize),
                self.tcmp2(3usize),
                self.tcmp2(4usize),
                self.tcmp4(0usize),
                self.tcmp4(1usize),
                self.tcmp4(2usize),
                self.tcmp4(3usize)
            )
        }
    }
    #[doc = "Timerx OutputX Set/Reset Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timxsetr(pub u32);
    impl Timxsetr {
        #[doc = "Software trigger"]
        #[must_use]
        #[inline(always)]
        pub const fn st(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Software trigger"]
        #[inline(always)]
        pub const fn set_st(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Timer X resynchronization"]
        #[must_use]
        #[inline(always)]
        pub const fn resync(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Timer X resynchronization"]
        #[inline(always)]
        pub const fn set_resync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Timer X Period"]
        #[must_use]
        #[inline(always)]
        pub const fn per(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Timer X Period"]
        #[inline(always)]
        pub const fn set_per(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timer X compare X"]
        #[must_use]
        #[inline(always)]
        pub const fn cmp(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 3usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer X compare X"]
        #[inline(always)]
        pub const fn set_cmp(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 3usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Master Period"]
        #[must_use]
        #[inline(always)]
        pub const fn mstper(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Master Period"]
        #[inline(always)]
        pub const fn set_mstper(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Master Compare X"]
        #[must_use]
        #[inline(always)]
        pub const fn mstcmp(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Master Compare X"]
        #[inline(always)]
        pub const fn set_mstcmp(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer Event X"]
        #[must_use]
        #[inline(always)]
        pub const fn timevnt(&self, n: usize) -> bool {
            assert!(n < 9usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer Event X"]
        #[inline(always)]
        pub const fn set_timevnt(&mut self, n: usize, val: bool) {
            assert!(n < 9usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "External Event X"]
        #[must_use]
        #[inline(always)]
        pub const fn extevnt(&self, n: usize) -> bool {
            assert!(n < 10usize);
            let offs = 21usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "External Event X"]
        #[inline(always)]
        pub const fn set_extevnt(&mut self, n: usize, val: bool) {
            assert!(n < 10usize);
            let offs = 21usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Registers update (transfer preload to active)"]
        #[must_use]
        #[inline(always)]
        pub const fn update(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Registers update (transfer preload to active)"]
        #[inline(always)]
        pub const fn set_update(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Timxsetr {
        #[inline(always)]
        fn default() -> Timxsetr {
            Timxsetr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timxsetr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timxsetr")
                .field("st", &self.st())
                .field("resync", &self.resync())
                .field("per", &self.per())
                .field("cmp[0]", &self.cmp(0usize))
                .field("cmp[1]", &self.cmp(1usize))
                .field("cmp[2]", &self.cmp(2usize))
                .field("cmp[3]", &self.cmp(3usize))
                .field("mstper", &self.mstper())
                .field("mstcmp[0]", &self.mstcmp(0usize))
                .field("mstcmp[1]", &self.mstcmp(1usize))
                .field("mstcmp[2]", &self.mstcmp(2usize))
                .field("mstcmp[3]", &self.mstcmp(3usize))
                .field("timevnt[0]", &self.timevnt(0usize))
                .field("timevnt[1]", &self.timevnt(1usize))
                .field("timevnt[2]", &self.timevnt(2usize))
                .field("timevnt[3]", &self.timevnt(3usize))
                .field("timevnt[4]", &self.timevnt(4usize))
                .field("timevnt[5]", &self.timevnt(5usize))
                .field("timevnt[6]", &self.timevnt(6usize))
                .field("timevnt[7]", &self.timevnt(7usize))
                .field("timevnt[8]", &self.timevnt(8usize))
                .field("extevnt[0]", &self.extevnt(0usize))
                .field("extevnt[1]", &self.extevnt(1usize))
                .field("extevnt[2]", &self.extevnt(2usize))
                .field("extevnt[3]", &self.extevnt(3usize))
                .field("extevnt[4]", &self.extevnt(4usize))
                .field("extevnt[5]", &self.extevnt(5usize))
                .field("extevnt[6]", &self.extevnt(6usize))
                .field("extevnt[7]", &self.extevnt(7usize))
                .field("extevnt[8]", &self.extevnt(8usize))
                .field("extevnt[9]", &self.extevnt(9usize))
                .field("update", &self.update())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timxsetr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timxsetr {{ st: {=bool:?}, resync: {=bool:?}, per: {=bool:?}, cmp[0]: {=bool:?}, cmp[1]: {=bool:?}, cmp[2]: {=bool:?}, cmp[3]: {=bool:?}, mstper: {=bool:?}, mstcmp[0]: {=bool:?}, mstcmp[1]: {=bool:?}, mstcmp[2]: {=bool:?}, mstcmp[3]: {=bool:?}, timevnt[0]: {=bool:?}, timevnt[1]: {=bool:?}, timevnt[2]: {=bool:?}, timevnt[3]: {=bool:?}, timevnt[4]: {=bool:?}, timevnt[5]: {=bool:?}, timevnt[6]: {=bool:?}, timevnt[7]: {=bool:?}, timevnt[8]: {=bool:?}, extevnt[0]: {=bool:?}, extevnt[1]: {=bool:?}, extevnt[2]: {=bool:?}, extevnt[3]: {=bool:?}, extevnt[4]: {=bool:?}, extevnt[5]: {=bool:?}, extevnt[6]: {=bool:?}, extevnt[7]: {=bool:?}, extevnt[8]: {=bool:?}, extevnt[9]: {=bool:?}, update: {=bool:?} }}",
                self.st(),
                self.resync(),
                self.per(),
                self.cmp(0usize),
                self.cmp(1usize),
                self.cmp(2usize),
                self.cmp(3usize),
                self.mstper(),
                self.mstcmp(0usize),
                self.mstcmp(1usize),
                self.mstcmp(2usize),
                self.mstcmp(3usize),
                self.timevnt(0usize),
                self.timevnt(1usize),
                self.timevnt(2usize),
                self.timevnt(3usize),
                self.timevnt(4usize),
                self.timevnt(5usize),
                self.timevnt(6usize),
                self.timevnt(7usize),
                self.timevnt(8usize),
                self.extevnt(0usize),
                self.extevnt(1usize),
                self.extevnt(2usize),
                self.extevnt(3usize),
                self.extevnt(4usize),
                self.extevnt(5usize),
                self.extevnt(6usize),
                self.extevnt(7usize),
                self.extevnt(8usize),
                self.extevnt(9usize),
                self.update()
            )
        }
    }
}
pub mod vals {
    #[doc = "ADC trigger update source"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Adusrc {
        #[doc = "Master timer"]
        Master = 0x0,
        #[doc = "Timer A"]
        TimerA = 0x01,
        #[doc = "Timer B"]
        TimerB = 0x02,
        #[doc = "Timer C"]
        TimerC = 0x03,
        #[doc = "Timer D"]
        TimerD = 0x04,
        #[doc = "Timer E"]
        TimerE = 0x05,
        #[doc = "Timer F"]
        TimerF = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Adusrc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Adusrc {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Adusrc {
        #[inline(always)]
        fn from(val: u8) -> Adusrc {
            Adusrc::from_bits(val)
        }
    }
    impl From<Adusrc> for u8 {
        #[inline(always)]
        fn from(val: Adusrc) -> u8 {
            Adusrc::to_bits(val)
        }
    }
    #[doc = "Burst mode clock source"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bmclk {
        #[doc = "Master timer counter reset/roll-over"]
        Master = 0x0,
        #[doc = "Timer A counter reset/roll-over"]
        TimerA = 0x01,
        #[doc = "Timer B counter reset/roll-over"]
        TimerB = 0x02,
        #[doc = "Timer C counter reset/roll-over"]
        TimerC = 0x03,
        #[doc = "Timer D counter reset/roll-over"]
        TimerD = 0x04,
        #[doc = "Timer E counter reset/roll-over"]
        TimerE = 0x05,
        #[doc = "On-chip event 1 (hrtim_bm_ck1), acting as a burst mode counter clock"]
        OnChipEvent1 = 0x06,
        #[doc = "On-chip event 2 (hrtim_bm_ck2), acting as a burst mode counter clock"]
        OnChipEvent2 = 0x07,
        #[doc = "On-chip event 3 (hrtim_bm_ck3), acting as a burst mode counter clock"]
        OnChipEvent3 = 0x08,
        #[doc = "On-chip event 4 (hrtim_bm_ck4), acting as a burst mode counter clock"]
        OnChipEvent4 = 0x09,
        #[doc = "Prescaled f_HRTIM clock (as per BMPRSC setting)"]
        Prescaled = 0x0a,
        #[doc = "Timer F counter reset/roll-over"]
        TimerF = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Bmclk {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bmclk {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bmclk {
        #[inline(always)]
        fn from(val: u8) -> Bmclk {
            Bmclk::from_bits(val)
        }
    }
    impl From<Bmclk> for u8 {
        #[inline(always)]
        fn from(val: Bmclk) -> u8 {
            Bmclk::to_bits(val)
        }
    }
    #[doc = "Burst mode prescaler"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bmprsc {
        #[doc = "Clock not divided"]
        Div1 = 0x0,
        #[doc = "Division by 2"]
        Div2 = 0x01,
        #[doc = "Division by 4"]
        Div4 = 0x02,
        #[doc = "Division by 8"]
        Div8 = 0x03,
        #[doc = "Division by 16"]
        Div16 = 0x04,
        #[doc = "Division by 32"]
        Div32 = 0x05,
        #[doc = "Division by 64"]
        Div64 = 0x06,
        #[doc = "Division by 128"]
        Div128 = 0x07,
        #[doc = "Division by 256"]
        Div256 = 0x08,
        #[doc = "Division by 512"]
        Div512 = 0x09,
        #[doc = "Division by 1024"]
        Div1024 = 0x0a,
        #[doc = "Division by 2048"]
        Div2048 = 0x0b,
        #[doc = "Division by 4096"]
        Div4096 = 0x0c,
        #[doc = "Division by 8192"]
        Div8192 = 0x0d,
        #[doc = "Division by 16384"]
        Div16384 = 0x0e,
        #[doc = "Division by 32768"]
        Div32768 = 0x0f,
    }
    impl Bmprsc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bmprsc {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bmprsc {
        #[inline(always)]
        fn from(val: u8) -> Bmprsc {
            Bmprsc::from_bits(val)
        }
    }
    impl From<Bmprsc> for u8 {
        #[inline(always)]
        fn from(val: Bmprsc) -> u8 {
            Bmprsc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Brstdma {
        #[doc = "Update done independently from the DMA burst transfer completion"]
        Independent = 0x0,
        #[doc = "Update done when the DMA burst transfer is completed"]
        Completion = 0x01,
        #[doc = "Update done on master timer roll-over following a DMA burst transfer completion"]
        Rollover = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Brstdma {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Brstdma {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Brstdma {
        #[inline(always)]
        fn from(val: u8) -> Brstdma {
            Brstdma::from_bits(val)
        }
    }
    impl From<Brstdma> for u8 {
        #[inline(always)]
        fn from(val: Brstdma) -> u8 {
            Brstdma::to_bits(val)
        }
    }
    #[doc = "DLL calibration rate"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Calrte {
        #[doc = "1048576 * t_HRTIM"]
        Cycles1048576 = 0x0,
        #[doc = "131072 * t_HRTIM"]
        Cycles131072 = 0x01,
        #[doc = "16384 * t_HRTIM"]
        Cycles16384 = 0x02,
        #[doc = "2048 * t_HRTIM"]
        Cycles2048 = 0x03,
    }
    impl Calrte {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Calrte {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Calrte {
        #[inline(always)]
        fn from(val: u8) -> Calrte {
            Calrte::from_bits(val)
        }
    }
    impl From<Calrte> for u8 {
        #[inline(always)]
        fn from(val: Calrte) -> u8 {
            Calrte::to_bits(val)
        }
    }
    #[doc = "Crossbar override force mode"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cofm {
        #[doc = "Delayed 1 fault"]
        Delayed1fault = 0x0,
        #[doc = "Delayed 2 fault"]
        Delayed2fault = 0x01,
        #[doc = "Output forced to inactive level"]
        ForceInactive = 0x02,
        #[doc = "Output forced to active level"]
        ForceActive = 0x03,
        #[doc = "Output forced on events, as defined with EEVxFRCy bits"]
        ForceOnEvents = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Cofm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cofm {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cofm {
        #[inline(always)]
        fn from(val: u8) -> Cofm {
            Cofm::from_bits(val)
        }
    }
    impl From<Cofm> for u8 {
        #[inline(always)]
        fn from(val: Cofm) -> u8 {
            Cofm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cppstat {
        #[doc = "Signal applied on output 1 and output 2 forced inactive"]
        Output1active = 0x0,
        #[doc = "Signal applied on output 2 and output 1 forced inactive"]
        Output2active = 0x01,
    }
    impl Cppstat {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cppstat {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cppstat {
        #[inline(always)]
        fn from(val: u8) -> Cppstat {
            Cppstat::from_bits(val)
        }
    }
    impl From<Cppstat> for u8 {
        #[inline(always)]
        fn from(val: Cppstat) -> u8 {
            Cppstat::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dacsync {
        #[doc = "No DAC trigger generated"]
        Disabled = 0x0,
        #[doc = "Trigger generated on DACSync1"]
        DacSync1 = 0x01,
        #[doc = "Trigger generated on DACSync2"]
        DacSync2 = 0x02,
        #[doc = "Trigger generated on DACSync3"]
        DacSync3 = 0x03,
    }
    impl Dacsync {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dacsync {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dacsync {
        #[inline(always)]
        fn from(val: u8) -> Dacsync {
            Dacsync::from_bits(val)
        }
    }
    impl From<Dacsync> for u8 {
        #[inline(always)]
        fn from(val: Dacsync) -> u8 {
            Dacsync::to_bits(val)
        }
    }
    #[doc = "DMA burst source selection"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dbss {
        _RESERVED_0 = 0x0,
        #[doc = "Master timer"]
        Master = 0x01,
        #[doc = "Timer A"]
        TimerA = 0x02,
        #[doc = "Timer B"]
        TimerB = 0x03,
        #[doc = "Timer C"]
        TimerC = 0x04,
        #[doc = "Timer D"]
        TimerD = 0x05,
        #[doc = "Timer E"]
        TimerE = 0x06,
        #[doc = "Timer F"]
        TimerF = 0x07,
    }
    impl Dbss {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dbss {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dbss {
        #[inline(always)]
        fn from(val: u8) -> Dbss {
            Dbss::from_bits(val)
        }
    }
    impl From<Dbss> for u8 {
        #[inline(always)]
        fn from(val: Dbss) -> u8 {
            Dbss::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Delcmp {
        #[doc = "CMP register is always active (standard compare mode)"]
        Standard = 0x0,
        #[doc = "Compare value recomputed and active following a capture event (capture 1 for DELCMP2, capture 2 for DELCMP4)"]
        CaptureX = 0x01,
        #[doc = "Compare value recomputed and active following a capture event, or after compare 1 match (timeout)"]
        CaptureXCompare1 = 0x02,
        #[doc = "Compare value recomputed and active following a capture event, or after compare 3 match (timeout)"]
        CaptureXCompare3 = 0x03,
    }
    impl Delcmp {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Delcmp {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Delcmp {
        #[inline(always)]
        fn from(val: u8) -> Delcmp {
            Delcmp::from_bits(val)
        }
    }
    impl From<Delcmp> for u8 {
        #[inline(always)]
        fn from(val: Delcmp) -> u8 {
            Delcmp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dlyprt {
        #[doc = "Output 1 delayed idle on external event H"]
        Output1Eev1st = 0x0,
        #[doc = "Output 2 delayed idle on external event H"]
        Output2Eev1st = 0x01,
        #[doc = "Output 1 and 2 delayed idle on external event H"]
        Output1and2Eev1st = 0x02,
        #[doc = "Balanced idle on external event H"]
        BalancedEev1st = 0x03,
        #[doc = "Output 1 delayed idle on external event I"]
        Output1Eev2nd = 0x04,
        #[doc = "Output 2 delayed idle on external event I"]
        Output2Eev2nd = 0x05,
        #[doc = "Output 1 and 2 delayed idle on external event I"]
        Output1and2Eev2nd = 0x06,
        #[doc = "Balanced idle on external event I"]
        BalancedEev2nd = 0x07,
    }
    impl Dlyprt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dlyprt {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dlyprt {
        #[inline(always)]
        fn from(val: u8) -> Dlyprt {
            Dlyprt::from_bits(val)
        }
    }
    impl From<Dlyprt> for u8 {
        #[inline(always)]
        fn from(val: Dlyprt) -> u8 {
            Dlyprt::to_bits(val)
        }
    }
    #[doc = "Deadtime mode"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dtm {
        #[doc = "Deadtime complementary mode"]
        Complementary = 0x0,
        #[doc = "Deadtime insertion mode"]
        Insertion = 0x01,
        #[doc = "Deadtime insertion and disarm mode"]
        InsertionDisarm = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Dtm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dtm {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dtm {
        #[inline(always)]
        fn from(val: u8) -> Dtm {
            Dtm::from_bits(val)
        }
    }
    impl From<Dtm> for u8 {
        #[inline(always)]
        fn from(val: Dtm) -> u8 {
            Dtm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Eefltr {
        #[doc = "No filtering"]
        Disabled = 0x0,
        #[doc = "Blanking from counter reset/roll-over to Compare 1"]
        BlankResetToCompare1 = 0x01,
        #[doc = "Blanking from counter reset/roll-over to Compare 2"]
        BlankResetToCompare2 = 0x02,
        #[doc = "Blanking from counter reset/roll-over to Compare 3"]
        BlankResetToCompare3 = 0x03,
        #[doc = "Blanking from counter reset/roll-over to Compare 4"]
        BlankResetToCompare4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        #[doc = "Windowing from counter reset/roll-over to compare 2"]
        WindowResetToCompare2 = 0x0d,
        #[doc = "Windowing from counter reset/roll-over to compare 3"]
        WindowResetToCompare3 = 0x0e,
        #[doc = "Windowing from another timing unit: TIMWIN source"]
        WindowTimwin = 0x0f,
        #[doc = "Blanking from compare 1 to counter reset/roll-over"]
        BlankCompare1toReset = 0x10,
        #[doc = "Blanking from compare 2 to counter reset/roll-over"]
        BlankCompare2toReset = 0x11,
        #[doc = "Blanking from compare 1 to compare 2"]
        BlankCompare1toCompare2 = 0x12,
        #[doc = "Blanking from compare 3 to compare 4"]
        BlankCompare3toCompare4 = 0x13,
        #[doc = "Windowing from compare 1 to counter reset/roll-over"]
        WindowCompare1toReset = 0x14,
        #[doc = "Windowing from compare 2 to counter reset/roll-over"]
        WindowCompare2toReset = 0x15,
        #[doc = "Windowing from compare 1 to compare 2"]
        WindowCompare1toCompare2 = 0x16,
        #[doc = "Windowing from compare 3 to compare 4"]
        WindowCompare3toCompare4 = 0x17,
        #[doc = "Windowing from another timing unit: TIMWIN2 source"]
        WindowTimwin2 = 0x18,
        #[doc = "Windowing from another timing unit: TIMWIN3 source"]
        WindowTimwin3 = 0x19,
        #[doc = "Blanking from period event to compare 1"]
        BlankPeriodToCompare1 = 0x1a,
        #[doc = "Blanking from period event to compare 2"]
        BlankPeriodToCompare2 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
    }
    impl Eefltr {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Eefltr {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Eefltr {
        #[inline(always)]
        fn from(val: u8) -> Eefltr {
            Eefltr::from_bits(val)
        }
    }
    impl From<Eefltr> for u8 {
        #[inline(always)]
        fn from(val: Eefltr) -> u8 {
            Eefltr::to_bits(val)
        }
    }
    #[doc = "External event sensitivity"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Eesns {
        #[doc = "On active level defined by EExPOL bit"]
        Level = 0x0,
        #[doc = "Rising edge, whatever EExPOL bit value"]
        RisingEdge = 0x01,
        #[doc = "Falling edge, whatever EExPOL bit value"]
        FallingEdge = 0x02,
        #[doc = "Both edges, whatever EExPOL bit value"]
        BothEdges = 0x03,
    }
    impl Eesns {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Eesns {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Eesns {
        #[inline(always)]
        fn from(val: u8) -> Eesns {
            Eesns::from_bits(val)
        }
    }
    impl From<Eesns> for u8 {
        #[inline(always)]
        fn from(val: Eesns) -> u8 {
            Eesns::to_bits(val)
        }
    }
    #[doc = "External event selection (EEVx = timer external event, EEVn = input external event)"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Eevsel {
        #[doc = "Primary input event (EEVA: EEV1, EEVB: EEV2, ...)"]
        Primary = 0x0,
        #[doc = "Alternate input event (EEVA: EEV11, ...)"]
        Alternate = 0x01,
        #[doc = "Primary input event AND next primary input event (EEVA: EEV1 AND EEV2, ...)"]
        AndNext = 0x02,
        #[doc = "Primary input event AND alternate input event (EEVA: EEV1 AND EEV11, ...)"]
        AndAlternate = 0x03,
    }
    impl Eevsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Eevsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Eevsel {
        #[inline(always)]
        fn from(val: u8) -> Eevsel {
            Eevsel::from_bits(val)
        }
    }
    impl From<Eevsel> for u8 {
        #[inline(always)]
        fn from(val: Eevsel) -> u8 {
            Eevsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Fault {
        #[doc = "No action: the output is not affected by the fault input and stays in run mode"]
        Disabled = 0x0,
        #[doc = "Output goes to active state after a fault event"]
        SetActive = 0x01,
        #[doc = "Output goes to inactive state after a fault event"]
        SetInactive = 0x02,
        #[doc = "Output goes to high-z state after a fault event"]
        SetHighZ = 0x03,
    }
    impl Fault {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Fault {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Fault {
        #[inline(always)]
        fn from(val: u8) -> Fault {
            Fault::from_bits(val)
        }
    }
    impl From<Fault> for u8 {
        #[inline(always)]
        fn from(val: Fault) -> u8 {
            Fault::to_bits(val)
        }
    }
    #[doc = "Digital filter (external events and faults)"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Filter {
        #[doc = "Filter disabled"]
        Disabled = 0x0,
        #[doc = "f_SAMPLING = f_HRTIM, N=2"]
        FhrtimN2 = 0x01,
        #[doc = "f_SAMPLING = f_HRTIM, N=4"]
        FhrtimN4 = 0x02,
        #[doc = "f_SAMPLING = f_HRTIM, N=8"]
        FhrtimN8 = 0x03,
        #[doc = "f_SAMPLING = f_EEVS/2 (f_FLTS/2 for faults), N=6"]
        Div2n6 = 0x04,
        #[doc = "f_SAMPLING = f_EEVS/2 (f_FLTS/2 for faults), N=8"]
        Div2n8 = 0x05,
        #[doc = "f_SAMPLING = f_EEVS/4 (f_FLTS/4 for faults), N=6"]
        Div4n6 = 0x06,
        #[doc = "f_SAMPLING = f_EEVS/4 (f_FLTS/4 for faults), N=8"]
        Div4n8 = 0x07,
        #[doc = "f_SAMPLING = f_EEVS/8 (f_FLTS/8 for faults), N=6"]
        Div8n6 = 0x08,
        #[doc = "f_SAMPLING = f_EEVS/8 (f_FLTS/8 for faults), N=8"]
        Div8n8 = 0x09,
        #[doc = "f_SAMPLING = f_EEVS/16 (f_FLTS/16 for faults), N=5"]
        Div16n5 = 0x0a,
        #[doc = "f_SAMPLING = f_EEVS/16 (f_FLTS/16 for faults), N=6"]
        Div16n6 = 0x0b,
        #[doc = "f_SAMPLING = f_EEVS/16 (f_FLTS/16 for faults), N=8"]
        Div16n8 = 0x0c,
        #[doc = "f_SAMPLING = f_EEVS/32 (f_FLTS/32 for faults), N=5"]
        Div32n5 = 0x0d,
        #[doc = "f_SAMPLING = f_EEVS/32 (f_FLTS/32 for faults), N=6"]
        Div32n6 = 0x0e,
        #[doc = "f_SAMPLING = f_EEVS/32 (f_FLTS/32 for faults), N=8"]
        Div32n8 = 0x0f,
    }
    impl Filter {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Filter {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Filter {
        #[inline(always)]
        fn from(val: u8) -> Filter {
            Filter::from_bits(val)
        }
    }
    impl From<Filter> for u8 {
        #[inline(always)]
        fn from(val: Filter) -> u8 {
            Filter::to_bits(val)
        }
    }
    #[doc = "Interleaved mode"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Intlvd {
        #[doc = "Interleaved mode disabled"]
        Disabled = 0x0,
        #[doc = "Triple interleaved mode"]
        Triple = 0x01,
        #[doc = "Quad interleaved mode"]
        Quad = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Intlvd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Intlvd {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Intlvd {
        #[inline(always)]
        fn from(val: u8) -> Intlvd {
            Intlvd::from_bits(val)
        }
    }
    impl From<Intlvd> for u8 {
        #[inline(always)]
        fn from(val: Intlvd) -> u8 {
            Intlvd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ippstat {
        #[doc = "Protection occurred when the output 1 was active and output 2 forced inactive"]
        Output1active = 0x0,
        #[doc = "Protection occurred when the output 2 was active and output 1 forced inactive"]
        Output2active = 0x01,
    }
    impl Ippstat {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ippstat {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ippstat {
        #[inline(always)]
        fn from(val: u8) -> Ippstat {
            Ippstat::from_bits(val)
        }
    }
    impl From<Ippstat> for u8 {
        #[inline(always)]
        fn from(val: Ippstat) -> u8 {
            Ippstat::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pol {
        #[doc = "Positive polarity (output active high)"]
        ActiveHigh = 0x0,
        #[doc = "Negative polarity (output active low)"]
        ActiveLow = 0x01,
    }
    impl Pol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pol {
            unsafe { core::mem::transmute(val & 0x01) }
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
    #[doc = "Roll-over mode (up-down counting mode)"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Rom {
        #[doc = "Event generated when the counter is equal to 0 or to the period value"]
        ZeroOrPeriod = 0x0,
        #[doc = "Event generated when the counter is equal to 0"]
        Zero = 0x01,
        #[doc = "Event generated when the counter is equal to the period value"]
        Period = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Rom {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Rom {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Rom {
        #[inline(always)]
        fn from(val: u8) -> Rom {
            Rom::from_bits(val)
        }
    }
    impl From<Rom> for u8 {
        #[inline(always)]
        fn from(val: Rom) -> u8 {
            Rom::to_bits(val)
        }
    }
    #[doc = "Sampling clock division"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Samplingdiv {
        #[doc = "f_SAMPLING = f_HRTIM"]
        Div1 = 0x0,
        #[doc = "f_SAMPLING = f_HRTIM / 2"]
        Div2 = 0x01,
        #[doc = "f_SAMPLING = f_HRTIM / 4"]
        Div4 = 0x02,
        #[doc = "f_SAMPLING = f_HRTIM / 8"]
        Div8 = 0x03,
    }
    impl Samplingdiv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Samplingdiv {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Samplingdiv {
        #[inline(always)]
        fn from(val: u8) -> Samplingdiv {
            Samplingdiv::from_bits(val)
        }
    }
    impl From<Samplingdiv> for u8 {
        #[inline(always)]
        fn from(val: Samplingdiv) -> u8 {
            Samplingdiv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sdt {
        #[doc = "Positive deadtime (both outputs inactive during deadtime)"]
        Positive = 0x0,
        #[doc = "Negative deadtime (both outputs active during deadtime)"]
        Negative = 0x01,
    }
    impl Sdt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sdt {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sdt {
        #[inline(always)]
        fn from(val: u8) -> Sdt {
            Sdt::from_bits(val)
        }
    }
    impl From<Sdt> for u8 {
        #[inline(always)]
        fn from(val: Sdt) -> u8 {
            Sdt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Syncin {
        #[doc = "Disabled. HRTIM is not synchronized and runs in standalone mode"]
        Disabled = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "Internal event: the HRTIM is synchronized with the on-chip timer"]
        Internal = 0x02,
        #[doc = "External event: a positive pulse on HRTIM_SCIN input triggers the HRTIM"]
        External = 0x03,
    }
    impl Syncin {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Syncin {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Syncin {
        #[inline(always)]
        fn from(val: u8) -> Syncin {
            Syncin::from_bits(val)
        }
    }
    impl From<Syncin> for u8 {
        #[inline(always)]
        fn from(val: Syncin) -> u8 {
            Syncin::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Syncout {
        #[doc = "Disabled"]
        Disabled = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "Positive pulse on SCOUT output (16x f_HRTIM clock cycles)"]
        PositivePulse = 0x02,
        #[doc = "Negative pulse on SCOUT output (16x f_HRTIM clock cycles)"]
        NegativePulse = 0x03,
    }
    impl Syncout {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Syncout {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Syncout {
        #[inline(always)]
        fn from(val: u8) -> Syncout {
            Syncout::from_bits(val)
        }
    }
    impl From<Syncout> for u8 {
        #[inline(always)]
        fn from(val: Syncout) -> u8 {
            Syncout::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Syncsrc {
        #[doc = "Master timer Start"]
        MasterStart = 0x0,
        #[doc = "Master timer Compare 1 event"]
        MasterCompare1 = 0x01,
        #[doc = "Timer A start/reset"]
        TimerAStart = 0x02,
        #[doc = "Timer A Compare 1 event"]
        TimerACompare1 = 0x03,
    }
    impl Syncsrc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Syncsrc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Syncsrc {
        #[inline(always)]
        fn from(val: u8) -> Syncsrc {
            Syncsrc::from_bits(val)
        }
    }
    impl From<Syncsrc> for u8 {
        #[inline(always)]
        fn from(val: Syncsrc) -> u8 {
            Syncsrc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Updgat {
        #[doc = "Update occurs independently from the DMA burst transfer"]
        Independent = 0x0,
        #[doc = "Update occurs when the DMA burst transfer is completed"]
        DmaBurst = 0x01,
        #[doc = "Update occurs on the update event following DMA burst transfer completion"]
        DmaBurstUpdate = 0x02,
        #[doc = "Update occurs on a rising edge of HRTIM update enable input 1"]
        Input1 = 0x03,
        #[doc = "Update occurs on a rising edge of HRTIM update enable input 2"]
        Input2 = 0x04,
        #[doc = "Update occurs on a rising edge of HRTIM update enable input 3"]
        Input3 = 0x05,
        #[doc = "Update occurs on the update event following a rising edge of HRTIM update enable input 1"]
        Input1Update = 0x06,
        #[doc = "Update occurs on the update event following a rising edge of HRTIM update enable input 2"]
        Input2Update = 0x07,
        #[doc = "Update occurs on the update event following a rising edge of HRTIM update enable input 3"]
        Input3Update = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Updgat {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Updgat {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Updgat {
        #[inline(always)]
        fn from(val: u8) -> Updgat {
            Updgat::from_bits(val)
        }
    }
    impl From<Updgat> for u8 {
        #[inline(always)]
        fn from(val: Updgat) -> u8 {
            Updgat::to_bits(val)
        }
    }
}
