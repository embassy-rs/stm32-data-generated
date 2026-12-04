#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Public key accelerator (ECC scalar multiplication)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pka {
    ptr: *mut u8,
}
unsafe impl Send for Pka {}
unsafe impl Sync for Pka {}
impl Pka {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "PKA command and status register."]
    #[inline(always)]
    pub const fn csr(self) -> crate::common::Reg<regs::Csr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "PKA interrupt status register."]
    #[inline(always)]
    pub const fn isr(self) -> crate::common::Reg<regs::Isr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "PKA interrupt enable register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "PKA internal memory."]
    #[inline(always)]
    pub const fn ram(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 256usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0400usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "PKA command and status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr(pub u32);
    impl Csr {
        #[doc = "PKA start processing command. Writing 1 starts the engine. This bit must be written back to zero before the end of the calculation."]
        #[must_use]
        #[inline(always)]
        pub const fn go(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PKA start processing command. Writing 1 starts the engine. This bit must be written back to zero before the end of the calculation."]
        #[inline(always)]
        pub const fn set_go(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "PKA readiness status. 0 - the PKA is still computing, 1 - the PKA is ready to start a new calculation."]
        #[must_use]
        #[inline(always)]
        pub const fn ready(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "PKA readiness status. 0 - the PKA is still computing, 1 - the PKA is ready to start a new calculation."]
        #[inline(always)]
        pub const fn set_ready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "PKA software reset. Writing 1 resets the PKA block, writing 0 releases the reset. The PKA RAM content is not changed."]
        #[must_use]
        #[inline(always)]
        pub const fn sft_rst(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "PKA software reset. Writing 1 resets the PKA block, writing 0 releases the reset. The PKA RAM content is not changed."]
        #[inline(always)]
        pub const fn set_sft_rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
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
                .field("go", &self.go())
                .field("ready", &self.ready())
                .field("sft_rst", &self.sft_rst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr {{ go: {=bool:?}, ready: {=bool:?}, sft_rst: {=bool:?} }}",
                self.go(),
                self.ready(),
                self.sft_rst()
            )
        }
    }
    #[doc = "PKA interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "READY interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ready_en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "READY interrupt enable."]
        #[inline(always)]
        pub const fn set_ready_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "RAM access error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ramerr_en(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "RAM access error interrupt enable."]
        #[inline(always)]
        pub const fn set_ramerr_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "AHB address error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn adderr_en(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "AHB address error interrupt enable."]
        #[inline(always)]
        pub const fn set_adderr_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Ien {
        #[inline(always)]
        fn default() -> Ien {
            Ien(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ien {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ien")
                .field("ready_en", &self.ready_en())
                .field("ramerr_en", &self.ramerr_en())
                .field("adderr_en", &self.adderr_en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ ready_en: {=bool:?}, ramerr_en: {=bool:?}, adderr_en: {=bool:?} }}",
                self.ready_en(),
                self.ramerr_en(),
                self.adderr_en()
            )
        }
    }
    #[doc = "PKA interrupt status register. To clear a pending interrupt, write 1 then 0 to the corresponding bit."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Isr(pub u32);
    impl Isr {
        #[doc = "PKA process ending interrupt. Set when PKA_CSR.READY rises."]
        #[must_use]
        #[inline(always)]
        pub const fn proc_end(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PKA process ending interrupt. Set when PKA_CSR.READY rises."]
        #[inline(always)]
        pub const fn set_proc_end(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "RAM read/write access error interrupt (PKA RAM accessed while the PKA was computing)."]
        #[must_use]
        #[inline(always)]
        pub const fn ram_err(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "RAM read/write access error interrupt (PKA RAM accessed while the PKA was computing)."]
        #[inline(always)]
        pub const fn set_ram_err(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "AHB address error interrupt (PKA RAM accessed in an unmapped address range)."]
        #[must_use]
        #[inline(always)]
        pub const fn add_err(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "AHB address error interrupt (PKA RAM accessed in an unmapped address range)."]
        #[inline(always)]
        pub const fn set_add_err(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Isr {
        #[inline(always)]
        fn default() -> Isr {
            Isr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Isr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Isr")
                .field("proc_end", &self.proc_end())
                .field("ram_err", &self.ram_err())
                .field("add_err", &self.add_err())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Isr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Isr {{ proc_end: {=bool:?}, ram_err: {=bool:?}, add_err: {=bool:?} }}",
                self.proc_end(),
                self.ram_err(),
                self.add_err()
            )
        }
    }
}
