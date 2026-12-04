#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Hardware signal processor"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hsp {
    ptr: *mut u8,
}
unsafe impl Send for Hsp {}
unsafe impl Sync for Hsp {}
impl Hsp {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "HSP control register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "HSP CPU to HSP semaphore register"]
    #[inline(always)]
    pub const fn c2hsemr(self) -> crate::common::Reg<regs::C2hsemr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "HSP CPU to HSP message data register"]
    #[inline(always)]
    pub const fn c2hmsgdr(self) -> crate::common::Reg<regs::C2hmsgdr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "HSP HSP to CPU semaphore register"]
    #[inline(always)]
    pub const fn h2csemr(self) -> crate::common::Reg<regs::H2csemr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "HSP HSP to CPU message data register"]
    #[inline(always)]
    pub const fn h2cmsgdr(self) -> crate::common::Reg<regs::H2cmsgdr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "HSP DCMD command status register"]
    #[inline(always)]
    pub const fn dcmdsr(self) -> crate::common::Reg<regs::Dcmdsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "HSP DCMD pointer status register"]
    #[inline(always)]
    pub const fn dcmdptsr(self) -> crate::common::Reg<regs::Dcmdptsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "HSP DCMD command ID register"]
    #[inline(always)]
    pub const fn dcmdidr(self) -> crate::common::Reg<regs::Dcmdidr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "HSP DCMD address pointer register"]
    #[inline(always)]
    pub const fn dcmdptr(self, n: usize) -> crate::common::Reg<regs::Dcmdptr, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize + n * 4usize) as _) }
    }
    #[doc = "HSP event enable register"]
    #[inline(always)]
    pub const fn evtenr(self) -> crate::common::Reg<regs::Evtenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "HSP event synchronization enable register"]
    #[inline(always)]
    pub const fn esyncenr(self) -> crate::common::Reg<regs::Esyncenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "HSP event synchronization source register"]
    #[inline(always)]
    pub const fn esyncsrcr(self, n: usize) -> crate::common::Reg<regs::Esyncsrcr, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize + n * 4usize) as _) }
    }
    #[doc = "HSP pending event level register"]
    #[inline(always)]
    pub const fn pevtlr(self) -> crate::common::Reg<regs::Pevtlr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "HSP interfaces enable register"]
    #[inline(always)]
    pub const fn itfenr(self) -> crate::common::Reg<regs::Itfenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa0usize) as _) }
    }
    #[doc = "HSP event source register"]
    #[inline(always)]
    pub const fn evtsrcr(self, n: usize) -> crate::common::Reg<regs::Evtsrcr, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb4usize + n * 4usize) as _) }
    }
    #[doc = "HSP BUFF configuration register"]
    #[inline(always)]
    pub const fn buffcfgr(self) -> crate::common::Reg<regs::Buffcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf4usize) as _) }
    }
    #[doc = "HSP BUFF data register"]
    #[inline(always)]
    pub const fn buffdr(self, n: usize) -> crate::common::Reg<regs::Buffdr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf8usize + n * 4usize) as _) }
    }
    #[doc = "HSP TRGIN configuration register"]
    #[inline(always)]
    pub const fn trgincfgr(self) -> crate::common::Reg<regs::Trgincfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0120usize) as _) }
    }
    #[doc = "HSP TRGO configuration register"]
    #[inline(always)]
    pub const fn trgocfgr(self) -> crate::common::Reg<regs::Trgocfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0124usize) as _) }
    }
    #[doc = "HSP CPU shared event generator register"]
    #[inline(always)]
    pub const fn csegr(self) -> crate::common::Reg<regs::Csegr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x012cusize) as _) }
    }
    #[doc = "HSP CPU dedicated event generation register"]
    #[inline(always)]
    pub const fn cdegr(self) -> crate::common::Reg<regs::Cdegr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0130usize) as _) }
    }
    #[doc = "HSP TRGIN input selection register"]
    #[inline(always)]
    pub const fn trginselr(self, n: usize) -> crate::common::Reg<regs::Trginselr, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0150usize + n * 4usize) as _) }
    }
    #[doc = "HSP break output configuration register"]
    #[inline(always)]
    pub const fn bkocfgr(self, n: usize) -> crate::common::Reg<regs::Bkocfgr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0168usize + n * 4usize) as _) }
    }
    #[doc = "HSP break input configuration register"]
    #[inline(always)]
    pub const fn bkicfgr(self) -> crate::common::Reg<regs::Bkicfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0178usize) as _) }
    }
    #[doc = "HSP firmware error register"]
    #[inline(always)]
    pub const fn fwerr(self) -> crate::common::Reg<regs::Fwerr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0188usize) as _) }
    }
    #[doc = "HSP parameter register"]
    #[inline(always)]
    pub const fn paramr(self, n: usize) -> crate::common::Reg<regs::Paramr, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0194usize + n * 4usize) as _) }
    }
    #[doc = "HSP SPE interrupt enable register"]
    #[inline(always)]
    pub const fn spe_ier(self) -> crate::common::Reg<regs::SpeIer, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0280usize) as _) }
    }
    #[doc = "HSP SPE interrupt status register"]
    #[inline(always)]
    pub const fn spe_isr(self) -> crate::common::Reg<regs::SpeIsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0284usize) as _) }
    }
    #[doc = "HSP task comparator unit register"]
    #[inline(always)]
    pub const fn tcucfgr(self) -> crate::common::Reg<regs::Tcucfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0340usize) as _) }
    }
    #[doc = "HSP task overlap control register"]
    #[inline(always)]
    pub const fn tovlpcr(self) -> crate::common::Reg<regs::Tovlpcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0344usize) as _) }
    }
    #[doc = "HSP snoop register"]
    #[inline(always)]
    pub const fn snpr(self) -> crate::common::Reg<regs::Snpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0378usize) as _) }
    }
    #[doc = "HSP conflict counter register"]
    #[inline(always)]
    pub const fn ccntr(self) -> crate::common::Reg<regs::Ccntr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x037cusize) as _) }
    }
    #[doc = "HSP data capture register"]
    #[inline(always)]
    pub const fn capdr(self) -> crate::common::Reg<regs::Capdr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0380usize) as _) }
    }
    #[doc = "HSP capture control register"]
    #[inline(always)]
    pub const fn capcr(self) -> crate::common::Reg<regs::Capcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0384usize) as _) }
    }
    #[doc = "HSP error interrupt enable register"]
    #[inline(always)]
    pub const fn err_ier(self) -> crate::common::Reg<regs::ErrIer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0398usize) as _) }
    }
    #[doc = "HSP events interrupt enable register"]
    #[inline(always)]
    pub const fn evt_ier(self) -> crate::common::Reg<regs::EvtIer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x039cusize) as _) }
    }
    #[doc = "HSP processing event interrupt enable register"]
    #[inline(always)]
    pub const fn pfctevt_ier(self) -> crate::common::Reg<regs::PfctevtIer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a0usize) as _) }
    }
    #[doc = "HSP error interrupt status register"]
    #[inline(always)]
    pub const fn err_isr(self) -> crate::common::Reg<regs::ErrIsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a4usize) as _) }
    }
    #[doc = "HSP events interrupt status register"]
    #[inline(always)]
    pub const fn evt_isr(self) -> crate::common::Reg<regs::EvtIsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a8usize) as _) }
    }
    #[doc = "HSP processing event interrupt status register"]
    #[inline(always)]
    pub const fn pfctevt_isr(self) -> crate::common::Reg<regs::PfctevtIsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03acusize) as _) }
    }
    #[doc = "HSP error information register"]
    #[inline(always)]
    pub const fn errinfr(self) -> crate::common::Reg<regs::Errinfr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b0usize) as _) }
    }
    #[doc = "HSP error interrupt clear register"]
    #[inline(always)]
    pub const fn err_icr(self) -> crate::common::Reg<regs::ErrIcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b4usize) as _) }
    }
    #[doc = "HSP events interrupt clear register"]
    #[inline(always)]
    pub const fn evt_icr(self) -> crate::common::Reg<regs::EvtIcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b8usize) as _) }
    }
    #[doc = "HSP processing event interrupt clear register"]
    #[inline(always)]
    pub const fn pfctevt_icr(self) -> crate::common::Reg<regs::PfctevtIcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03bcusize) as _) }
    }
    #[doc = "HSP firmware versions register"]
    #[inline(always)]
    pub const fn fwverr(self) -> crate::common::Reg<regs::Fwverr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03dcusize) as _) }
    }
    #[doc = "HSP SPE version register"]
    #[inline(always)]
    pub const fn speverr(self) -> crate::common::Reg<regs::Speverr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03e0usize) as _) }
    }
}
pub mod regs {
    #[doc = "HSP break input configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bkicfgr(pub u32);
    impl Bkicfgr {
        #[doc = "Access error break enable for ACCERRF."]
        #[must_use]
        #[inline(always)]
        pub const fn acceren(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Access error break enable for ACCERRF."]
        #[inline(always)]
        pub const fn set_acceren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "FPU error break enable for FPUERRF."]
        #[must_use]
        #[inline(always)]
        pub const fn fpueren(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "FPU error break enable for FPUERRF."]
        #[inline(always)]
        pub const fn set_fpueren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Opcode error break enable for OPCOERRF."]
        #[must_use]
        #[inline(always)]
        pub const fn opceren(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Opcode error break enable for OPCOERRF."]
        #[inline(always)]
        pub const fn set_opceren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Processing function flag break enable for PFCTF\\[28+x\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn pfcten(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Processing function flag break enable for PFCTF\\[28+x\\]."]
        #[inline(always)]
        pub const fn set_pfcten(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Firmware error break enable for FWERRF."]
        #[must_use]
        #[inline(always)]
        pub const fn fweren(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Firmware error break enable for FWERRF."]
        #[inline(always)]
        pub const fn set_fweren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "HSP dedicated event generator overrun break enable for HDEGOVRF."]
        #[must_use]
        #[inline(always)]
        pub const fn hdegoven(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "HSP dedicated event generator overrun break enable for HDEGOVRF."]
        #[inline(always)]
        pub const fn set_hdegoven(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "FPU saturation break enable for FPUSATF."]
        #[must_use]
        #[inline(always)]
        pub const fn fsaten(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "FPU saturation break enable for FPUSATF."]
        #[inline(always)]
        pub const fn set_fsaten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Single step enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ssen(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Single step enable."]
        #[inline(always)]
        pub const fn set_ssen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for Bkicfgr {
        #[inline(always)]
        fn default() -> Bkicfgr {
            Bkicfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bkicfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bkicfgr")
                .field("acceren", &self.acceren())
                .field("fpueren", &self.fpueren())
                .field("opceren", &self.opceren())
                .field("pfcten[0]", &self.pfcten(0usize))
                .field("pfcten[1]", &self.pfcten(1usize))
                .field("pfcten[2]", &self.pfcten(2usize))
                .field("pfcten[3]", &self.pfcten(3usize))
                .field("fweren", &self.fweren())
                .field("hdegoven", &self.hdegoven())
                .field("fsaten", &self.fsaten())
                .field("ssen", &self.ssen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bkicfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bkicfgr {{ acceren: {=bool:?}, fpueren: {=bool:?}, opceren: {=bool:?}, pfcten[0]: {=bool:?}, pfcten[1]: {=bool:?}, pfcten[2]: {=bool:?}, pfcten[3]: {=bool:?}, fweren: {=bool:?}, hdegoven: {=bool:?}, fsaten: {=bool:?}, ssen: {=bool:?} }}",
                self.acceren(),
                self.fpueren(),
                self.opceren(),
                self.pfcten(0usize),
                self.pfcten(1usize),
                self.pfcten(2usize),
                self.pfcten(3usize),
                self.fweren(),
                self.hdegoven(),
                self.fsaten(),
                self.ssen()
            )
        }
    }
    #[doc = "HSP break output configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bkocfgr(pub u32);
    impl Bkocfgr {
        #[doc = "Access error break enable for ACCERRF."]
        #[must_use]
        #[inline(always)]
        pub const fn acceren(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Access error break enable for ACCERRF."]
        #[inline(always)]
        pub const fn set_acceren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "FPU error break enable for FPUERRF."]
        #[must_use]
        #[inline(always)]
        pub const fn fpueren(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "FPU error break enable for FPUERRF."]
        #[inline(always)]
        pub const fn set_fpueren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Opcode error break enable for OPCOERRF."]
        #[must_use]
        #[inline(always)]
        pub const fn opceren(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Opcode error break enable for OPCOERRF."]
        #[inline(always)]
        pub const fn set_opceren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Processing function flag break enable for PFCTF\\[28+x\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn pfcten(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Processing function flag break enable for PFCTF\\[28+x\\]."]
        #[inline(always)]
        pub const fn set_pfcten(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Firmware error break enable for FWERRF."]
        #[must_use]
        #[inline(always)]
        pub const fn fweren(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Firmware error break enable for FWERRF."]
        #[inline(always)]
        pub const fn set_fweren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "HSP dedicated event generator overrun break enable for HDEGOVRF."]
        #[must_use]
        #[inline(always)]
        pub const fn hdegoven(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "HSP dedicated event generator overrun break enable for HDEGOVRF."]
        #[inline(always)]
        pub const fn set_hdegoven(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Bkocfgr {
        #[inline(always)]
        fn default() -> Bkocfgr {
            Bkocfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bkocfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bkocfgr")
                .field("acceren", &self.acceren())
                .field("fpueren", &self.fpueren())
                .field("opceren", &self.opceren())
                .field("pfcten[0]", &self.pfcten(0usize))
                .field("pfcten[1]", &self.pfcten(1usize))
                .field("pfcten[2]", &self.pfcten(2usize))
                .field("pfcten[3]", &self.pfcten(3usize))
                .field("fweren", &self.fweren())
                .field("hdegoven", &self.hdegoven())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bkocfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bkocfgr {{ acceren: {=bool:?}, fpueren: {=bool:?}, opceren: {=bool:?}, pfcten[0]: {=bool:?}, pfcten[1]: {=bool:?}, pfcten[2]: {=bool:?}, pfcten[3]: {=bool:?}, fweren: {=bool:?}, hdegoven: {=bool:?} }}",
                self.acceren(),
                self.fpueren(),
                self.opceren(),
                self.pfcten(0usize),
                self.pfcten(1usize),
                self.pfcten(2usize),
                self.pfcten(3usize),
                self.fweren(),
                self.hdegoven()
            )
        }
    }
    #[doc = "HSP BUFF configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buffcfgr(pub u32);
    impl Buffcfgr {
        #[doc = "Direction selection of BUFFx."]
        #[must_use]
        #[inline(always)]
        pub const fn buffdir(&self, n: usize) -> super::vals::Buffdir {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Buffdir::from_bits(val as u8)
        }
        #[doc = "Direction selection of BUFFx."]
        #[inline(always)]
        pub const fn set_buffdir(&mut self, n: usize, val: super::vals::Buffdir) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
        #[doc = "Integer to float32 conversion enable."]
        #[must_use]
        #[inline(always)]
        pub const fn i2fen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Integer to float32 conversion enable."]
        #[inline(always)]
        pub const fn set_i2fen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "BUFCMB control for buff_evt\\[x\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn comb(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "BUFCMB control for buff_evt\\[x\\]."]
        #[inline(always)]
        pub const fn set_comb(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Buffcfgr {
        #[inline(always)]
        fn default() -> Buffcfgr {
            Buffcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Buffcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buffcfgr")
                .field("buffdir[0]", &self.buffdir(0usize))
                .field("buffdir[1]", &self.buffdir(1usize))
                .field("buffdir[2]", &self.buffdir(2usize))
                .field("buffdir[3]", &self.buffdir(3usize))
                .field("i2fen", &self.i2fen())
                .field("comb[0]", &self.comb(0usize))
                .field("comb[1]", &self.comb(1usize))
                .field("comb[2]", &self.comb(2usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buffcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Buffcfgr {{ buffdir[0]: {:?}, buffdir[1]: {:?}, buffdir[2]: {:?}, buffdir[3]: {:?}, i2fen: {=bool:?}, comb[0]: {=bool:?}, comb[1]: {=bool:?}, comb[2]: {=bool:?} }}",
                self.buffdir(0usize),
                self.buffdir(1usize),
                self.buffdir(2usize),
                self.buffdir(3usize),
                self.i2fen(),
                self.comb(0usize),
                self.comb(1usize),
                self.comb(2usize)
            )
        }
    }
    #[doc = "HSP BUFFx data register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buffdr(pub u32);
    impl Buffdr {
        #[doc = "Data buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn buffdat(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Data buffer."]
        #[inline(always)]
        pub const fn set_buffdat(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Buffdr {
        #[inline(always)]
        fn default() -> Buffdr {
            Buffdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Buffdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buffdr").field("buffdat", &self.buffdat()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buffdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buffdr {{ buffdat: {=u32:?} }}", self.buffdat())
        }
    }
    #[doc = "HSP CPU to HSP message data register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct C2hmsgdr(pub u32);
    impl C2hmsgdr {
        #[doc = "CPU message for the HSP."]
        #[must_use]
        #[inline(always)]
        pub const fn c2hdata(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "CPU message for the HSP."]
        #[inline(always)]
        pub const fn set_c2hdata(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for C2hmsgdr {
        #[inline(always)]
        fn default() -> C2hmsgdr {
            C2hmsgdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for C2hmsgdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("C2hmsgdr").field("c2hdata", &self.c2hdata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for C2hmsgdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "C2hmsgdr {{ c2hdata: {=u32:?} }}", self.c2hdata())
        }
    }
    #[doc = "HSP CPU to HSP semaphore register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct C2hsemr(pub u32);
    impl C2hsemr {
        #[doc = "CPU to HSP semaphore."]
        #[must_use]
        #[inline(always)]
        pub const fn c2hsem(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CPU to HSP semaphore."]
        #[inline(always)]
        pub const fn set_c2hsem(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for C2hsemr {
        #[inline(always)]
        fn default() -> C2hsemr {
            C2hsemr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for C2hsemr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("C2hsemr").field("c2hsem", &self.c2hsem()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for C2hsemr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "C2hsemr {{ c2hsem: {=bool:?} }}", self.c2hsem())
        }
    }
    #[doc = "HSP capture control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Capcr(pub u32);
    impl Capcr {
        #[doc = "Capture mode."]
        #[must_use]
        #[inline(always)]
        pub const fn capmod(&self) -> super::vals::Capmod {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Capmod::from_bits(val as u8)
        }
        #[doc = "Capture mode."]
        #[inline(always)]
        pub const fn set_capmod(&mut self, val: super::vals::Capmod) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Free-running counter enable."]
        #[must_use]
        #[inline(always)]
        pub const fn frcnten(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Free-running counter enable."]
        #[inline(always)]
        pub const fn set_frcnten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Time-stamp prescaler value."]
        #[must_use]
        #[inline(always)]
        pub const fn presc(&self) -> super::vals::Presc {
            let val = (self.0 >> 4usize) & 0x1f;
            super::vals::Presc::from_bits(val as u8)
        }
        #[doc = "Time-stamp prescaler value."]
        #[inline(always)]
        pub const fn set_presc(&mut self, val: super::vals::Presc) {
            self.0 = (self.0 & !(0x1f << 4usize)) | (((val.to_bits() as u32) & 0x1f) << 4usize);
        }
        #[doc = "Task filter enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tskflt(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Task filter enable."]
        #[inline(always)]
        pub const fn set_tskflt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Conflict counter enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ccntren(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Conflict counter enable."]
        #[inline(always)]
        pub const fn set_ccntren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Capcr {
        #[inline(always)]
        fn default() -> Capcr {
            Capcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Capcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Capcr")
                .field("capmod", &self.capmod())
                .field("frcnten", &self.frcnten())
                .field("presc", &self.presc())
                .field("tskflt", &self.tskflt())
                .field("ccntren", &self.ccntren())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Capcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Capcr {{ capmod: {:?}, frcnten: {=bool:?}, presc: {:?}, tskflt: {=bool:?}, ccntren: {=bool:?} }}",
                self.capmod(),
                self.frcnten(),
                self.presc(),
                self.tskflt(),
                self.ccntren()
            )
        }
    }
    #[doc = "HSP data capture register. When CAPCR.CAPMOD = PFCT_CHANGE the alternate layout applies (IFHIST 14:0, PFCTNB 21:16, IFCNT 25:22, TSKNB 31:26), which must be decoded from the raw value"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Capdr(pub u32);
    impl Capdr {
        #[doc = "Time-stamp value."]
        #[must_use]
        #[inline(always)]
        pub const fn tstamp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Time-stamp value."]
        #[inline(always)]
        pub const fn set_tstamp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
        #[doc = "IF condition history."]
        #[must_use]
        #[inline(always)]
        pub const fn ifhist(&self) -> u8 {
            let val = (self.0 >> 14usize) & 0xff;
            val as u8
        }
        #[doc = "IF condition history."]
        #[inline(always)]
        pub const fn set_ifhist(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 14usize)) | (((val as u32) & 0xff) << 14usize);
        }
        #[doc = "IF instruction counter."]
        #[must_use]
        #[inline(always)]
        pub const fn ifcnt(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "IF instruction counter."]
        #[inline(always)]
        pub const fn set_ifcnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "Last captured task number."]
        #[must_use]
        #[inline(always)]
        pub const fn tsknb(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x3f;
            val as u8
        }
        #[doc = "Last captured task number."]
        #[inline(always)]
        pub const fn set_tsknb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 26usize)) | (((val as u32) & 0x3f) << 26usize);
        }
    }
    impl Default for Capdr {
        #[inline(always)]
        fn default() -> Capdr {
            Capdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Capdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Capdr")
                .field("tstamp", &self.tstamp())
                .field("ifhist", &self.ifhist())
                .field("ifcnt", &self.ifcnt())
                .field("tsknb", &self.tsknb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Capdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Capdr {{ tstamp: {=u16:?}, ifhist: {=u8:?}, ifcnt: {=u8:?}, tsknb: {=u8:?} }}",
                self.tstamp(),
                self.ifhist(),
                self.ifcnt(),
                self.tsknb()
            )
        }
    }
    #[doc = "HSP conflict counter register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccntr(pub u32);
    impl Ccntr {
        #[doc = "Conflict counter."]
        #[must_use]
        #[inline(always)]
        pub const fn ccntr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Conflict counter."]
        #[inline(always)]
        pub const fn set_ccntr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ccntr {
        #[inline(always)]
        fn default() -> Ccntr {
            Ccntr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccntr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccntr").field("ccntr", &self.ccntr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccntr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ccntr {{ ccntr: {=u32:?} }}", self.ccntr())
        }
    }
    #[doc = "HSP CPU dedicated event generation register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cdegr(pub u32);
    impl Cdegr {
        #[doc = "CPU task number."]
        #[must_use]
        #[inline(always)]
        pub const fn ctskn(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "CPU task number."]
        #[inline(always)]
        pub const fn set_ctskn(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "CPU dedicated event generator busy."]
        #[must_use]
        #[inline(always)]
        pub const fn cdegbsy(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "CPU dedicated event generator busy."]
        #[inline(always)]
        pub const fn set_cdegbsy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Cdegr {
        #[inline(always)]
        fn default() -> Cdegr {
            Cdegr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cdegr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cdegr")
                .field("ctskn", &self.ctskn())
                .field("cdegbsy", &self.cdegbsy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cdegr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cdegr {{ ctskn: {=u8:?}, cdegbsy: {=bool:?} }}",
                self.ctskn(),
                self.cdegbsy()
            )
        }
    }
    #[doc = "HSP control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Boot enable control."]
        #[must_use]
        #[inline(always)]
        pub const fn booten(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Boot enable control."]
        #[inline(always)]
        pub const fn set_booten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "HSP_CTRL clock gating disable."]
        #[must_use]
        #[inline(always)]
        pub const fn ctrlcgdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "HSP_CTRL clock gating disable."]
        #[inline(always)]
        pub const fn set_ctrlcgdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "MMC clock gating disable."]
        #[must_use]
        #[inline(always)]
        pub const fn mmccgdis(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "MMC clock gating disable."]
        #[inline(always)]
        pub const fn set_mmccgdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "SPE clock gating disable."]
        #[must_use]
        #[inline(always)]
        pub const fn specgdis(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "SPE clock gating disable."]
        #[inline(always)]
        pub const fn set_specgdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Direct command event enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dcmdeven(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Direct command event enable."]
        #[inline(always)]
        pub const fn set_dcmdeven(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "CRAM and DRAM lock access control. Writing 0 has no effect."]
        #[must_use]
        #[inline(always)]
        pub const fn cdrlck(&self) -> super::vals::Cdrlck {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Cdrlck::from_bits(val as u8)
        }
        #[doc = "CRAM and DRAM lock access control. Writing 0 has no effect."]
        #[inline(always)]
        pub const fn set_cdrlck(&mut self, val: super::vals::Cdrlck) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Register write lock access control. Writing 0 has no effect."]
        #[must_use]
        #[inline(always)]
        pub const fn reglck(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Register write lock access control. Writing 0 has no effect."]
        #[inline(always)]
        pub const fn set_reglck(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Reset request."]
        #[must_use]
        #[inline(always)]
        pub const fn rstreq(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Reset request."]
        #[inline(always)]
        pub const fn set_rstreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Reset request accepted."]
        #[must_use]
        #[inline(always)]
        pub const fn rstok(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Reset request accepted."]
        #[inline(always)]
        pub const fn set_rstok(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "BRAM arbitration."]
        #[must_use]
        #[inline(always)]
        pub const fn barb(&self) -> super::vals::Barb {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Barb::from_bits(val as u8)
        }
        #[doc = "BRAM arbitration."]
        #[inline(always)]
        pub const fn set_barb(&mut self, val: super::vals::Barb) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Boot status."]
        #[must_use]
        #[inline(always)]
        pub const fn bstat(&self) -> super::vals::Bstat {
            let val = (self.0 >> 28usize) & 0x0f;
            super::vals::Bstat::from_bits(val as u8)
        }
        #[doc = "Boot status."]
        #[inline(always)]
        pub const fn set_bstat(&mut self, val: super::vals::Bstat) {
            self.0 = (self.0 & !(0x0f << 28usize)) | (((val.to_bits() as u32) & 0x0f) << 28usize);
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
                .field("booten", &self.booten())
                .field("ctrlcgdis", &self.ctrlcgdis())
                .field("mmccgdis", &self.mmccgdis())
                .field("specgdis", &self.specgdis())
                .field("dcmdeven", &self.dcmdeven())
                .field("cdrlck", &self.cdrlck())
                .field("reglck", &self.reglck())
                .field("rstreq", &self.rstreq())
                .field("rstok", &self.rstok())
                .field("barb", &self.barb())
                .field("bstat", &self.bstat())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ booten: {=bool:?}, ctrlcgdis: {=bool:?}, mmccgdis: {=bool:?}, specgdis: {=bool:?}, dcmdeven: {=bool:?}, cdrlck: {:?}, reglck: {=bool:?}, rstreq: {=bool:?}, rstok: {=bool:?}, barb: {:?}, bstat: {:?} }}",
                self.booten(),
                self.ctrlcgdis(),
                self.mmccgdis(),
                self.specgdis(),
                self.dcmdeven(),
                self.cdrlck(),
                self.reglck(),
                self.rstreq(),
                self.rstok(),
                self.barb(),
                self.bstat()
            )
        }
    }
    #[doc = "HSP CPU shared event generator register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csegr(pub u32);
    impl Csegr {
        #[doc = "CPU shared software event. Index n = event n+1."]
        #[must_use]
        #[inline(always)]
        pub const fn csevt(&self, n: usize) -> bool {
            assert!(n < 22usize);
            let offs = 1usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "CPU shared software event. Index n = event n+1."]
        #[inline(always)]
        pub const fn set_csevt(&mut self, n: usize, val: bool) {
            assert!(n < 22usize);
            let offs = 1usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Csegr {
        #[inline(always)]
        fn default() -> Csegr {
            Csegr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csegr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csegr")
                .field("csevt[0]", &self.csevt(0usize))
                .field("csevt[1]", &self.csevt(1usize))
                .field("csevt[2]", &self.csevt(2usize))
                .field("csevt[3]", &self.csevt(3usize))
                .field("csevt[4]", &self.csevt(4usize))
                .field("csevt[5]", &self.csevt(5usize))
                .field("csevt[6]", &self.csevt(6usize))
                .field("csevt[7]", &self.csevt(7usize))
                .field("csevt[8]", &self.csevt(8usize))
                .field("csevt[9]", &self.csevt(9usize))
                .field("csevt[10]", &self.csevt(10usize))
                .field("csevt[11]", &self.csevt(11usize))
                .field("csevt[12]", &self.csevt(12usize))
                .field("csevt[13]", &self.csevt(13usize))
                .field("csevt[14]", &self.csevt(14usize))
                .field("csevt[15]", &self.csevt(15usize))
                .field("csevt[16]", &self.csevt(16usize))
                .field("csevt[17]", &self.csevt(17usize))
                .field("csevt[18]", &self.csevt(18usize))
                .field("csevt[19]", &self.csevt(19usize))
                .field("csevt[20]", &self.csevt(20usize))
                .field("csevt[21]", &self.csevt(21usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csegr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csegr {{ csevt[0]: {=bool:?}, csevt[1]: {=bool:?}, csevt[2]: {=bool:?}, csevt[3]: {=bool:?}, csevt[4]: {=bool:?}, csevt[5]: {=bool:?}, csevt[6]: {=bool:?}, csevt[7]: {=bool:?}, csevt[8]: {=bool:?}, csevt[9]: {=bool:?}, csevt[10]: {=bool:?}, csevt[11]: {=bool:?}, csevt[12]: {=bool:?}, csevt[13]: {=bool:?}, csevt[14]: {=bool:?}, csevt[15]: {=bool:?}, csevt[16]: {=bool:?}, csevt[17]: {=bool:?}, csevt[18]: {=bool:?}, csevt[19]: {=bool:?}, csevt[20]: {=bool:?}, csevt[21]: {=bool:?} }}",
                self.csevt(0usize),
                self.csevt(1usize),
                self.csevt(2usize),
                self.csevt(3usize),
                self.csevt(4usize),
                self.csevt(5usize),
                self.csevt(6usize),
                self.csevt(7usize),
                self.csevt(8usize),
                self.csevt(9usize),
                self.csevt(10usize),
                self.csevt(11usize),
                self.csevt(12usize),
                self.csevt(13usize),
                self.csevt(14usize),
                self.csevt(15usize),
                self.csevt(16usize),
                self.csevt(17usize),
                self.csevt(18usize),
                self.csevt(19usize),
                self.csevt(20usize),
                self.csevt(21usize)
            )
        }
    }
    #[doc = "HSP DCMD command ID register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dcmdidr(pub u32);
    impl Dcmdidr {
        #[doc = "Command ID."]
        #[must_use]
        #[inline(always)]
        pub const fn cmdid(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Command ID."]
        #[inline(always)]
        pub const fn set_cmdid(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Dcmdidr {
        #[inline(always)]
        fn default() -> Dcmdidr {
            Dcmdidr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dcmdidr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dcmdidr").field("cmdid", &self.cmdid()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dcmdidr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dcmdidr {{ cmdid: {=u16:?} }}", self.cmdid())
        }
    }
    #[doc = "HSP DCMD address pointer register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dcmdptr(pub u32);
    impl Dcmdptr {
        #[doc = "Address pointer value."]
        #[must_use]
        #[inline(always)]
        pub const fn ptcpu(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Address pointer value."]
        #[inline(always)]
        pub const fn set_ptcpu(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Dcmdptr {
        #[inline(always)]
        fn default() -> Dcmdptr {
            Dcmdptr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dcmdptr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dcmdptr").field("ptcpu", &self.ptcpu()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dcmdptr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dcmdptr {{ ptcpu: {=u32:?} }}", self.ptcpu())
        }
    }
    #[doc = "HSP DCMD pointer status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dcmdptsr(pub u32);
    impl Dcmdptsr {
        #[doc = "Address pointer x flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ptrf(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Address pointer x flag."]
        #[inline(always)]
        pub const fn set_ptrf(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Read ongoing indicator."]
        #[must_use]
        #[inline(always)]
        pub const fn rdog(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Read ongoing indicator."]
        #[inline(always)]
        pub const fn set_rdog(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Dcmdptsr {
        #[inline(always)]
        fn default() -> Dcmdptsr {
            Dcmdptsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dcmdptsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dcmdptsr")
                .field("ptrf[0]", &self.ptrf(0usize))
                .field("ptrf[1]", &self.ptrf(1usize))
                .field("ptrf[2]", &self.ptrf(2usize))
                .field("rdog", &self.rdog())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dcmdptsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dcmdptsr {{ ptrf[0]: {=bool:?}, ptrf[1]: {=bool:?}, ptrf[2]: {=bool:?}, rdog: {=bool:?} }}",
                self.ptrf(0usize),
                self.ptrf(1usize),
                self.ptrf(2usize),
                self.rdog()
            )
        }
    }
    #[doc = "HSP DCMD command status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dcmdsr(pub u32);
    impl Dcmdsr {
        #[doc = "Direct command busy flag."]
        #[must_use]
        #[inline(always)]
        pub const fn dcbsy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Direct command busy flag."]
        #[inline(always)]
        pub const fn set_dcbsy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Dcmdsr {
        #[inline(always)]
        fn default() -> Dcmdsr {
            Dcmdsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dcmdsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dcmdsr").field("dcbsy", &self.dcbsy()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dcmdsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dcmdsr {{ dcbsy: {=bool:?} }}", self.dcbsy())
        }
    }
    #[doc = "HSP error interrupt clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ErrIcr(pub u32);
    impl ErrIcr {
        #[doc = "TRGIOVRF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn trgiovrc(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "TRGIOVRF flag clear."]
        #[inline(always)]
        pub const fn set_trgiovrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "BxERRF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn berrc(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "BxERRF flag clear."]
        #[inline(always)]
        pub const fn set_berrc(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "CAPOVRF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn capovrc(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "CAPOVRF flag clear."]
        #[inline(always)]
        pub const fn set_capovrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "FWERRF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn fwerrc(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "FWERRF flag clear."]
        #[inline(always)]
        pub const fn set_fwerrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "SCHERRF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn scherrc(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "SCHERRF flag clear."]
        #[inline(always)]
        pub const fn set_scherrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "BKINF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn bkinc(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "BKINF flag clear."]
        #[inline(always)]
        pub const fn set_bkinc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "HDEGOVRF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn hdegovrc(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "HDEGOVRF flag clear."]
        #[inline(always)]
        pub const fn set_hdegovrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "OPCOERRF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn opcoerrc(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "OPCOERRF flag clear."]
        #[inline(always)]
        pub const fn set_opcoerrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "ACCERRF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn accerrc(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "ACCERRF flag clear."]
        #[inline(always)]
        pub const fn set_accerrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "FPUERRF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn fpuerrc(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "FPUERRF flag clear."]
        #[inline(always)]
        pub const fn set_fpuerrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
    }
    impl Default for ErrIcr {
        #[inline(always)]
        fn default() -> ErrIcr {
            ErrIcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ErrIcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ErrIcr")
                .field("trgiovrc", &self.trgiovrc())
                .field("berrc[0]", &self.berrc(0usize))
                .field("berrc[1]", &self.berrc(1usize))
                .field("berrc[2]", &self.berrc(2usize))
                .field("berrc[3]", &self.berrc(3usize))
                .field("capovrc", &self.capovrc())
                .field("fwerrc", &self.fwerrc())
                .field("scherrc", &self.scherrc())
                .field("bkinc", &self.bkinc())
                .field("hdegovrc", &self.hdegovrc())
                .field("opcoerrc", &self.opcoerrc())
                .field("accerrc", &self.accerrc())
                .field("fpuerrc", &self.fpuerrc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ErrIcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "ErrIcr {{ trgiovrc: {=bool:?}, berrc[0]: {=bool:?}, berrc[1]: {=bool:?}, berrc[2]: {=bool:?}, berrc[3]: {=bool:?}, capovrc: {=bool:?}, fwerrc: {=bool:?}, scherrc: {=bool:?}, bkinc: {=bool:?}, hdegovrc: {=bool:?}, opcoerrc: {=bool:?}, accerrc: {=bool:?}, fpuerrc: {=bool:?} }}",
                self.trgiovrc(),
                self.berrc(0usize),
                self.berrc(1usize),
                self.berrc(2usize),
                self.berrc(3usize),
                self.capovrc(),
                self.fwerrc(),
                self.scherrc(),
                self.bkinc(),
                self.hdegovrc(),
                self.opcoerrc(),
                self.accerrc(),
                self.fpuerrc()
            )
        }
    }
    #[doc = "HSP error interrupt enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ErrIer(pub u32);
    impl ErrIer {
        #[doc = "TRGITF overrun interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn trgiovrie(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "TRGITF overrun interrupt enable."]
        #[inline(always)]
        pub const fn set_trgiovrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "H2CBUFFx underrun or C2HBUFFx overrun interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn berrie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "H2CBUFFx underrun or C2HBUFFx overrun interrupt enable."]
        #[inline(always)]
        pub const fn set_berrie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Capture register overrun interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn capovrie(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Capture register overrun interrupt enable."]
        #[inline(always)]
        pub const fn set_capovrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Firmware error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn fwerrie(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Firmware error interrupt enable."]
        #[inline(always)]
        pub const fn set_fwerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Scheduler error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn scherrie(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Scheduler error interrupt enable."]
        #[inline(always)]
        pub const fn set_scherrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Break input interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bkinie(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Break input interrupt enable."]
        #[inline(always)]
        pub const fn set_bkinie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "SPE event overrun interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hdegovrie(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "SPE event overrun interrupt enable."]
        #[inline(always)]
        pub const fn set_hdegovrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Invalid opcode error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn opcoerrie(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Invalid opcode error interrupt enable."]
        #[inline(always)]
        pub const fn set_opcoerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "SPE access error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn accerrie(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "SPE access error interrupt enable."]
        #[inline(always)]
        pub const fn set_accerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "FPU underflow exception interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn udfie(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "FPU underflow exception interrupt enable."]
        #[inline(always)]
        pub const fn set_udfie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "FPU overflow exception interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ovfie(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "FPU overflow exception interrupt enable."]
        #[inline(always)]
        pub const fn set_ovfie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "FPU division-by-zero exception interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dbzie(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "FPU division-by-zero exception interrupt enable."]
        #[inline(always)]
        pub const fn set_dbzie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "FPU invalid exception interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn invie(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "FPU invalid exception interrupt enable."]
        #[inline(always)]
        pub const fn set_invie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "FPU denormal interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn denormie(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "FPU denormal interrupt enable."]
        #[inline(always)]
        pub const fn set_denormie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for ErrIer {
        #[inline(always)]
        fn default() -> ErrIer {
            ErrIer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ErrIer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ErrIer")
                .field("trgiovrie", &self.trgiovrie())
                .field("berrie[0]", &self.berrie(0usize))
                .field("berrie[1]", &self.berrie(1usize))
                .field("berrie[2]", &self.berrie(2usize))
                .field("berrie[3]", &self.berrie(3usize))
                .field("capovrie", &self.capovrie())
                .field("fwerrie", &self.fwerrie())
                .field("scherrie", &self.scherrie())
                .field("bkinie", &self.bkinie())
                .field("hdegovrie", &self.hdegovrie())
                .field("opcoerrie", &self.opcoerrie())
                .field("accerrie", &self.accerrie())
                .field("udfie", &self.udfie())
                .field("ovfie", &self.ovfie())
                .field("dbzie", &self.dbzie())
                .field("invie", &self.invie())
                .field("denormie", &self.denormie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ErrIer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "ErrIer {{ trgiovrie: {=bool:?}, berrie[0]: {=bool:?}, berrie[1]: {=bool:?}, berrie[2]: {=bool:?}, berrie[3]: {=bool:?}, capovrie: {=bool:?}, fwerrie: {=bool:?}, scherrie: {=bool:?}, bkinie: {=bool:?}, hdegovrie: {=bool:?}, opcoerrie: {=bool:?}, accerrie: {=bool:?}, udfie: {=bool:?}, ovfie: {=bool:?}, dbzie: {=bool:?}, invie: {=bool:?}, denormie: {=bool:?} }}",
                self.trgiovrie(),
                self.berrie(0usize),
                self.berrie(1usize),
                self.berrie(2usize),
                self.berrie(3usize),
                self.capovrie(),
                self.fwerrie(),
                self.scherrie(),
                self.bkinie(),
                self.hdegovrie(),
                self.opcoerrie(),
                self.accerrie(),
                self.udfie(),
                self.ovfie(),
                self.dbzie(),
                self.invie(),
                self.denormie()
            )
        }
    }
    #[doc = "HSP error interrupt status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ErrIsr(pub u32);
    impl ErrIsr {
        #[doc = "TRGITF overrun flag."]
        #[must_use]
        #[inline(always)]
        pub const fn trgiovrf(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "TRGITF overrun flag."]
        #[inline(always)]
        pub const fn set_trgiovrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "H2CBUFFx underrun or C2HBUFFx overrun flag."]
        #[must_use]
        #[inline(always)]
        pub const fn berrf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "H2CBUFFx underrun or C2HBUFFx overrun flag."]
        #[inline(always)]
        pub const fn set_berrf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Capture register overrun flag."]
        #[must_use]
        #[inline(always)]
        pub const fn capovrf(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Capture register overrun flag."]
        #[inline(always)]
        pub const fn set_capovrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Firmware error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn fwerrf(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Firmware error flag."]
        #[inline(always)]
        pub const fn set_fwerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Scheduler error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn scherrf(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Scheduler error flag."]
        #[inline(always)]
        pub const fn set_scherrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Break input flag."]
        #[must_use]
        #[inline(always)]
        pub const fn bkinf(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Break input flag."]
        #[inline(always)]
        pub const fn set_bkinf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "SPE event overrun flag."]
        #[must_use]
        #[inline(always)]
        pub const fn hdegovrf(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "SPE event overrun flag."]
        #[inline(always)]
        pub const fn set_hdegovrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Invalid opcode error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn opcoerrf(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Invalid opcode error flag."]
        #[inline(always)]
        pub const fn set_opcoerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "SPE access error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn accerrf(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "SPE access error flag."]
        #[inline(always)]
        pub const fn set_accerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Computation error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn fpuerrf(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Computation error flag."]
        #[inline(always)]
        pub const fn set_fpuerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
    }
    impl Default for ErrIsr {
        #[inline(always)]
        fn default() -> ErrIsr {
            ErrIsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ErrIsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ErrIsr")
                .field("trgiovrf", &self.trgiovrf())
                .field("berrf[0]", &self.berrf(0usize))
                .field("berrf[1]", &self.berrf(1usize))
                .field("berrf[2]", &self.berrf(2usize))
                .field("berrf[3]", &self.berrf(3usize))
                .field("capovrf", &self.capovrf())
                .field("fwerrf", &self.fwerrf())
                .field("scherrf", &self.scherrf())
                .field("bkinf", &self.bkinf())
                .field("hdegovrf", &self.hdegovrf())
                .field("opcoerrf", &self.opcoerrf())
                .field("accerrf", &self.accerrf())
                .field("fpuerrf", &self.fpuerrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ErrIsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "ErrIsr {{ trgiovrf: {=bool:?}, berrf[0]: {=bool:?}, berrf[1]: {=bool:?}, berrf[2]: {=bool:?}, berrf[3]: {=bool:?}, capovrf: {=bool:?}, fwerrf: {=bool:?}, scherrf: {=bool:?}, bkinf: {=bool:?}, hdegovrf: {=bool:?}, opcoerrf: {=bool:?}, accerrf: {=bool:?}, fpuerrf: {=bool:?} }}",
                self.trgiovrf(),
                self.berrf(0usize),
                self.berrf(1usize),
                self.berrf(2usize),
                self.berrf(3usize),
                self.capovrf(),
                self.fwerrf(),
                self.scherrf(),
                self.bkinf(),
                self.hdegovrf(),
                self.opcoerrf(),
                self.accerrf(),
                self.fpuerrf()
            )
        }
    }
    #[doc = "HSP error information register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Errinfr(pub u32);
    impl Errinfr {
        #[doc = "Inexact exception flag."]
        #[must_use]
        #[inline(always)]
        pub const fn inexact(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Inexact exception flag."]
        #[inline(always)]
        pub const fn set_inexact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Underflow exception flag."]
        #[must_use]
        #[inline(always)]
        pub const fn udflow(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Underflow exception flag."]
        #[inline(always)]
        pub const fn set_udflow(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Overflow exception flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ovflow(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Overflow exception flag."]
        #[inline(always)]
        pub const fn set_ovflow(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Division by zero exception flag."]
        #[must_use]
        #[inline(always)]
        pub const fn divzero(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Division by zero exception flag."]
        #[inline(always)]
        pub const fn set_divzero(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Invalid exception flag."]
        #[must_use]
        #[inline(always)]
        pub const fn invalid(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Invalid exception flag."]
        #[inline(always)]
        pub const fn set_invalid(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Denormal exception flag."]
        #[must_use]
        #[inline(always)]
        pub const fn denorm(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Denormal exception flag."]
        #[inline(always)]
        pub const fn set_denorm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Code memory access error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cmerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Code memory access error flag."]
        #[inline(always)]
        pub const fn set_cmerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Data memory access error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn dmerr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Data memory access error flag."]
        #[inline(always)]
        pub const fn set_dmerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Internal AHB access error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn mahberr(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Internal AHB access error flag."]
        #[inline(always)]
        pub const fn set_mahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Slave AHB access error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn sahberr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Slave AHB access error flag."]
        #[inline(always)]
        pub const fn set_sahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "TRGINx error information."]
        #[must_use]
        #[inline(always)]
        pub const fn trgierr(&self, n: usize) -> bool {
            assert!(n < 10usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "TRGINx error information."]
        #[inline(always)]
        pub const fn set_trgierr(&mut self, n: usize, val: bool) {
            assert!(n < 10usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Errinfr {
        #[inline(always)]
        fn default() -> Errinfr {
            Errinfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Errinfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Errinfr")
                .field("inexact", &self.inexact())
                .field("udflow", &self.udflow())
                .field("ovflow", &self.ovflow())
                .field("divzero", &self.divzero())
                .field("invalid", &self.invalid())
                .field("denorm", &self.denorm())
                .field("cmerr", &self.cmerr())
                .field("dmerr", &self.dmerr())
                .field("mahberr", &self.mahberr())
                .field("sahberr", &self.sahberr())
                .field("trgierr[0]", &self.trgierr(0usize))
                .field("trgierr[1]", &self.trgierr(1usize))
                .field("trgierr[2]", &self.trgierr(2usize))
                .field("trgierr[3]", &self.trgierr(3usize))
                .field("trgierr[4]", &self.trgierr(4usize))
                .field("trgierr[5]", &self.trgierr(5usize))
                .field("trgierr[6]", &self.trgierr(6usize))
                .field("trgierr[7]", &self.trgierr(7usize))
                .field("trgierr[8]", &self.trgierr(8usize))
                .field("trgierr[9]", &self.trgierr(9usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Errinfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Errinfr {{ inexact: {=bool:?}, udflow: {=bool:?}, ovflow: {=bool:?}, divzero: {=bool:?}, invalid: {=bool:?}, denorm: {=bool:?}, cmerr: {=bool:?}, dmerr: {=bool:?}, mahberr: {=bool:?}, sahberr: {=bool:?}, trgierr[0]: {=bool:?}, trgierr[1]: {=bool:?}, trgierr[2]: {=bool:?}, trgierr[3]: {=bool:?}, trgierr[4]: {=bool:?}, trgierr[5]: {=bool:?}, trgierr[6]: {=bool:?}, trgierr[7]: {=bool:?}, trgierr[8]: {=bool:?}, trgierr[9]: {=bool:?} }}",
                self.inexact(),
                self.udflow(),
                self.ovflow(),
                self.divzero(),
                self.invalid(),
                self.denorm(),
                self.cmerr(),
                self.dmerr(),
                self.mahberr(),
                self.sahberr(),
                self.trgierr(0usize),
                self.trgierr(1usize),
                self.trgierr(2usize),
                self.trgierr(3usize),
                self.trgierr(4usize),
                self.trgierr(5usize),
                self.trgierr(6usize),
                self.trgierr(7usize),
                self.trgierr(8usize),
                self.trgierr(9usize)
            )
        }
    }
    #[doc = "HSP event synchronization enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Esyncenr(pub u32);
    impl Esyncenr {
        #[doc = "Event synchronization enable. Index n = event n+1."]
        #[must_use]
        #[inline(always)]
        pub const fn evtsyncen(&self, n: usize) -> bool {
            assert!(n < 22usize);
            let offs = 1usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Event synchronization enable. Index n = event n+1."]
        #[inline(always)]
        pub const fn set_evtsyncen(&mut self, n: usize, val: bool) {
            assert!(n < 22usize);
            let offs = 1usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "CPU dedicated event synchronization enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cdegsyncen(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "CPU dedicated event synchronization enable."]
        #[inline(always)]
        pub const fn set_cdegsyncen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
    }
    impl Default for Esyncenr {
        #[inline(always)]
        fn default() -> Esyncenr {
            Esyncenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Esyncenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Esyncenr")
                .field("evtsyncen[0]", &self.evtsyncen(0usize))
                .field("evtsyncen[1]", &self.evtsyncen(1usize))
                .field("evtsyncen[2]", &self.evtsyncen(2usize))
                .field("evtsyncen[3]", &self.evtsyncen(3usize))
                .field("evtsyncen[4]", &self.evtsyncen(4usize))
                .field("evtsyncen[5]", &self.evtsyncen(5usize))
                .field("evtsyncen[6]", &self.evtsyncen(6usize))
                .field("evtsyncen[7]", &self.evtsyncen(7usize))
                .field("evtsyncen[8]", &self.evtsyncen(8usize))
                .field("evtsyncen[9]", &self.evtsyncen(9usize))
                .field("evtsyncen[10]", &self.evtsyncen(10usize))
                .field("evtsyncen[11]", &self.evtsyncen(11usize))
                .field("evtsyncen[12]", &self.evtsyncen(12usize))
                .field("evtsyncen[13]", &self.evtsyncen(13usize))
                .field("evtsyncen[14]", &self.evtsyncen(14usize))
                .field("evtsyncen[15]", &self.evtsyncen(15usize))
                .field("evtsyncen[16]", &self.evtsyncen(16usize))
                .field("evtsyncen[17]", &self.evtsyncen(17usize))
                .field("evtsyncen[18]", &self.evtsyncen(18usize))
                .field("evtsyncen[19]", &self.evtsyncen(19usize))
                .field("evtsyncen[20]", &self.evtsyncen(20usize))
                .field("evtsyncen[21]", &self.evtsyncen(21usize))
                .field("cdegsyncen", &self.cdegsyncen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Esyncenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Esyncenr {{ evtsyncen[0]: {=bool:?}, evtsyncen[1]: {=bool:?}, evtsyncen[2]: {=bool:?}, evtsyncen[3]: {=bool:?}, evtsyncen[4]: {=bool:?}, evtsyncen[5]: {=bool:?}, evtsyncen[6]: {=bool:?}, evtsyncen[7]: {=bool:?}, evtsyncen[8]: {=bool:?}, evtsyncen[9]: {=bool:?}, evtsyncen[10]: {=bool:?}, evtsyncen[11]: {=bool:?}, evtsyncen[12]: {=bool:?}, evtsyncen[13]: {=bool:?}, evtsyncen[14]: {=bool:?}, evtsyncen[15]: {=bool:?}, evtsyncen[16]: {=bool:?}, evtsyncen[17]: {=bool:?}, evtsyncen[18]: {=bool:?}, evtsyncen[19]: {=bool:?}, evtsyncen[20]: {=bool:?}, evtsyncen[21]: {=bool:?}, cdegsyncen: {=bool:?} }}",
                self.evtsyncen(0usize),
                self.evtsyncen(1usize),
                self.evtsyncen(2usize),
                self.evtsyncen(3usize),
                self.evtsyncen(4usize),
                self.evtsyncen(5usize),
                self.evtsyncen(6usize),
                self.evtsyncen(7usize),
                self.evtsyncen(8usize),
                self.evtsyncen(9usize),
                self.evtsyncen(10usize),
                self.evtsyncen(11usize),
                self.evtsyncen(12usize),
                self.evtsyncen(13usize),
                self.evtsyncen(14usize),
                self.evtsyncen(15usize),
                self.evtsyncen(16usize),
                self.evtsyncen(17usize),
                self.evtsyncen(18usize),
                self.evtsyncen(19usize),
                self.evtsyncen(20usize),
                self.evtsyncen(21usize),
                self.cdegsyncen()
            )
        }
    }
    #[doc = "HSP event synchronization source register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Esyncsrcr(pub u32);
    impl Esyncsrcr {
        #[doc = "Event synchronization source. ESYNCSRCR\\[x\\]
index n = event 8*x+n+1 (ESYNCSRCR\\[2\\]
has only events 17..22)."]
        #[must_use]
        #[inline(always)]
        pub const fn evssrc(&self, n: usize) -> super::vals::Essrc {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x03;
            super::vals::Essrc::from_bits(val as u8)
        }
        #[doc = "Event synchronization source. ESYNCSRCR\\[x\\]
index n = event 8*x+n+1 (ESYNCSRCR\\[2\\]
has only events 17..22)."]
        #[inline(always)]
        pub const fn set_evssrc(&mut self, n: usize, val: super::vals::Essrc) {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
        #[doc = "CPU dedicated event synchronization source (only in ESYNCSRCR\\[2\\])."]
        #[must_use]
        #[inline(always)]
        pub const fn cdegssrc(&self) -> super::vals::Essrc {
            let val = (self.0 >> 30usize) & 0x03;
            super::vals::Essrc::from_bits(val as u8)
        }
        #[doc = "CPU dedicated event synchronization source (only in ESYNCSRCR\\[2\\])."]
        #[inline(always)]
        pub const fn set_cdegssrc(&mut self, val: super::vals::Essrc) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val.to_bits() as u32) & 0x03) << 30usize);
        }
    }
    impl Default for Esyncsrcr {
        #[inline(always)]
        fn default() -> Esyncsrcr {
            Esyncsrcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Esyncsrcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Esyncsrcr")
                .field("evssrc[0]", &self.evssrc(0usize))
                .field("evssrc[1]", &self.evssrc(1usize))
                .field("evssrc[2]", &self.evssrc(2usize))
                .field("evssrc[3]", &self.evssrc(3usize))
                .field("evssrc[4]", &self.evssrc(4usize))
                .field("evssrc[5]", &self.evssrc(5usize))
                .field("evssrc[6]", &self.evssrc(6usize))
                .field("evssrc[7]", &self.evssrc(7usize))
                .field("cdegssrc", &self.cdegssrc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Esyncsrcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Esyncsrcr {{ evssrc[0]: {:?}, evssrc[1]: {:?}, evssrc[2]: {:?}, evssrc[3]: {:?}, evssrc[4]: {:?}, evssrc[5]: {:?}, evssrc[6]: {:?}, evssrc[7]: {:?}, cdegssrc: {:?} }}",
                self.evssrc(0usize),
                self.evssrc(1usize),
                self.evssrc(2usize),
                self.evssrc(3usize),
                self.evssrc(4usize),
                self.evssrc(5usize),
                self.evssrc(6usize),
                self.evssrc(7usize),
                self.cdegssrc()
            )
        }
    }
    #[doc = "HSP events interrupt clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct EvtIcr(pub u32);
    impl EvtIcr {
        #[doc = "H2CMRDYF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn h2cmrdyc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "H2CMRDYF flag clear."]
        #[inline(always)]
        pub const fn set_h2cmrdyc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "C2HMFREEF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn c2hmfreec(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "C2HMFREEF flag clear."]
        #[inline(always)]
        pub const fn set_c2hmfreec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DCDONEF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn dcdonec(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DCDONEF flag clear."]
        #[inline(always)]
        pub const fn set_dcdonec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "CDEGRDYF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn cdegrdyc(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "CDEGRDYF flag clear."]
        #[inline(always)]
        pub const fn set_cdegrdyc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "SOFWFEF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn sofwfec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SOFWFEF flag clear."]
        #[inline(always)]
        pub const fn set_sofwfec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "EOFWFEF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn eofwfec(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "EOFWFEF flag clear."]
        #[inline(always)]
        pub const fn set_eofwfec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "SOTECPxF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn sotecpc(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "SOTECPxF flag clear."]
        #[inline(always)]
        pub const fn set_sotecpc(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "EOTECPxF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn eotecpc(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 20usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "EOTECPxF flag clear."]
        #[inline(always)]
        pub const fn set_eotecpc(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 20usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "TOVLPF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn tovlpc(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "TOVLPF flag clear."]
        #[inline(always)]
        pub const fn set_tovlpc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "FPUSATF flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn fpusatc(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "FPUSATF flag clear."]
        #[inline(always)]
        pub const fn set_fpusatc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for EvtIcr {
        #[inline(always)]
        fn default() -> EvtIcr {
            EvtIcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for EvtIcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("EvtIcr")
                .field("h2cmrdyc", &self.h2cmrdyc())
                .field("c2hmfreec", &self.c2hmfreec())
                .field("dcdonec", &self.dcdonec())
                .field("cdegrdyc", &self.cdegrdyc())
                .field("sofwfec", &self.sofwfec())
                .field("eofwfec", &self.eofwfec())
                .field("sotecpc[0]", &self.sotecpc(0usize))
                .field("sotecpc[1]", &self.sotecpc(1usize))
                .field("sotecpc[2]", &self.sotecpc(2usize))
                .field("sotecpc[3]", &self.sotecpc(3usize))
                .field("eotecpc[0]", &self.eotecpc(0usize))
                .field("eotecpc[1]", &self.eotecpc(1usize))
                .field("eotecpc[2]", &self.eotecpc(2usize))
                .field("eotecpc[3]", &self.eotecpc(3usize))
                .field("tovlpc", &self.tovlpc())
                .field("fpusatc", &self.fpusatc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for EvtIcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "EvtIcr {{ h2cmrdyc: {=bool:?}, c2hmfreec: {=bool:?}, dcdonec: {=bool:?}, cdegrdyc: {=bool:?}, sofwfec: {=bool:?}, eofwfec: {=bool:?}, sotecpc[0]: {=bool:?}, sotecpc[1]: {=bool:?}, sotecpc[2]: {=bool:?}, sotecpc[3]: {=bool:?}, eotecpc[0]: {=bool:?}, eotecpc[1]: {=bool:?}, eotecpc[2]: {=bool:?}, eotecpc[3]: {=bool:?}, tovlpc: {=bool:?}, fpusatc: {=bool:?} }}",
                self.h2cmrdyc(),
                self.c2hmfreec(),
                self.dcdonec(),
                self.cdegrdyc(),
                self.sofwfec(),
                self.eofwfec(),
                self.sotecpc(0usize),
                self.sotecpc(1usize),
                self.sotecpc(2usize),
                self.sotecpc(3usize),
                self.eotecpc(0usize),
                self.eotecpc(1usize),
                self.eotecpc(2usize),
                self.eotecpc(3usize),
                self.tovlpc(),
                self.fpusatc()
            )
        }
    }
    #[doc = "HSP events interrupt enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct EvtIer(pub u32);
    impl EvtIer {
        #[doc = "HSP to CPU message ready interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn h2cmrdyie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "HSP to CPU message ready interrupt enable."]
        #[inline(always)]
        pub const fn set_h2cmrdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CPU to HSP message box free interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn c2hmfreeie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CPU to HSP message box free interrupt enable."]
        #[inline(always)]
        pub const fn set_c2hmfreeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Direct command done interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dcdoneie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Direct command done interrupt enable."]
        #[inline(always)]
        pub const fn set_dcdoneie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Capture buffer data ready interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn caprdyie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Capture buffer data ready interrupt enable."]
        #[inline(always)]
        pub const fn set_caprdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "CPU dedicated event generator ready interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cdegrdyie(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "CPU dedicated event generator ready interrupt enable."]
        #[inline(always)]
        pub const fn set_cdegrdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Start of WFE interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sofwfeie(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Start of WFE interrupt enable."]
        #[inline(always)]
        pub const fn set_sofwfeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "End of WFE interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn eofwfeie(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "End of WFE interrupt enable."]
        #[inline(always)]
        pub const fn set_eofwfeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "BUFFx event interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bevtie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "BUFFx event interrupt enable."]
        #[inline(always)]
        pub const fn set_bevtie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Start of task generated by event comparator x interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sotecpie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Start of task generated by event comparator x interrupt enable."]
        #[inline(always)]
        pub const fn set_sotecpie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "End of task generated by event comparator x interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn eotecpie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 20usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "End of task generated by event comparator x interrupt enable."]
        #[inline(always)]
        pub const fn set_eotecpie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 20usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Task overlap flag interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tovlpie(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Task overlap flag interrupt enable."]
        #[inline(always)]
        pub const fn set_tovlpie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Saturation flag interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn fpusatie(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Saturation flag interrupt enable."]
        #[inline(always)]
        pub const fn set_fpusatie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for EvtIer {
        #[inline(always)]
        fn default() -> EvtIer {
            EvtIer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for EvtIer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("EvtIer")
                .field("h2cmrdyie", &self.h2cmrdyie())
                .field("c2hmfreeie", &self.c2hmfreeie())
                .field("dcdoneie", &self.dcdoneie())
                .field("caprdyie", &self.caprdyie())
                .field("cdegrdyie", &self.cdegrdyie())
                .field("sofwfeie", &self.sofwfeie())
                .field("eofwfeie", &self.eofwfeie())
                .field("bevtie[0]", &self.bevtie(0usize))
                .field("bevtie[1]", &self.bevtie(1usize))
                .field("bevtie[2]", &self.bevtie(2usize))
                .field("bevtie[3]", &self.bevtie(3usize))
                .field("sotecpie[0]", &self.sotecpie(0usize))
                .field("sotecpie[1]", &self.sotecpie(1usize))
                .field("sotecpie[2]", &self.sotecpie(2usize))
                .field("sotecpie[3]", &self.sotecpie(3usize))
                .field("eotecpie[0]", &self.eotecpie(0usize))
                .field("eotecpie[1]", &self.eotecpie(1usize))
                .field("eotecpie[2]", &self.eotecpie(2usize))
                .field("eotecpie[3]", &self.eotecpie(3usize))
                .field("tovlpie", &self.tovlpie())
                .field("fpusatie", &self.fpusatie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for EvtIer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "EvtIer {{ h2cmrdyie: {=bool:?}, c2hmfreeie: {=bool:?}, dcdoneie: {=bool:?}, caprdyie: {=bool:?}, cdegrdyie: {=bool:?}, sofwfeie: {=bool:?}, eofwfeie: {=bool:?}, bevtie[0]: {=bool:?}, bevtie[1]: {=bool:?}, bevtie[2]: {=bool:?}, bevtie[3]: {=bool:?}, sotecpie[0]: {=bool:?}, sotecpie[1]: {=bool:?}, sotecpie[2]: {=bool:?}, sotecpie[3]: {=bool:?}, eotecpie[0]: {=bool:?}, eotecpie[1]: {=bool:?}, eotecpie[2]: {=bool:?}, eotecpie[3]: {=bool:?}, tovlpie: {=bool:?}, fpusatie: {=bool:?} }}",
                self.h2cmrdyie(),
                self.c2hmfreeie(),
                self.dcdoneie(),
                self.caprdyie(),
                self.cdegrdyie(),
                self.sofwfeie(),
                self.eofwfeie(),
                self.bevtie(0usize),
                self.bevtie(1usize),
                self.bevtie(2usize),
                self.bevtie(3usize),
                self.sotecpie(0usize),
                self.sotecpie(1usize),
                self.sotecpie(2usize),
                self.sotecpie(3usize),
                self.eotecpie(0usize),
                self.eotecpie(1usize),
                self.eotecpie(2usize),
                self.eotecpie(3usize),
                self.tovlpie(),
                self.fpusatie()
            )
        }
    }
    #[doc = "HSP events interrupt status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct EvtIsr(pub u32);
    impl EvtIsr {
        #[doc = "HSP to CPU message ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn h2cmrdyf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "HSP to CPU message ready flag."]
        #[inline(always)]
        pub const fn set_h2cmrdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CPU to HSP message box free flag."]
        #[must_use]
        #[inline(always)]
        pub const fn c2hmfreef(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CPU to HSP message box free flag."]
        #[inline(always)]
        pub const fn set_c2hmfreef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Direct command done flag."]
        #[must_use]
        #[inline(always)]
        pub const fn dcdonef(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Direct command done flag."]
        #[inline(always)]
        pub const fn set_dcdonef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Capture buffer data ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn caprdyf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Capture buffer data ready flag."]
        #[inline(always)]
        pub const fn set_caprdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "CPU dedicated event generator ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cdegrdyf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "CPU dedicated event generator ready flag."]
        #[inline(always)]
        pub const fn set_cdegrdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Start of WFE flag."]
        #[must_use]
        #[inline(always)]
        pub const fn sofwfef(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Start of WFE flag."]
        #[inline(always)]
        pub const fn set_sofwfef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "End of WFE flag."]
        #[must_use]
        #[inline(always)]
        pub const fn eofwfef(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "End of WFE flag."]
        #[inline(always)]
        pub const fn set_eofwfef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "BUFFx event flag."]
        #[must_use]
        #[inline(always)]
        pub const fn bevtf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "BUFFx event flag."]
        #[inline(always)]
        pub const fn set_bevtf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Start of task flag for event comparator x."]
        #[must_use]
        #[inline(always)]
        pub const fn sotecpf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Start of task flag for event comparator x."]
        #[inline(always)]
        pub const fn set_sotecpf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "End of task flag for event comparator x."]
        #[must_use]
        #[inline(always)]
        pub const fn eotecpf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 20usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "End of task flag for event comparator x."]
        #[inline(always)]
        pub const fn set_eotecpf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 20usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Task overlap flag."]
        #[must_use]
        #[inline(always)]
        pub const fn tovlpf(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Task overlap flag."]
        #[inline(always)]
        pub const fn set_tovlpf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "FPU saturation flag."]
        #[must_use]
        #[inline(always)]
        pub const fn fpusatf(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "FPU saturation flag."]
        #[inline(always)]
        pub const fn set_fpusatf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for EvtIsr {
        #[inline(always)]
        fn default() -> EvtIsr {
            EvtIsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for EvtIsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("EvtIsr")
                .field("h2cmrdyf", &self.h2cmrdyf())
                .field("c2hmfreef", &self.c2hmfreef())
                .field("dcdonef", &self.dcdonef())
                .field("caprdyf", &self.caprdyf())
                .field("cdegrdyf", &self.cdegrdyf())
                .field("sofwfef", &self.sofwfef())
                .field("eofwfef", &self.eofwfef())
                .field("bevtf[0]", &self.bevtf(0usize))
                .field("bevtf[1]", &self.bevtf(1usize))
                .field("bevtf[2]", &self.bevtf(2usize))
                .field("bevtf[3]", &self.bevtf(3usize))
                .field("sotecpf[0]", &self.sotecpf(0usize))
                .field("sotecpf[1]", &self.sotecpf(1usize))
                .field("sotecpf[2]", &self.sotecpf(2usize))
                .field("sotecpf[3]", &self.sotecpf(3usize))
                .field("eotecpf[0]", &self.eotecpf(0usize))
                .field("eotecpf[1]", &self.eotecpf(1usize))
                .field("eotecpf[2]", &self.eotecpf(2usize))
                .field("eotecpf[3]", &self.eotecpf(3usize))
                .field("tovlpf", &self.tovlpf())
                .field("fpusatf", &self.fpusatf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for EvtIsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "EvtIsr {{ h2cmrdyf: {=bool:?}, c2hmfreef: {=bool:?}, dcdonef: {=bool:?}, caprdyf: {=bool:?}, cdegrdyf: {=bool:?}, sofwfef: {=bool:?}, eofwfef: {=bool:?}, bevtf[0]: {=bool:?}, bevtf[1]: {=bool:?}, bevtf[2]: {=bool:?}, bevtf[3]: {=bool:?}, sotecpf[0]: {=bool:?}, sotecpf[1]: {=bool:?}, sotecpf[2]: {=bool:?}, sotecpf[3]: {=bool:?}, eotecpf[0]: {=bool:?}, eotecpf[1]: {=bool:?}, eotecpf[2]: {=bool:?}, eotecpf[3]: {=bool:?}, tovlpf: {=bool:?}, fpusatf: {=bool:?} }}",
                self.h2cmrdyf(),
                self.c2hmfreef(),
                self.dcdonef(),
                self.caprdyf(),
                self.cdegrdyf(),
                self.sofwfef(),
                self.eofwfef(),
                self.bevtf(0usize),
                self.bevtf(1usize),
                self.bevtf(2usize),
                self.bevtf(3usize),
                self.sotecpf(0usize),
                self.sotecpf(1usize),
                self.sotecpf(2usize),
                self.sotecpf(3usize),
                self.eotecpf(0usize),
                self.eotecpf(1usize),
                self.eotecpf(2usize),
                self.eotecpf(3usize),
                self.tovlpf(),
                self.fpusatf()
            )
        }
    }
    #[doc = "HSP event enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Evtenr(pub u32);
    impl Evtenr {
        #[doc = "Event enable. Index n = event n+1."]
        #[must_use]
        #[inline(always)]
        pub const fn evten(&self, n: usize) -> bool {
            assert!(n < 22usize);
            let offs = 1usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Event enable. Index n = event n+1."]
        #[inline(always)]
        pub const fn set_evten(&mut self, n: usize, val: bool) {
            assert!(n < 22usize);
            let offs = 1usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Evtenr {
        #[inline(always)]
        fn default() -> Evtenr {
            Evtenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Evtenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Evtenr")
                .field("evten[0]", &self.evten(0usize))
                .field("evten[1]", &self.evten(1usize))
                .field("evten[2]", &self.evten(2usize))
                .field("evten[3]", &self.evten(3usize))
                .field("evten[4]", &self.evten(4usize))
                .field("evten[5]", &self.evten(5usize))
                .field("evten[6]", &self.evten(6usize))
                .field("evten[7]", &self.evten(7usize))
                .field("evten[8]", &self.evten(8usize))
                .field("evten[9]", &self.evten(9usize))
                .field("evten[10]", &self.evten(10usize))
                .field("evten[11]", &self.evten(11usize))
                .field("evten[12]", &self.evten(12usize))
                .field("evten[13]", &self.evten(13usize))
                .field("evten[14]", &self.evten(14usize))
                .field("evten[15]", &self.evten(15usize))
                .field("evten[16]", &self.evten(16usize))
                .field("evten[17]", &self.evten(17usize))
                .field("evten[18]", &self.evten(18usize))
                .field("evten[19]", &self.evten(19usize))
                .field("evten[20]", &self.evten(20usize))
                .field("evten[21]", &self.evten(21usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Evtenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Evtenr {{ evten[0]: {=bool:?}, evten[1]: {=bool:?}, evten[2]: {=bool:?}, evten[3]: {=bool:?}, evten[4]: {=bool:?}, evten[5]: {=bool:?}, evten[6]: {=bool:?}, evten[7]: {=bool:?}, evten[8]: {=bool:?}, evten[9]: {=bool:?}, evten[10]: {=bool:?}, evten[11]: {=bool:?}, evten[12]: {=bool:?}, evten[13]: {=bool:?}, evten[14]: {=bool:?}, evten[15]: {=bool:?}, evten[16]: {=bool:?}, evten[17]: {=bool:?}, evten[18]: {=bool:?}, evten[19]: {=bool:?}, evten[20]: {=bool:?}, evten[21]: {=bool:?} }}",
                self.evten(0usize),
                self.evten(1usize),
                self.evten(2usize),
                self.evten(3usize),
                self.evten(4usize),
                self.evten(5usize),
                self.evten(6usize),
                self.evten(7usize),
                self.evten(8usize),
                self.evten(9usize),
                self.evten(10usize),
                self.evten(11usize),
                self.evten(12usize),
                self.evten(13usize),
                self.evten(14usize),
                self.evten(15usize),
                self.evten(16usize),
                self.evten(17usize),
                self.evten(18usize),
                self.evten(19usize),
                self.evten(20usize),
                self.evten(21usize)
            )
        }
    }
    #[doc = "HSP event source register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Evtsrcr(pub u32);
    impl Evtsrcr {
        #[doc = "Event source selection for priority encoder input. EVTSRCR\\[x\\]
index n = input 8*x+n+1 (EVTSRCR\\[2\\]
has only inputs 17..22). The source for each code depends on the input."]
        #[must_use]
        #[inline(always)]
        pub const fn evtsrc(&self, n: usize) -> u8 {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x07;
            val as u8
        }
        #[doc = "Event source selection for priority encoder input. EVTSRCR\\[x\\]
index n = input 8*x+n+1 (EVTSRCR\\[2\\]
has only inputs 17..22). The source for each code depends on the input."]
        #[inline(always)]
        pub const fn set_evtsrc(&mut self, n: usize, val: u8) {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x07 << offs)) | (((val as u32) & 0x07) << offs);
        }
    }
    impl Default for Evtsrcr {
        #[inline(always)]
        fn default() -> Evtsrcr {
            Evtsrcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Evtsrcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Evtsrcr")
                .field("evtsrc[0]", &self.evtsrc(0usize))
                .field("evtsrc[1]", &self.evtsrc(1usize))
                .field("evtsrc[2]", &self.evtsrc(2usize))
                .field("evtsrc[3]", &self.evtsrc(3usize))
                .field("evtsrc[4]", &self.evtsrc(4usize))
                .field("evtsrc[5]", &self.evtsrc(5usize))
                .field("evtsrc[6]", &self.evtsrc(6usize))
                .field("evtsrc[7]", &self.evtsrc(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Evtsrcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Evtsrcr {{ evtsrc[0]: {=u8:?}, evtsrc[1]: {=u8:?}, evtsrc[2]: {=u8:?}, evtsrc[3]: {=u8:?}, evtsrc[4]: {=u8:?}, evtsrc[5]: {=u8:?}, evtsrc[6]: {=u8:?}, evtsrc[7]: {=u8:?} }}",
                self.evtsrc(0usize),
                self.evtsrc(1usize),
                self.evtsrc(2usize),
                self.evtsrc(3usize),
                self.evtsrc(4usize),
                self.evtsrc(5usize),
                self.evtsrc(6usize),
                self.evtsrc(7usize)
            )
        }
    }
    #[doc = "HSP firmware error register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fwerr(pub u32);
    impl Fwerr {
        #[doc = "Firmware error number."]
        #[must_use]
        #[inline(always)]
        pub const fn fwerrn(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Firmware error number."]
        #[inline(always)]
        pub const fn set_fwerrn(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
    }
    impl Default for Fwerr {
        #[inline(always)]
        fn default() -> Fwerr {
            Fwerr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fwerr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fwerr").field("fwerrn", &self.fwerrn()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fwerr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fwerr {{ fwerrn: {=u16:?} }}", self.fwerrn())
        }
    }
    #[doc = "HSP firmware versions register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fwverr(pub u32);
    impl Fwverr {
        #[doc = "Code ROM minor revision."]
        #[must_use]
        #[inline(always)]
        pub const fn crominrev(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Code ROM minor revision."]
        #[inline(always)]
        pub const fn set_crominrev(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Code ROM major revision."]
        #[must_use]
        #[inline(always)]
        pub const fn cromajrev(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Code ROM major revision."]
        #[inline(always)]
        pub const fn set_cromajrev(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Code RAM minor revision."]
        #[must_use]
        #[inline(always)]
        pub const fn craminrev(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0xff;
            val as u8
        }
        #[doc = "Code RAM minor revision."]
        #[inline(always)]
        pub const fn set_craminrev(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 12usize)) | (((val as u32) & 0xff) << 12usize);
        }
        #[doc = "Code RAM major revision."]
        #[must_use]
        #[inline(always)]
        pub const fn cramajrev(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x0f;
            val as u8
        }
        #[doc = "Code RAM major revision."]
        #[inline(always)]
        pub const fn set_cramajrev(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
        }
    }
    impl Default for Fwverr {
        #[inline(always)]
        fn default() -> Fwverr {
            Fwverr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fwverr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fwverr")
                .field("crominrev", &self.crominrev())
                .field("cromajrev", &self.cromajrev())
                .field("craminrev", &self.craminrev())
                .field("cramajrev", &self.cramajrev())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fwverr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fwverr {{ crominrev: {=u8:?}, cromajrev: {=u8:?}, craminrev: {=u8:?}, cramajrev: {=u8:?} }}",
                self.crominrev(),
                self.cromajrev(),
                self.craminrev(),
                self.cramajrev()
            )
        }
    }
    #[doc = "HSP HSP to CPU message data register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct H2cmsgdr(pub u32);
    impl H2cmsgdr {
        #[doc = "HSP message for the CPU."]
        #[must_use]
        #[inline(always)]
        pub const fn h2cdata(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "HSP message for the CPU."]
        #[inline(always)]
        pub const fn set_h2cdata(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for H2cmsgdr {
        #[inline(always)]
        fn default() -> H2cmsgdr {
            H2cmsgdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for H2cmsgdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("H2cmsgdr").field("h2cdata", &self.h2cdata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for H2cmsgdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "H2cmsgdr {{ h2cdata: {=u32:?} }}", self.h2cdata())
        }
    }
    #[doc = "HSP HSP to CPU semaphore register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct H2csemr(pub u32);
    impl H2csemr {
        #[doc = "HSP to CPU semaphore."]
        #[must_use]
        #[inline(always)]
        pub const fn h2csem(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "HSP to CPU semaphore."]
        #[inline(always)]
        pub const fn set_h2csem(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for H2csemr {
        #[inline(always)]
        fn default() -> H2csemr {
            H2csemr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for H2csemr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("H2csemr").field("h2csem", &self.h2csem()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for H2csemr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "H2csemr {{ h2csem: {=bool:?} }}", self.h2csem())
        }
    }
    #[doc = "HSP interface enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Itfenr(pub u32);
    impl Itfenr {
        #[doc = "STREAM enable."]
        #[must_use]
        #[inline(always)]
        pub const fn streamen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "STREAM enable."]
        #[inline(always)]
        pub const fn set_streamen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "TRGO enable."]
        #[must_use]
        #[inline(always)]
        pub const fn trgoen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "TRGO enable."]
        #[inline(always)]
        pub const fn set_trgoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "TRGINx enable."]
        #[must_use]
        #[inline(always)]
        pub const fn trginen(&self, n: usize) -> bool {
            assert!(n < 10usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "TRGINx enable."]
        #[inline(always)]
        pub const fn set_trginen(&mut self, n: usize, val: bool) {
            assert!(n < 10usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Direct command interface disable. Write-once."]
        #[must_use]
        #[inline(always)]
        pub const fn dcmddis(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Direct command interface disable. Write-once."]
        #[inline(always)]
        pub const fn set_dcmddis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "CSEG interface enable."]
        #[must_use]
        #[inline(always)]
        pub const fn csegen(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "CSEG interface enable."]
        #[inline(always)]
        pub const fn set_csegen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "CDEG interface enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cdegen(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "CDEG interface enable."]
        #[inline(always)]
        pub const fn set_cdegen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "HSEG interface enable (read-only)."]
        #[must_use]
        #[inline(always)]
        pub const fn hsegen(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "HSEG interface enable (read-only)."]
        #[inline(always)]
        pub const fn set_hsegen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "HDEG interface enable (read-only)."]
        #[must_use]
        #[inline(always)]
        pub const fn hdegen(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "HDEG interface enable (read-only)."]
        #[inline(always)]
        pub const fn set_hdegen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Itfenr {
        #[inline(always)]
        fn default() -> Itfenr {
            Itfenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Itfenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Itfenr")
                .field("streamen", &self.streamen())
                .field("trgoen", &self.trgoen())
                .field("trginen[0]", &self.trginen(0usize))
                .field("trginen[1]", &self.trginen(1usize))
                .field("trginen[2]", &self.trginen(2usize))
                .field("trginen[3]", &self.trginen(3usize))
                .field("trginen[4]", &self.trginen(4usize))
                .field("trginen[5]", &self.trginen(5usize))
                .field("trginen[6]", &self.trginen(6usize))
                .field("trginen[7]", &self.trginen(7usize))
                .field("trginen[8]", &self.trginen(8usize))
                .field("trginen[9]", &self.trginen(9usize))
                .field("dcmddis", &self.dcmddis())
                .field("csegen", &self.csegen())
                .field("cdegen", &self.cdegen())
                .field("hsegen", &self.hsegen())
                .field("hdegen", &self.hdegen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Itfenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Itfenr {{ streamen: {=bool:?}, trgoen: {=bool:?}, trginen[0]: {=bool:?}, trginen[1]: {=bool:?}, trginen[2]: {=bool:?}, trginen[3]: {=bool:?}, trginen[4]: {=bool:?}, trginen[5]: {=bool:?}, trginen[6]: {=bool:?}, trginen[7]: {=bool:?}, trginen[8]: {=bool:?}, trginen[9]: {=bool:?}, dcmddis: {=bool:?}, csegen: {=bool:?}, cdegen: {=bool:?}, hsegen: {=bool:?}, hdegen: {=bool:?} }}",
                self.streamen(),
                self.trgoen(),
                self.trginen(0usize),
                self.trginen(1usize),
                self.trginen(2usize),
                self.trginen(3usize),
                self.trginen(4usize),
                self.trginen(5usize),
                self.trginen(6usize),
                self.trginen(7usize),
                self.trginen(8usize),
                self.trginen(9usize),
                self.dcmddis(),
                self.csegen(),
                self.cdegen(),
                self.hsegen(),
                self.hdegen()
            )
        }
    }
    #[doc = "HSP parameter register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Paramr(pub u32);
    impl Paramr {
        #[doc = "Parameter value."]
        #[must_use]
        #[inline(always)]
        pub const fn param(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Parameter value."]
        #[inline(always)]
        pub const fn set_param(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Paramr {
        #[inline(always)]
        fn default() -> Paramr {
            Paramr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Paramr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Paramr").field("param", &self.param()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Paramr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Paramr {{ param: {=u32:?} }}", self.param())
        }
    }
    #[doc = "HSP pending event level register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pevtlr(pub u32);
    impl Pevtlr {
        #[doc = "Event level."]
        #[must_use]
        #[inline(always)]
        pub const fn evtl(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0fff_ffff;
            val as u32
        }
        #[doc = "Event level."]
        #[inline(always)]
        pub const fn set_evtl(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0fff_ffff << 0usize)) | (((val as u32) & 0x0fff_ffff) << 0usize);
        }
    }
    impl Default for Pevtlr {
        #[inline(always)]
        fn default() -> Pevtlr {
            Pevtlr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pevtlr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pevtlr").field("evtl", &self.evtl()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pevtlr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Pevtlr {{ evtl: {=u32:?} }}", self.evtl())
        }
    }
    #[doc = "HSP processing event interrupt clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PfctevtIcr(pub u32);
    impl PfctevtIcr {
        #[doc = "PFCTF\\[x\\]
flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn pfctc(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "PFCTF\\[x\\]
flag clear."]
        #[inline(always)]
        pub const fn set_pfctc(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for PfctevtIcr {
        #[inline(always)]
        fn default() -> PfctevtIcr {
            PfctevtIcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for PfctevtIcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PfctevtIcr")
                .field("pfctc[0]", &self.pfctc(0usize))
                .field("pfctc[1]", &self.pfctc(1usize))
                .field("pfctc[2]", &self.pfctc(2usize))
                .field("pfctc[3]", &self.pfctc(3usize))
                .field("pfctc[4]", &self.pfctc(4usize))
                .field("pfctc[5]", &self.pfctc(5usize))
                .field("pfctc[6]", &self.pfctc(6usize))
                .field("pfctc[7]", &self.pfctc(7usize))
                .field("pfctc[8]", &self.pfctc(8usize))
                .field("pfctc[9]", &self.pfctc(9usize))
                .field("pfctc[10]", &self.pfctc(10usize))
                .field("pfctc[11]", &self.pfctc(11usize))
                .field("pfctc[12]", &self.pfctc(12usize))
                .field("pfctc[13]", &self.pfctc(13usize))
                .field("pfctc[14]", &self.pfctc(14usize))
                .field("pfctc[15]", &self.pfctc(15usize))
                .field("pfctc[16]", &self.pfctc(16usize))
                .field("pfctc[17]", &self.pfctc(17usize))
                .field("pfctc[18]", &self.pfctc(18usize))
                .field("pfctc[19]", &self.pfctc(19usize))
                .field("pfctc[20]", &self.pfctc(20usize))
                .field("pfctc[21]", &self.pfctc(21usize))
                .field("pfctc[22]", &self.pfctc(22usize))
                .field("pfctc[23]", &self.pfctc(23usize))
                .field("pfctc[24]", &self.pfctc(24usize))
                .field("pfctc[25]", &self.pfctc(25usize))
                .field("pfctc[26]", &self.pfctc(26usize))
                .field("pfctc[27]", &self.pfctc(27usize))
                .field("pfctc[28]", &self.pfctc(28usize))
                .field("pfctc[29]", &self.pfctc(29usize))
                .field("pfctc[30]", &self.pfctc(30usize))
                .field("pfctc[31]", &self.pfctc(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PfctevtIcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "PfctevtIcr {{ pfctc[0]: {=bool:?}, pfctc[1]: {=bool:?}, pfctc[2]: {=bool:?}, pfctc[3]: {=bool:?}, pfctc[4]: {=bool:?}, pfctc[5]: {=bool:?}, pfctc[6]: {=bool:?}, pfctc[7]: {=bool:?}, pfctc[8]: {=bool:?}, pfctc[9]: {=bool:?}, pfctc[10]: {=bool:?}, pfctc[11]: {=bool:?}, pfctc[12]: {=bool:?}, pfctc[13]: {=bool:?}, pfctc[14]: {=bool:?}, pfctc[15]: {=bool:?}, pfctc[16]: {=bool:?}, pfctc[17]: {=bool:?}, pfctc[18]: {=bool:?}, pfctc[19]: {=bool:?}, pfctc[20]: {=bool:?}, pfctc[21]: {=bool:?}, pfctc[22]: {=bool:?}, pfctc[23]: {=bool:?}, pfctc[24]: {=bool:?}, pfctc[25]: {=bool:?}, pfctc[26]: {=bool:?}, pfctc[27]: {=bool:?}, pfctc[28]: {=bool:?}, pfctc[29]: {=bool:?}, pfctc[30]: {=bool:?}, pfctc[31]: {=bool:?} }}",
                self.pfctc(0usize),
                self.pfctc(1usize),
                self.pfctc(2usize),
                self.pfctc(3usize),
                self.pfctc(4usize),
                self.pfctc(5usize),
                self.pfctc(6usize),
                self.pfctc(7usize),
                self.pfctc(8usize),
                self.pfctc(9usize),
                self.pfctc(10usize),
                self.pfctc(11usize),
                self.pfctc(12usize),
                self.pfctc(13usize),
                self.pfctc(14usize),
                self.pfctc(15usize),
                self.pfctc(16usize),
                self.pfctc(17usize),
                self.pfctc(18usize),
                self.pfctc(19usize),
                self.pfctc(20usize),
                self.pfctc(21usize),
                self.pfctc(22usize),
                self.pfctc(23usize),
                self.pfctc(24usize),
                self.pfctc(25usize),
                self.pfctc(26usize),
                self.pfctc(27usize),
                self.pfctc(28usize),
                self.pfctc(29usize),
                self.pfctc(30usize),
                self.pfctc(31usize)
            )
        }
    }
    #[doc = "HSP processing event interrupt enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PfctevtIer(pub u32);
    impl PfctevtIer {
        #[doc = "Processing function x event interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pfctie(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Processing function x event interrupt enable."]
        #[inline(always)]
        pub const fn set_pfctie(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for PfctevtIer {
        #[inline(always)]
        fn default() -> PfctevtIer {
            PfctevtIer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for PfctevtIer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PfctevtIer")
                .field("pfctie[0]", &self.pfctie(0usize))
                .field("pfctie[1]", &self.pfctie(1usize))
                .field("pfctie[2]", &self.pfctie(2usize))
                .field("pfctie[3]", &self.pfctie(3usize))
                .field("pfctie[4]", &self.pfctie(4usize))
                .field("pfctie[5]", &self.pfctie(5usize))
                .field("pfctie[6]", &self.pfctie(6usize))
                .field("pfctie[7]", &self.pfctie(7usize))
                .field("pfctie[8]", &self.pfctie(8usize))
                .field("pfctie[9]", &self.pfctie(9usize))
                .field("pfctie[10]", &self.pfctie(10usize))
                .field("pfctie[11]", &self.pfctie(11usize))
                .field("pfctie[12]", &self.pfctie(12usize))
                .field("pfctie[13]", &self.pfctie(13usize))
                .field("pfctie[14]", &self.pfctie(14usize))
                .field("pfctie[15]", &self.pfctie(15usize))
                .field("pfctie[16]", &self.pfctie(16usize))
                .field("pfctie[17]", &self.pfctie(17usize))
                .field("pfctie[18]", &self.pfctie(18usize))
                .field("pfctie[19]", &self.pfctie(19usize))
                .field("pfctie[20]", &self.pfctie(20usize))
                .field("pfctie[21]", &self.pfctie(21usize))
                .field("pfctie[22]", &self.pfctie(22usize))
                .field("pfctie[23]", &self.pfctie(23usize))
                .field("pfctie[24]", &self.pfctie(24usize))
                .field("pfctie[25]", &self.pfctie(25usize))
                .field("pfctie[26]", &self.pfctie(26usize))
                .field("pfctie[27]", &self.pfctie(27usize))
                .field("pfctie[28]", &self.pfctie(28usize))
                .field("pfctie[29]", &self.pfctie(29usize))
                .field("pfctie[30]", &self.pfctie(30usize))
                .field("pfctie[31]", &self.pfctie(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PfctevtIer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "PfctevtIer {{ pfctie[0]: {=bool:?}, pfctie[1]: {=bool:?}, pfctie[2]: {=bool:?}, pfctie[3]: {=bool:?}, pfctie[4]: {=bool:?}, pfctie[5]: {=bool:?}, pfctie[6]: {=bool:?}, pfctie[7]: {=bool:?}, pfctie[8]: {=bool:?}, pfctie[9]: {=bool:?}, pfctie[10]: {=bool:?}, pfctie[11]: {=bool:?}, pfctie[12]: {=bool:?}, pfctie[13]: {=bool:?}, pfctie[14]: {=bool:?}, pfctie[15]: {=bool:?}, pfctie[16]: {=bool:?}, pfctie[17]: {=bool:?}, pfctie[18]: {=bool:?}, pfctie[19]: {=bool:?}, pfctie[20]: {=bool:?}, pfctie[21]: {=bool:?}, pfctie[22]: {=bool:?}, pfctie[23]: {=bool:?}, pfctie[24]: {=bool:?}, pfctie[25]: {=bool:?}, pfctie[26]: {=bool:?}, pfctie[27]: {=bool:?}, pfctie[28]: {=bool:?}, pfctie[29]: {=bool:?}, pfctie[30]: {=bool:?}, pfctie[31]: {=bool:?} }}",
                self.pfctie(0usize),
                self.pfctie(1usize),
                self.pfctie(2usize),
                self.pfctie(3usize),
                self.pfctie(4usize),
                self.pfctie(5usize),
                self.pfctie(6usize),
                self.pfctie(7usize),
                self.pfctie(8usize),
                self.pfctie(9usize),
                self.pfctie(10usize),
                self.pfctie(11usize),
                self.pfctie(12usize),
                self.pfctie(13usize),
                self.pfctie(14usize),
                self.pfctie(15usize),
                self.pfctie(16usize),
                self.pfctie(17usize),
                self.pfctie(18usize),
                self.pfctie(19usize),
                self.pfctie(20usize),
                self.pfctie(21usize),
                self.pfctie(22usize),
                self.pfctie(23usize),
                self.pfctie(24usize),
                self.pfctie(25usize),
                self.pfctie(26usize),
                self.pfctie(27usize),
                self.pfctie(28usize),
                self.pfctie(29usize),
                self.pfctie(30usize),
                self.pfctie(31usize)
            )
        }
    }
    #[doc = "HSP processing event interrupt status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PfctevtIsr(pub u32);
    impl PfctevtIsr {
        #[doc = "Processing function x event flag."]
        #[must_use]
        #[inline(always)]
        pub const fn pfctf(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Processing function x event flag."]
        #[inline(always)]
        pub const fn set_pfctf(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for PfctevtIsr {
        #[inline(always)]
        fn default() -> PfctevtIsr {
            PfctevtIsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for PfctevtIsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PfctevtIsr")
                .field("pfctf[0]", &self.pfctf(0usize))
                .field("pfctf[1]", &self.pfctf(1usize))
                .field("pfctf[2]", &self.pfctf(2usize))
                .field("pfctf[3]", &self.pfctf(3usize))
                .field("pfctf[4]", &self.pfctf(4usize))
                .field("pfctf[5]", &self.pfctf(5usize))
                .field("pfctf[6]", &self.pfctf(6usize))
                .field("pfctf[7]", &self.pfctf(7usize))
                .field("pfctf[8]", &self.pfctf(8usize))
                .field("pfctf[9]", &self.pfctf(9usize))
                .field("pfctf[10]", &self.pfctf(10usize))
                .field("pfctf[11]", &self.pfctf(11usize))
                .field("pfctf[12]", &self.pfctf(12usize))
                .field("pfctf[13]", &self.pfctf(13usize))
                .field("pfctf[14]", &self.pfctf(14usize))
                .field("pfctf[15]", &self.pfctf(15usize))
                .field("pfctf[16]", &self.pfctf(16usize))
                .field("pfctf[17]", &self.pfctf(17usize))
                .field("pfctf[18]", &self.pfctf(18usize))
                .field("pfctf[19]", &self.pfctf(19usize))
                .field("pfctf[20]", &self.pfctf(20usize))
                .field("pfctf[21]", &self.pfctf(21usize))
                .field("pfctf[22]", &self.pfctf(22usize))
                .field("pfctf[23]", &self.pfctf(23usize))
                .field("pfctf[24]", &self.pfctf(24usize))
                .field("pfctf[25]", &self.pfctf(25usize))
                .field("pfctf[26]", &self.pfctf(26usize))
                .field("pfctf[27]", &self.pfctf(27usize))
                .field("pfctf[28]", &self.pfctf(28usize))
                .field("pfctf[29]", &self.pfctf(29usize))
                .field("pfctf[30]", &self.pfctf(30usize))
                .field("pfctf[31]", &self.pfctf(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PfctevtIsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "PfctevtIsr {{ pfctf[0]: {=bool:?}, pfctf[1]: {=bool:?}, pfctf[2]: {=bool:?}, pfctf[3]: {=bool:?}, pfctf[4]: {=bool:?}, pfctf[5]: {=bool:?}, pfctf[6]: {=bool:?}, pfctf[7]: {=bool:?}, pfctf[8]: {=bool:?}, pfctf[9]: {=bool:?}, pfctf[10]: {=bool:?}, pfctf[11]: {=bool:?}, pfctf[12]: {=bool:?}, pfctf[13]: {=bool:?}, pfctf[14]: {=bool:?}, pfctf[15]: {=bool:?}, pfctf[16]: {=bool:?}, pfctf[17]: {=bool:?}, pfctf[18]: {=bool:?}, pfctf[19]: {=bool:?}, pfctf[20]: {=bool:?}, pfctf[21]: {=bool:?}, pfctf[22]: {=bool:?}, pfctf[23]: {=bool:?}, pfctf[24]: {=bool:?}, pfctf[25]: {=bool:?}, pfctf[26]: {=bool:?}, pfctf[27]: {=bool:?}, pfctf[28]: {=bool:?}, pfctf[29]: {=bool:?}, pfctf[30]: {=bool:?}, pfctf[31]: {=bool:?} }}",
                self.pfctf(0usize),
                self.pfctf(1usize),
                self.pfctf(2usize),
                self.pfctf(3usize),
                self.pfctf(4usize),
                self.pfctf(5usize),
                self.pfctf(6usize),
                self.pfctf(7usize),
                self.pfctf(8usize),
                self.pfctf(9usize),
                self.pfctf(10usize),
                self.pfctf(11usize),
                self.pfctf(12usize),
                self.pfctf(13usize),
                self.pfctf(14usize),
                self.pfctf(15usize),
                self.pfctf(16usize),
                self.pfctf(17usize),
                self.pfctf(18usize),
                self.pfctf(19usize),
                self.pfctf(20usize),
                self.pfctf(21usize),
                self.pfctf(22usize),
                self.pfctf(23usize),
                self.pfctf(24usize),
                self.pfctf(25usize),
                self.pfctf(26usize),
                self.pfctf(27usize),
                self.pfctf(28usize),
                self.pfctf(29usize),
                self.pfctf(30usize),
                self.pfctf(31usize)
            )
        }
    }
    #[doc = "HSP SNOOP register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Snpr(pub u32);
    impl Snpr {
        #[doc = "SNOOP group A signal selection."]
        #[must_use]
        #[inline(always)]
        pub const fn snpsela(&self) -> super::vals::Snpsel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Snpsel::from_bits(val as u8)
        }
        #[doc = "SNOOP group A signal selection."]
        #[inline(always)]
        pub const fn set_snpsela(&mut self, val: super::vals::Snpsel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "SNOOP group B signal selection."]
        #[must_use]
        #[inline(always)]
        pub const fn snpselb(&self) -> super::vals::Snpsel {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Snpsel::from_bits(val as u8)
        }
        #[doc = "SNOOP group B signal selection."]
        #[inline(always)]
        pub const fn set_snpselb(&mut self, val: super::vals::Snpsel) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
    }
    impl Default for Snpr {
        #[inline(always)]
        fn default() -> Snpr {
            Snpr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Snpr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Snpr")
                .field("snpsela", &self.snpsela())
                .field("snpselb", &self.snpselb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Snpr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Snpr {{ snpsela: {:?}, snpselb: {:?} }}",
                self.snpsela(),
                self.snpselb()
            )
        }
    }
    #[doc = "HSP SPE interrupt enable register (read-only for the CPU)"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SpeIer(pub u32);
    impl SpeIer {
        #[doc = "CPU to SPE message ready interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn c2hmrdyie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CPU to SPE message ready interrupt enable."]
        #[inline(always)]
        pub const fn set_c2hmrdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "SPE to CPU message free interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn h2cmfreeie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "SPE to CPU message free interrupt enable."]
        #[inline(always)]
        pub const fn set_h2cmfreeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for SpeIer {
        #[inline(always)]
        fn default() -> SpeIer {
            SpeIer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SpeIer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SpeIer")
                .field("c2hmrdyie", &self.c2hmrdyie())
                .field("h2cmfreeie", &self.h2cmfreeie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SpeIer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SpeIer {{ c2hmrdyie: {=bool:?}, h2cmfreeie: {=bool:?} }}",
                self.c2hmrdyie(),
                self.h2cmfreeie()
            )
        }
    }
    #[doc = "HSP SPE interrupt status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SpeIsr(pub u32);
    impl SpeIsr {
        #[doc = "CPU to SPE message box status."]
        #[must_use]
        #[inline(always)]
        pub const fn c2hmrdyf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CPU to SPE message box status."]
        #[inline(always)]
        pub const fn set_c2hmrdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "SPE to CPU message box status."]
        #[must_use]
        #[inline(always)]
        pub const fn h2cmfreef(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "SPE to CPU message box status."]
        #[inline(always)]
        pub const fn set_h2cmfreef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "HSP reset request."]
        #[must_use]
        #[inline(always)]
        pub const fn rstreqf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "HSP reset request."]
        #[inline(always)]
        pub const fn set_rstreqf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "BUFFx status."]
        #[must_use]
        #[inline(always)]
        pub const fn bufevtf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "BUFFx status."]
        #[inline(always)]
        pub const fn set_bufevtf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for SpeIsr {
        #[inline(always)]
        fn default() -> SpeIsr {
            SpeIsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SpeIsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SpeIsr")
                .field("c2hmrdyf", &self.c2hmrdyf())
                .field("h2cmfreef", &self.h2cmfreef())
                .field("rstreqf", &self.rstreqf())
                .field("bufevtf[0]", &self.bufevtf(0usize))
                .field("bufevtf[1]", &self.bufevtf(1usize))
                .field("bufevtf[2]", &self.bufevtf(2usize))
                .field("bufevtf[3]", &self.bufevtf(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SpeIsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SpeIsr {{ c2hmrdyf: {=bool:?}, h2cmfreef: {=bool:?}, rstreqf: {=bool:?}, bufevtf[0]: {=bool:?}, bufevtf[1]: {=bool:?}, bufevtf[2]: {=bool:?}, bufevtf[3]: {=bool:?} }}",
                self.c2hmrdyf(),
                self.h2cmfreef(),
                self.rstreqf(),
                self.bufevtf(0usize),
                self.bufevtf(1usize),
                self.bufevtf(2usize),
                self.bufevtf(3usize)
            )
        }
    }
    #[doc = "HSP SPE version register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Speverr(pub u32);
    impl Speverr {
        #[doc = "SPE version."]
        #[must_use]
        #[inline(always)]
        pub const fn spever(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "SPE version."]
        #[inline(always)]
        pub const fn set_spever(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
        #[doc = "Product ID number."]
        #[must_use]
        #[inline(always)]
        pub const fn prodid(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Product ID number."]
        #[inline(always)]
        pub const fn set_prodid(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Speverr {
        #[inline(always)]
        fn default() -> Speverr {
            Speverr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Speverr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Speverr")
                .field("spever", &self.spever())
                .field("prodid", &self.prodid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Speverr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Speverr {{ spever: {=u32:?}, prodid: {=u8:?} }}",
                self.spever(),
                self.prodid()
            )
        }
    }
    #[doc = "HSP task comparator unit register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tcucfgr(pub u32);
    impl Tcucfgr {
        #[doc = "Task compare x."]
        #[must_use]
        #[inline(always)]
        pub const fn tskcmp(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            let val = (self.0 >> offs) & 0x3f;
            val as u8
        }
        #[doc = "Task compare x."]
        #[inline(always)]
        pub const fn set_tskcmp(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            self.0 = (self.0 & !(0x3f << offs)) | (((val as u32) & 0x3f) << offs);
        }
        #[doc = "Task comparator x enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tcen(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 7usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Task comparator x enable."]
        #[inline(always)]
        pub const fn set_tcen(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 7usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Tcucfgr {
        #[inline(always)]
        fn default() -> Tcucfgr {
            Tcucfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Tcucfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tcucfgr")
                .field("tskcmp[0]", &self.tskcmp(0usize))
                .field("tskcmp[1]", &self.tskcmp(1usize))
                .field("tskcmp[2]", &self.tskcmp(2usize))
                .field("tskcmp[3]", &self.tskcmp(3usize))
                .field("tcen[0]", &self.tcen(0usize))
                .field("tcen[1]", &self.tcen(1usize))
                .field("tcen[2]", &self.tcen(2usize))
                .field("tcen[3]", &self.tcen(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tcucfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tcucfgr {{ tskcmp[0]: {=u8:?}, tskcmp[1]: {=u8:?}, tskcmp[2]: {=u8:?}, tskcmp[3]: {=u8:?}, tcen[0]: {=bool:?}, tcen[1]: {=bool:?}, tcen[2]: {=bool:?}, tcen[3]: {=bool:?} }}",
                self.tskcmp(0usize),
                self.tskcmp(1usize),
                self.tskcmp(2usize),
                self.tskcmp(3usize),
                self.tcen(0usize),
                self.tcen(1usize),
                self.tcen(2usize),
                self.tcen(3usize)
            )
        }
    }
    #[doc = "HSP task overlap control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tovlpcr(pub u32);
    impl Tovlpcr {
        #[doc = "Task overlap enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tovlpen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Task overlap enable."]
        #[inline(always)]
        pub const fn set_tovlpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Lower task number value."]
        #[must_use]
        #[inline(always)]
        pub const fn ltnb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Lower task number value."]
        #[inline(always)]
        pub const fn set_ltnb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Higher task number value."]
        #[must_use]
        #[inline(always)]
        pub const fn htnb(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x3f;
            val as u8
        }
        #[doc = "Higher task number value."]
        #[inline(always)]
        pub const fn set_htnb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Tovlpcr {
        #[inline(always)]
        fn default() -> Tovlpcr {
            Tovlpcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Tovlpcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tovlpcr")
                .field("tovlpen", &self.tovlpen())
                .field("ltnb", &self.ltnb())
                .field("htnb", &self.htnb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tovlpcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tovlpcr {{ tovlpen: {=bool:?}, ltnb: {=u8:?}, htnb: {=u8:?} }}",
                self.tovlpen(),
                self.ltnb(),
                self.htnb()
            )
        }
    }
    #[doc = "HSP TRGIN configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Trgincfgr(pub u32);
    impl Trgincfgr {
        #[doc = "Polarity selection for TRGINx."]
        #[must_use]
        #[inline(always)]
        pub const fn trgpol(&self, n: usize) -> super::vals::Trgpol {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Trgpol::from_bits(val as u8)
        }
        #[doc = "Polarity selection for TRGINx."]
        #[inline(always)]
        pub const fn set_trgpol(&mut self, n: usize, val: super::vals::Trgpol) {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
    }
    impl Default for Trgincfgr {
        #[inline(always)]
        fn default() -> Trgincfgr {
            Trgincfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Trgincfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Trgincfgr")
                .field("trgpol[0]", &self.trgpol(0usize))
                .field("trgpol[1]", &self.trgpol(1usize))
                .field("trgpol[2]", &self.trgpol(2usize))
                .field("trgpol[3]", &self.trgpol(3usize))
                .field("trgpol[4]", &self.trgpol(4usize))
                .field("trgpol[5]", &self.trgpol(5usize))
                .field("trgpol[6]", &self.trgpol(6usize))
                .field("trgpol[7]", &self.trgpol(7usize))
                .field("trgpol[8]", &self.trgpol(8usize))
                .field("trgpol[9]", &self.trgpol(9usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Trgincfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Trgincfgr {{ trgpol[0]: {:?}, trgpol[1]: {:?}, trgpol[2]: {:?}, trgpol[3]: {:?}, trgpol[4]: {:?}, trgpol[5]: {:?}, trgpol[6]: {:?}, trgpol[7]: {:?}, trgpol[8]: {:?}, trgpol[9]: {:?} }}",
                self.trgpol(0usize),
                self.trgpol(1usize),
                self.trgpol(2usize),
                self.trgpol(3usize),
                self.trgpol(4usize),
                self.trgpol(5usize),
                self.trgpol(6usize),
                self.trgpol(7usize),
                self.trgpol(8usize),
                self.trgpol(9usize)
            )
        }
    }
    #[doc = "HSP TRGIN input selection register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Trginselr(pub u32);
    impl Trginselr {
        #[doc = "Input trigger selection for TRGIN 4*x+n (TRGINSELR\\[2\\]
has only TRGIN8 and TRGIN9)."]
        #[must_use]
        #[inline(always)]
        pub const fn trgsel(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            let val = (self.0 >> offs) & 0x3f;
            val as u8
        }
        #[doc = "Input trigger selection for TRGIN 4*x+n (TRGINSELR\\[2\\]
has only TRGIN8 and TRGIN9)."]
        #[inline(always)]
        pub const fn set_trgsel(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            self.0 = (self.0 & !(0x3f << offs)) | (((val as u32) & 0x3f) << offs);
        }
    }
    impl Default for Trginselr {
        #[inline(always)]
        fn default() -> Trginselr {
            Trginselr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Trginselr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Trginselr")
                .field("trgsel[0]", &self.trgsel(0usize))
                .field("trgsel[1]", &self.trgsel(1usize))
                .field("trgsel[2]", &self.trgsel(2usize))
                .field("trgsel[3]", &self.trgsel(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Trginselr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Trginselr {{ trgsel[0]: {=u8:?}, trgsel[1]: {=u8:?}, trgsel[2]: {=u8:?}, trgsel[3]: {=u8:?} }}",
                self.trgsel(0usize),
                self.trgsel(1usize),
                self.trgsel(2usize),
                self.trgsel(3usize)
            )
        }
    }
    #[doc = "HSP TRGO configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Trgocfgr(pub u32);
    impl Trgocfgr {
        #[doc = "Trigger source selection for hsp_trgo\\[x\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn trgosrc(&self, n: usize) -> super::vals::Trgosrc {
            assert!(n < 4usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x03;
            super::vals::Trgosrc::from_bits(val as u8)
        }
        #[doc = "Trigger source selection for hsp_trgo\\[x\\]."]
        #[inline(always)]
        pub const fn set_trgosrc(&mut self, n: usize, val: super::vals::Trgosrc) {
            assert!(n < 4usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
    }
    impl Default for Trgocfgr {
        #[inline(always)]
        fn default() -> Trgocfgr {
            Trgocfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Trgocfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Trgocfgr")
                .field("trgosrc[0]", &self.trgosrc(0usize))
                .field("trgosrc[1]", &self.trgosrc(1usize))
                .field("trgosrc[2]", &self.trgosrc(2usize))
                .field("trgosrc[3]", &self.trgosrc(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Trgocfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Trgocfgr {{ trgosrc[0]: {:?}, trgosrc[1]: {:?}, trgosrc[2]: {:?}, trgosrc[3]: {:?} }}",
                self.trgosrc(0usize),
                self.trgosrc(1usize),
                self.trgosrc(2usize),
                self.trgosrc(3usize)
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Barb {
        #[doc = "Max arbitration latency is 16 cycles."]
        Latency16 = 0x0,
        #[doc = "Max arbitration latency is 8 cycles."]
        Latency8 = 0x01,
        #[doc = "Max arbitration latency is 4 cycles."]
        Latency4 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Barb {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Barb {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Barb {
        #[inline(always)]
        fn from(val: u8) -> Barb {
            Barb::from_bits(val)
        }
    }
    impl From<Barb> for u8 {
        #[inline(always)]
        fn from(val: Barb) -> u8 {
            Barb::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bstat {
        #[doc = "Default value after reset."]
        Reset = 0x0,
        #[doc = "Firmware waits for the FW_INIT command."]
        WaitFwInit = 0x01,
        #[doc = "Firmware started."]
        FwStarted = 0x02,
        #[doc = "Firmware is in RUN phase."]
        Run = 0x03,
        #[doc = "Firmware is recording a processing list."]
        Recording = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Firmware is in CFGFAIL state."]
        CfgFail = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Bstat {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bstat {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bstat {
        #[inline(always)]
        fn from(val: u8) -> Bstat {
            Bstat::from_bits(val)
        }
    }
    impl From<Bstat> for u8 {
        #[inline(always)]
        fn from(val: Bstat) -> u8 {
            Bstat::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Buffdir {
        #[doc = "Written by the CPU and read by the HSP."]
        C2h = 0x0,
        #[doc = "Written by the HSP and read by the CPU."]
        H2c = 0x01,
    }
    impl Buffdir {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Buffdir {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Buffdir {
        #[inline(always)]
        fn from(val: u8) -> Buffdir {
            Buffdir::from_bits(val)
        }
    }
    impl From<Buffdir> for u8 {
        #[inline(always)]
        fn from(val: Buffdir) -> u8 {
            Buffdir::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Capmod {
        #[doc = "Capture function is disabled."]
        Disable = 0x0,
        #[doc = "Capture every time the SPE breaks."]
        Break = 0x01,
        #[doc = "Capture every time the task number changes."]
        TaskChange = 0x02,
        #[doc = "Capture every time the processing function number changes."]
        PfctChange = 0x03,
    }
    impl Capmod {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Capmod {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Capmod {
        #[inline(always)]
        fn from(val: u8) -> Capmod {
            Capmod::from_bits(val)
        }
    }
    impl From<Capmod> for u8 {
        #[inline(always)]
        fn from(val: Capmod) -> u8 {
            Capmod::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cdrlck {
        #[doc = "CRAM and DRAM are accessible for read and write."]
        Unlocked = 0x0,
        #[doc = "CRAM and DRAM are write protected, but can be read."]
        WriteLocked = 0x01,
        #[doc = "CRAM and DRAM are read and write protected."]
        ReadWriteLocked = 0x02,
        #[doc = "CRAM and DRAM are read and write protected."]
        ReadWriteLockedAlt = 0x03,
    }
    impl Cdrlck {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cdrlck {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cdrlck {
        #[inline(always)]
        fn from(val: u8) -> Cdrlck {
            Cdrlck::from_bits(val)
        }
    }
    impl From<Cdrlck> for u8 {
        #[inline(always)]
        fn from(val: Cdrlck) -> u8 {
            Cdrlck::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Essrc {
        #[doc = "tsk_cmp\\[0\\]
selected as synchronization source."]
        TskCmp0 = 0x0,
        #[doc = "tsk_cmp\\[1\\]
selected as synchronization source."]
        TskCmp1 = 0x01,
        #[doc = "tsk_cmp\\[2\\]
selected as synchronization source."]
        TskCmp2 = 0x02,
        #[doc = "tsk_cmp\\[3\\]
selected as synchronization source."]
        TskCmp3 = 0x03,
    }
    impl Essrc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Essrc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Essrc {
        #[inline(always)]
        fn from(val: u8) -> Essrc {
            Essrc::from_bits(val)
        }
    }
    impl From<Essrc> for u8 {
        #[inline(always)]
        fn from(val: Essrc) -> u8 {
            Essrc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Presc {
        Div1 = 0x0,
        Div2 = 0x01,
        Div4 = 0x02,
        Div8 = 0x03,
        Div16 = 0x04,
        Div32 = 0x05,
        Div64 = 0x06,
        Div128 = 0x07,
        Div256 = 0x08,
        Div512 = 0x09,
        Div1024 = 0x0a,
        Div2048 = 0x0b,
        Div4096 = 0x0c,
        Div8192 = 0x0d,
        Div16384 = 0x0e,
        Div32768 = 0x0f,
        _RESERVED_10 = 0x10,
        _RESERVED_11 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
    }
    impl Presc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Presc {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Presc {
        #[inline(always)]
        fn from(val: u8) -> Presc {
            Presc::from_bits(val)
        }
    }
    impl From<Presc> for u8 {
        #[inline(always)]
        fn from(val: Presc) -> u8 {
            Presc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Snpsel {
        #[doc = "Outputs are disabled."]
        Disable = 0x0,
        #[doc = "Selects signal set 1."]
        Set1 = 0x01,
        #[doc = "Selects signal set 2."]
        Set2 = 0x02,
        #[doc = "Selects signal set 3."]
        Set3 = 0x03,
        #[doc = "Selects signal set 4."]
        Set4 = 0x04,
        #[doc = "Selects signal set 5."]
        Set5 = 0x05,
        #[doc = "Selects signal set 6."]
        Set6 = 0x06,
        #[doc = "Selects signal set 7."]
        Set7 = 0x07,
    }
    impl Snpsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Snpsel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Snpsel {
        #[inline(always)]
        fn from(val: u8) -> Snpsel {
            Snpsel::from_bits(val)
        }
    }
    impl From<Snpsel> for u8 {
        #[inline(always)]
        fn from(val: Snpsel) -> u8 {
            Snpsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Trgosrc {
        #[doc = "hsp_trgo\\[x\\]
disabled."]
        Disable = 0x0,
        #[doc = "buff_trgo\\[x\\]
selected as trigger source."]
        Buff = 0x01,
        #[doc = "spe_trgo\\[x\\]
selected as trigger source."]
        Spe = 0x02,
        #[doc = "tsc_trgo selected as trigger source."]
        Tsc = 0x03,
    }
    impl Trgosrc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Trgosrc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Trgosrc {
        #[inline(always)]
        fn from(val: u8) -> Trgosrc {
            Trgosrc::from_bits(val)
        }
    }
    impl From<Trgosrc> for u8 {
        #[inline(always)]
        fn from(val: Trgosrc) -> u8 {
            Trgosrc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Trgpol {
        #[doc = "TRGINx triggers on rising edge."]
        Rising = 0x0,
        #[doc = "TRGINx triggers on falling edge."]
        Falling = 0x01,
    }
    impl Trgpol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Trgpol {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Trgpol {
        #[inline(always)]
        fn from(val: u8) -> Trgpol {
            Trgpol::from_bits(val)
        }
    }
    impl From<Trgpol> for u8 {
        #[inline(always)]
        fn from(val: Trgpol) -> u8 {
            Trgpol::to_bits(val)
        }
    }
}
