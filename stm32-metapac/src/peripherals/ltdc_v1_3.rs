#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Cluster LAYER%s."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Layer {
    ptr: *mut u8,
}
unsafe impl Send for Layer {}
unsafe impl Sync for Layer {}
impl Layer {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Layer x configuration 0 register."]
    #[inline(always)]
    pub const fn c0r(self) -> crate::common::Reg<regs::C0r, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Layer x configuration 1 register."]
    #[inline(always)]
    pub const fn c1r(self) -> crate::common::Reg<regs::C1r, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Layer x reload control register."]
    #[inline(always)]
    pub const fn rcr(self) -> crate::common::Reg<regs::Rcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Layer x control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Layer x window horizontal position configuration register."]
    #[inline(always)]
    pub const fn whpcr(self) -> crate::common::Reg<regs::Whpcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Layer x window vertical position configuration register."]
    #[inline(always)]
    pub const fn wvpcr(self) -> crate::common::Reg<regs::Wvpcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Layer x color keying configuration register."]
    #[inline(always)]
    pub const fn ckcr(self) -> crate::common::Reg<regs::Ckcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Layer x pixel format configuration register."]
    #[inline(always)]
    pub const fn pfcr(self) -> crate::common::Reg<regs::Pfcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Layer x constant alpha configuration register."]
    #[inline(always)]
    pub const fn cacr(self) -> crate::common::Reg<regs::Cacr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Layer x default color configuration register."]
    #[inline(always)]
    pub const fn dccr(self) -> crate::common::Reg<regs::Dccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Layer x blending factors configuration register."]
    #[inline(always)]
    pub const fn bfcr(self) -> crate::common::Reg<regs::Bfcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Layer x burst length configuration register."]
    #[inline(always)]
    pub const fn blcr(self) -> crate::common::Reg<regs::Blcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Layer x planar configuration register."]
    #[inline(always)]
    pub const fn pcr(self) -> crate::common::Reg<regs::Pcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Layer x color frame buffer address register."]
    #[inline(always)]
    pub const fn cfbar(self) -> crate::common::Reg<regs::Cfbar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Layer x color frame buffer length register."]
    #[inline(always)]
    pub const fn cfblr(self) -> crate::common::Reg<regs::Cfblr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Layer x color frame buffer line number register."]
    #[inline(always)]
    pub const fn cfblnr(self) -> crate::common::Reg<regs::Cfblnr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Layer x CLUT write register."]
    #[inline(always)]
    pub const fn clutwr(self) -> crate::common::Reg<regs::Clutwr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Layer x conversion YCbCr RGB 0 register."]
    #[inline(always)]
    pub const fn cyr0r(self) -> crate::common::Reg<regs::Cyr0r, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "Layer x conversion YCbCr RGB 1 register."]
    #[inline(always)]
    pub const fn cyr1r(self) -> crate::common::Reg<regs::Cyr1r, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "Layer x flexible pixel format 0 register."]
    #[inline(always)]
    pub const fn fpf0r(self) -> crate::common::Reg<regs::Fpf0r, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
    #[doc = "Layer x flexible pixel format 1 register."]
    #[inline(always)]
    pub const fn fpf1r(self) -> crate::common::Reg<regs::Fpf1r, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
}
#[doc = "LCD-TFT controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ltdc {
    ptr: *mut u8,
}
unsafe impl Send for Ltdc {}
unsafe impl Sync for Ltdc {}
impl Ltdc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "LTDC synchronization size configuration register."]
    #[inline(always)]
    pub const fn sscr(self) -> crate::common::Reg<regs::Sscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "LTDC back porch configuration register."]
    #[inline(always)]
    pub const fn bpcr(self) -> crate::common::Reg<regs::Bpcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "LTDC active width configuration register."]
    #[inline(always)]
    pub const fn awcr(self) -> crate::common::Reg<regs::Awcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "LTDC total width configuration register."]
    #[inline(always)]
    pub const fn twcr(self) -> crate::common::Reg<regs::Twcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "LTDC global control register."]
    #[inline(always)]
    pub const fn gcr(self) -> crate::common::Reg<regs::Gcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "LTDC global configuration 1 register."]
    #[inline(always)]
    pub const fn gc1r(self) -> crate::common::Reg<regs::Gc1r, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "LTDC global configuration 2 register."]
    #[inline(always)]
    pub const fn gc2r(self) -> crate::common::Reg<regs::Gc2r, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "LTDC shadow reload configuration register."]
    #[inline(always)]
    pub const fn srcr(self) -> crate::common::Reg<regs::Srcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "LTDC gamma correction configuration register."]
    #[inline(always)]
    pub const fn gccr(self) -> crate::common::Reg<regs::Gccr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "LTDC background color configuration register."]
    #[inline(always)]
    pub const fn bccr(self) -> crate::common::Reg<regs::Bccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "LTDC interrupt enable register."]
    #[inline(always)]
    pub const fn ier(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "LTDC interrupt status register."]
    #[inline(always)]
    pub const fn isr(self) -> crate::common::Reg<regs::Isr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "LTDC interrupt clear register."]
    #[inline(always)]
    pub const fn icr(self) -> crate::common::Reg<regs::Icr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Line interrupt position configuration register."]
    #[inline(always)]
    pub const fn lipcr(self) -> crate::common::Reg<regs::Lipcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "LTDC current position status register."]
    #[inline(always)]
    pub const fn cpsr(self) -> crate::common::Reg<regs::Cpsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "LTDC current display status register."]
    #[inline(always)]
    pub const fn cdsr(self) -> crate::common::Reg<regs::Cdsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "LTDC external display control register."]
    #[inline(always)]
    pub const fn edcr(self) -> crate::common::Reg<regs::Edcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "LTDC interrupt enable register 2."]
    #[inline(always)]
    pub const fn ier2(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "LTDC interrupt status register 2."]
    #[inline(always)]
    pub const fn isr2(self) -> crate::common::Reg<regs::Isr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "LTDC interrupt clear register 2."]
    #[inline(always)]
    pub const fn icr2(self) -> crate::common::Reg<regs::Icr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "Line interrupt position configuration register 2."]
    #[inline(always)]
    pub const fn lipcr2(self) -> crate::common::Reg<regs::Lipcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "LTDC expected CRC register."]
    #[inline(always)]
    pub const fn ecrcr(self) -> crate::common::Reg<regs::Ecrcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "LTDC computed CRC register."]
    #[inline(always)]
    pub const fn ccrcr(self) -> crate::common::Reg<regs::Ccrcr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
    #[doc = "LTDC FIFO underrun threshold register."]
    #[inline(always)]
    pub const fn futr(self) -> crate::common::Reg<regs::Futr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "Cluster LAYER%s."]
    #[inline(always)]
    pub const fn layer(self, n: usize) -> Layer {
        assert!(n < 2usize);
        unsafe { Layer::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 256usize) as _) }
    }
    #[doc = "Layer 1 auxiliary frame buffer address 0 register."]
    #[inline(always)]
    pub const fn l1afba0r(self) -> crate::common::Reg<regs::Afba0r, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0140usize) as _) }
    }
    #[doc = "Layer 1 auxiliary frame buffer address 1 register."]
    #[inline(always)]
    pub const fn l1afba1r(self) -> crate::common::Reg<regs::Afba1r, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0144usize) as _) }
    }
    #[doc = "Layer 1 auxiliary frame buffer length register."]
    #[inline(always)]
    pub const fn l1afblr(self) -> crate::common::Reg<regs::Afblr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0148usize) as _) }
    }
    #[doc = "Layer 1 auxiliary frame buffer line number register."]
    #[inline(always)]
    pub const fn l1afblnr(self) -> crate::common::Reg<regs::Afblnr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x014cusize) as _) }
    }
}
pub mod regs {
    #[doc = "Layer 1 auxiliary frame buffer address 0 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Afba0r(pub u32);
    impl Afba0r {
        #[doc = "Frame buffer start address."]
        #[must_use]
        #[inline(always)]
        pub const fn afbadd0(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Frame buffer start address."]
        #[inline(always)]
        pub const fn set_afbadd0(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Afba0r {
        #[inline(always)]
        fn default() -> Afba0r {
            Afba0r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Afba0r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Afba0r").field("afbadd0", &self.afbadd0()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Afba0r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Afba0r {{ afbadd0: {=u32:?} }}", self.afbadd0())
        }
    }
    #[doc = "Layer 1 auxiliary frame buffer address 1 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Afba1r(pub u32);
    impl Afba1r {
        #[doc = "Auxiliary frame buffer start address."]
        #[must_use]
        #[inline(always)]
        pub const fn afbadd1(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Auxiliary frame buffer start address."]
        #[inline(always)]
        pub const fn set_afbadd1(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Afba1r {
        #[inline(always)]
        fn default() -> Afba1r {
            Afba1r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Afba1r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Afba1r").field("afbadd1", &self.afbadd1()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Afba1r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Afba1r {{ afbadd1: {=u32:?} }}", self.afbadd1())
        }
    }
    #[doc = "Layer 1 auxiliary frame buffer line number register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Afblnr(pub u32);
    impl Afblnr {
        #[doc = "Auxiliary frame buffer line number."]
        #[must_use]
        #[inline(always)]
        pub const fn afblnbr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Auxiliary frame buffer line number."]
        #[inline(always)]
        pub const fn set_afblnbr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Afblnr {
        #[inline(always)]
        fn default() -> Afblnr {
            Afblnr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Afblnr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Afblnr").field("afblnbr", &self.afblnbr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Afblnr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Afblnr {{ afblnbr: {=u16:?} }}", self.afblnbr())
        }
    }
    #[doc = "Layer 1 auxiliary frame buffer length register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Afblr(pub u32);
    impl Afblr {
        #[doc = "Auxiliary frame buffer line length."]
        #[must_use]
        #[inline(always)]
        pub const fn afbll(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Auxiliary frame buffer line length."]
        #[inline(always)]
        pub const fn set_afbll(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
        #[doc = "Auxiliary frame buffer pitch in bytes. Signed (two's complement): negative values read the buffer from bottom to top."]
        #[must_use]
        #[inline(always)]
        pub const fn afbp(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x7fff;
            val as u16
        }
        #[doc = "Auxiliary frame buffer pitch in bytes. Signed (two's complement): negative values read the buffer from bottom to top."]
        #[inline(always)]
        pub const fn set_afbp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x7fff << 16usize)) | (((val as u32) & 0x7fff) << 16usize);
        }
    }
    impl Default for Afblr {
        #[inline(always)]
        fn default() -> Afblr {
            Afblr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Afblr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Afblr")
                .field("afbll", &self.afbll())
                .field("afbp", &self.afbp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Afblr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Afblr {{ afbll: {=u16:?}, afbp: {=u16:?} }}",
                self.afbll(),
                self.afbp()
            )
        }
    }
    #[doc = "LTDC active width configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Awcr(pub u32);
    impl Awcr {
        #[doc = "Accumulated active height (in units of horizontal scan line)."]
        #[must_use]
        #[inline(always)]
        pub const fn aah(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Accumulated active height (in units of horizontal scan line)."]
        #[inline(always)]
        pub const fn set_aah(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Accumulated active width (in units of pixel clock period)."]
        #[must_use]
        #[inline(always)]
        pub const fn aaw(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Accumulated active width (in units of pixel clock period)."]
        #[inline(always)]
        pub const fn set_aaw(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Awcr {
        #[inline(always)]
        fn default() -> Awcr {
            Awcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Awcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Awcr")
                .field("aah", &self.aah())
                .field("aaw", &self.aaw())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Awcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Awcr {{ aah: {=u16:?}, aaw: {=u16:?} }}", self.aah(), self.aaw())
        }
    }
    #[doc = "LTDC background color configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bccr(pub u32);
    impl Bccr {
        #[doc = "Background color blue value."]
        #[must_use]
        #[inline(always)]
        pub const fn bcblue(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Background color blue value."]
        #[inline(always)]
        pub const fn set_bcblue(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Background color green value."]
        #[must_use]
        #[inline(always)]
        pub const fn bcgreen(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Background color green value."]
        #[inline(always)]
        pub const fn set_bcgreen(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Background color red value."]
        #[must_use]
        #[inline(always)]
        pub const fn bcred(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Background color red value."]
        #[inline(always)]
        pub const fn set_bcred(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
    }
    impl Default for Bccr {
        #[inline(always)]
        fn default() -> Bccr {
            Bccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bccr")
                .field("bcblue", &self.bcblue())
                .field("bcgreen", &self.bcgreen())
                .field("bcred", &self.bcred())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bccr {{ bcblue: {=u8:?}, bcgreen: {=u8:?}, bcred: {=u8:?} }}",
                self.bcblue(),
                self.bcgreen(),
                self.bcred()
            )
        }
    }
    #[doc = "Layer x blending factors configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bfcr(pub u32);
    impl Bfcr {
        #[doc = "Blending factor 2."]
        #[must_use]
        #[inline(always)]
        pub const fn bf2(&self) -> super::vals::Bf2 {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Bf2::from_bits(val as u8)
        }
        #[doc = "Blending factor 2."]
        #[inline(always)]
        pub const fn set_bf2(&mut self, val: super::vals::Bf2) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Blending factor 1."]
        #[must_use]
        #[inline(always)]
        pub const fn bf1(&self) -> super::vals::Bf1 {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Bf1::from_bits(val as u8)
        }
        #[doc = "Blending factor 1."]
        #[inline(always)]
        pub const fn set_bf1(&mut self, val: super::vals::Bf1) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "Blending order."]
        #[must_use]
        #[inline(always)]
        pub const fn bor(&self) -> super::vals::Bor {
            let val = (self.0 >> 16usize) & 0x01;
            super::vals::Bor::from_bits(val as u8)
        }
        #[doc = "Blending order."]
        #[inline(always)]
        pub const fn set_bor(&mut self, val: super::vals::Bor) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val.to_bits() as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Bfcr {
        #[inline(always)]
        fn default() -> Bfcr {
            Bfcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bfcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bfcr")
                .field("bf2", &self.bf2())
                .field("bf1", &self.bf1())
                .field("bor", &self.bor())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bfcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bfcr {{ bf2: {:?}, bf1: {:?}, bor: {:?} }}",
                self.bf2(),
                self.bf1(),
                self.bor()
            )
        }
    }
    #[doc = "Layer x burst length configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Blcr(pub u32);
    impl Blcr {
        #[doc = "Burst length in 64-bit words. 0x00: 16-word burst (maximum), 0x01..0x10: 1- to 16-word burst."]
        #[must_use]
        #[inline(always)]
        pub const fn bl(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "Burst length in 64-bit words. 0x00: 16-word burst (maximum), 0x01..0x10: 1- to 16-word burst."]
        #[inline(always)]
        pub const fn set_bl(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
    }
    impl Default for Blcr {
        #[inline(always)]
        fn default() -> Blcr {
            Blcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Blcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Blcr").field("bl", &self.bl()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Blcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Blcr {{ bl: {=u8:?} }}", self.bl())
        }
    }
    #[doc = "LTDC back porch configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bpcr(pub u32);
    impl Bpcr {
        #[doc = "Accumulated vertical back porch (in units of horizontal scan line)."]
        #[must_use]
        #[inline(always)]
        pub const fn avbp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Accumulated vertical back porch (in units of horizontal scan line)."]
        #[inline(always)]
        pub const fn set_avbp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Accumulated horizontal back porch (in units of pixel clock period)."]
        #[must_use]
        #[inline(always)]
        pub const fn ahbp(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Accumulated horizontal back porch (in units of pixel clock period)."]
        #[inline(always)]
        pub const fn set_ahbp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Bpcr {
        #[inline(always)]
        fn default() -> Bpcr {
            Bpcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bpcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bpcr")
                .field("avbp", &self.avbp())
                .field("ahbp", &self.ahbp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bpcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Bpcr {{ avbp: {=u16:?}, ahbp: {=u16:?} }}", self.avbp(), self.ahbp())
        }
    }
    #[doc = "Layer x configuration 0 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct C0r(pub u32);
    impl C0r {
        #[doc = "Color key transparency ability."]
        #[must_use]
        #[inline(always)]
        pub const fn ckta(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Color key transparency ability."]
        #[inline(always)]
        pub const fn set_ckta(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Color frame buffer duplication ability."]
        #[must_use]
        #[inline(always)]
        pub const fn cfbda(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Color frame buffer duplication ability."]
        #[inline(always)]
        pub const fn set_cfbda(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Color frame buffer pitch ability."]
        #[must_use]
        #[inline(always)]
        pub const fn cfbpa(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Color frame buffer pitch ability."]
        #[inline(always)]
        pub const fn set_cfbpa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Alpha plane ability."]
        #[must_use]
        #[inline(always)]
        pub const fn apa(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Alpha plane ability."]
        #[inline(always)]
        pub const fn set_apa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Default color programmability."]
        #[must_use]
        #[inline(always)]
        pub const fn dcp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Default color programmability."]
        #[inline(always)]
        pub const fn set_dcp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Windowing ability."]
        #[must_use]
        #[inline(always)]
        pub const fn wina(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Windowing ability."]
        #[inline(always)]
        pub const fn set_wina(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CLUT ability."]
        #[must_use]
        #[inline(always)]
        pub const fn cluta(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "CLUT ability."]
        #[inline(always)]
        pub const fn set_cluta(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Color key replace ability."]
        #[must_use]
        #[inline(always)]
        pub const fn ckra(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Color key replace ability."]
        #[inline(always)]
        pub const fn set_ckra(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Blending factor 2, ability for: 1.0."]
        #[must_use]
        #[inline(always)]
        pub const fn f21(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 2, ability for: 1.0."]
        #[inline(always)]
        pub const fn set_f21(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Blending factor 2, ability for: 0.0."]
        #[must_use]
        #[inline(always)]
        pub const fn f20(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 2, ability for: 0.0."]
        #[inline(always)]
        pub const fn set_f20(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Blending factor 2, ability for: pixel_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f2p(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 2, ability for: pixel_alpha."]
        #[inline(always)]
        pub const fn set_f2p(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Blending factor 2, ability for: 1.0 - pixel_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f21p(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 2, ability for: 1.0 - pixel_alpha."]
        #[inline(always)]
        pub const fn set_f21p(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Blending factor 2, ability for: constant_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f2c(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 2, ability for: constant_alpha."]
        #[inline(always)]
        pub const fn set_f2c(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Blending factor 2, ability for: 1.0 - constant_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f21c(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 2, ability for: 1.0 - constant_alpha."]
        #[inline(always)]
        pub const fn set_f21c(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Blending factor 2, ability for: pixel_alpha * constant_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f2pc(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 2, ability for: pixel_alpha * constant_alpha."]
        #[inline(always)]
        pub const fn set_f2pc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Blending factor 2, ability for: 1.0 - (pixel_alpha * constant_alpha)."]
        #[must_use]
        #[inline(always)]
        pub const fn f21pc(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 2, ability for: 1.0 - (pixel_alpha * constant_alpha)."]
        #[inline(always)]
        pub const fn set_f21pc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Blending factor 1, ability for: 1.0."]
        #[must_use]
        #[inline(always)]
        pub const fn f11(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 1, ability for: 1.0."]
        #[inline(always)]
        pub const fn set_f11(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Blending factor 1,ability for: 0.0."]
        #[must_use]
        #[inline(always)]
        pub const fn f10(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 1,ability for: 0.0."]
        #[inline(always)]
        pub const fn set_f10(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Blending factor 1, ability for: pixel_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f1p(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 1, ability for: pixel_alpha."]
        #[inline(always)]
        pub const fn set_f1p(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Blending factor 1, ability for: 1.0 - pixel_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f11p(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 1, ability for: 1.0 - pixel_alpha."]
        #[inline(always)]
        pub const fn set_f11p(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Blending factor 1, ability for: constant_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f1c(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 1, ability for: constant_alpha."]
        #[inline(always)]
        pub const fn set_f1c(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Blending factor 1, ability for: 1.0 - constant_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f11c(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 1, ability for: 1.0 - constant_alpha."]
        #[inline(always)]
        pub const fn set_f11c(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Blending factor 1, ability for: pixel_alpha * constant_alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn f1pc(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 1, ability for: pixel_alpha * constant_alpha."]
        #[inline(always)]
        pub const fn set_f1pc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Blending factor 1, ability for: 1.0 - (pixel_alpha * constant_alpha)."]
        #[must_use]
        #[inline(always)]
        pub const fn f11pc(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Blending factor 1, ability for: 1.0 - (pixel_alpha * constant_alpha)."]
        #[inline(always)]
        pub const fn set_f11pc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Flexible pixel format, ability."]
        #[must_use]
        #[inline(always)]
        pub const fn ff(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Flexible pixel format, ability."]
        #[inline(always)]
        pub const fn set_ff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Pixel format, ability for RGB888."]
        #[must_use]
        #[inline(always)]
        pub const fn rgb888(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Pixel format, ability for RGB888."]
        #[inline(always)]
        pub const fn set_rgb888(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Pixel format, ability for BGR565."]
        #[must_use]
        #[inline(always)]
        pub const fn bgr565(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Pixel format, ability for BGR565."]
        #[inline(always)]
        pub const fn set_bgr565(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Pixel format, ability for RGB565."]
        #[must_use]
        #[inline(always)]
        pub const fn rgb565(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Pixel format, ability for RGB565."]
        #[inline(always)]
        pub const fn set_rgb565(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Pixel format, ability for BGRA8888."]
        #[must_use]
        #[inline(always)]
        pub const fn bgra8888(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Pixel format, ability for BGRA8888."]
        #[inline(always)]
        pub const fn set_bgra8888(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Pixel format, ability for RGBA8888."]
        #[must_use]
        #[inline(always)]
        pub const fn rgba8888(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Pixel format, ability for RGBA8888."]
        #[inline(always)]
        pub const fn set_rgba8888(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Pixel format, ability for ABGR8888."]
        #[must_use]
        #[inline(always)]
        pub const fn abgr8888(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Pixel format, ability for ABGR8888."]
        #[inline(always)]
        pub const fn set_abgr8888(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Pixel format, ability for ARGB8888."]
        #[must_use]
        #[inline(always)]
        pub const fn argb8888(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Pixel format, ability for ARGB8888."]
        #[inline(always)]
        pub const fn set_argb8888(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for C0r {
        #[inline(always)]
        fn default() -> C0r {
            C0r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for C0r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("C0r")
                .field("ckta", &self.ckta())
                .field("cfbda", &self.cfbda())
                .field("cfbpa", &self.cfbpa())
                .field("apa", &self.apa())
                .field("dcp", &self.dcp())
                .field("wina", &self.wina())
                .field("cluta", &self.cluta())
                .field("ckra", &self.ckra())
                .field("f21", &self.f21())
                .field("f20", &self.f20())
                .field("f2p", &self.f2p())
                .field("f21p", &self.f21p())
                .field("f2c", &self.f2c())
                .field("f21c", &self.f21c())
                .field("f2pc", &self.f2pc())
                .field("f21pc", &self.f21pc())
                .field("f11", &self.f11())
                .field("f10", &self.f10())
                .field("f1p", &self.f1p())
                .field("f11p", &self.f11p())
                .field("f1c", &self.f1c())
                .field("f11c", &self.f11c())
                .field("f1pc", &self.f1pc())
                .field("f11pc", &self.f11pc())
                .field("ff", &self.ff())
                .field("rgb888", &self.rgb888())
                .field("bgr565", &self.bgr565())
                .field("rgb565", &self.rgb565())
                .field("bgra8888", &self.bgra8888())
                .field("rgba8888", &self.rgba8888())
                .field("abgr8888", &self.abgr8888())
                .field("argb8888", &self.argb8888())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for C0r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "C0r {{ ckta: {=bool:?}, cfbda: {=bool:?}, cfbpa: {=bool:?}, apa: {=bool:?}, dcp: {=bool:?}, wina: {=bool:?}, cluta: {=bool:?}, ckra: {=bool:?}, f21: {=bool:?}, f20: {=bool:?}, f2p: {=bool:?}, f21p: {=bool:?}, f2c: {=bool:?}, f21c: {=bool:?}, f2pc: {=bool:?}, f21pc: {=bool:?}, f11: {=bool:?}, f10: {=bool:?}, f1p: {=bool:?}, f11p: {=bool:?}, f1c: {=bool:?}, f11c: {=bool:?}, f1pc: {=bool:?}, f11pc: {=bool:?}, ff: {=bool:?}, rgb888: {=bool:?}, bgr565: {=bool:?}, rgb565: {=bool:?}, bgra8888: {=bool:?}, rgba8888: {=bool:?}, abgr8888: {=bool:?}, argb8888: {=bool:?} }}",
                self.ckta(),
                self.cfbda(),
                self.cfbpa(),
                self.apa(),
                self.dcp(),
                self.wina(),
                self.cluta(),
                self.ckra(),
                self.f21(),
                self.f20(),
                self.f2p(),
                self.f21p(),
                self.f2c(),
                self.f21c(),
                self.f2pc(),
                self.f21pc(),
                self.f11(),
                self.f10(),
                self.f1p(),
                self.f11p(),
                self.f1c(),
                self.f11c(),
                self.f1pc(),
                self.f11pc(),
                self.ff(),
                self.rgb888(),
                self.bgr565(),
                self.rgb565(),
                self.bgra8888(),
                self.rgba8888(),
                self.abgr8888(),
                self.argb8888()
            )
        }
    }
    #[doc = "Layer x configuration 1 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct C1r(pub u32);
    impl C1r {
        #[doc = "YCbCr 422 interleaved ability for that layer."]
        #[must_use]
        #[inline(always)]
        pub const fn yia(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "YCbCr 422 interleaved ability for that layer."]
        #[inline(always)]
        pub const fn set_yia(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "YCbCr 420 semi-planar ability for that layer."]
        #[must_use]
        #[inline(always)]
        pub const fn yspa(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "YCbCr 420 semi-planar ability for that layer."]
        #[inline(always)]
        pub const fn set_yspa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "YCbCr 420 full-planar ability for that layer."]
        #[must_use]
        #[inline(always)]
        pub const fn yfpa(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "YCbCr 420 full-planar ability for that layer."]
        #[inline(always)]
        pub const fn set_yfpa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Scaling ability for that layer."]
        #[must_use]
        #[inline(always)]
        pub const fn sca(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Scaling ability for that layer."]
        #[inline(always)]
        pub const fn set_sca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for C1r {
        #[inline(always)]
        fn default() -> C1r {
            C1r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for C1r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("C1r")
                .field("yia", &self.yia())
                .field("yspa", &self.yspa())
                .field("yfpa", &self.yfpa())
                .field("sca", &self.sca())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for C1r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "C1r {{ yia: {=bool:?}, yspa: {=bool:?}, yfpa: {=bool:?}, sca: {=bool:?} }}",
                self.yia(),
                self.yspa(),
                self.yfpa(),
                self.sca()
            )
        }
    }
    #[doc = "Layer x constant alpha configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cacr(pub u32);
    impl Cacr {
        #[doc = "Constant alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn consta(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Constant alpha."]
        #[inline(always)]
        pub const fn set_consta(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Cacr {
        #[inline(always)]
        fn default() -> Cacr {
            Cacr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cacr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cacr").field("consta", &self.consta()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cacr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cacr {{ consta: {=u8:?} }}", self.consta())
        }
    }
    #[doc = "LTDC computed CRC register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccrcr(pub u32);
    impl Ccrcr {
        #[doc = "Computed CRC of frame."]
        #[must_use]
        #[inline(always)]
        pub const fn ccrc(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Computed CRC of frame."]
        #[inline(always)]
        pub const fn set_ccrc(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Ccrcr {
        #[inline(always)]
        fn default() -> Ccrcr {
            Ccrcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccrcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccrcr").field("ccrc", &self.ccrc()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccrcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ccrcr {{ ccrc: {=u16:?} }}", self.ccrc())
        }
    }
    #[doc = "LTDC current display status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cdsr(pub u32);
    impl Cdsr {
        #[doc = "Vertical data enable display status."]
        #[must_use]
        #[inline(always)]
        pub const fn vdes(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical data enable display status."]
        #[inline(always)]
        pub const fn set_vdes(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Horizontal data enable display status."]
        #[must_use]
        #[inline(always)]
        pub const fn hdes(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Horizontal data enable display status."]
        #[inline(always)]
        pub const fn set_hdes(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Vertical synchronization display status."]
        #[must_use]
        #[inline(always)]
        pub const fn vsyncs(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical synchronization display status."]
        #[inline(always)]
        pub const fn set_vsyncs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Horizontal synchronization display status."]
        #[must_use]
        #[inline(always)]
        pub const fn hsyncs(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Horizontal synchronization display status."]
        #[inline(always)]
        pub const fn set_hsyncs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Cdsr {
        #[inline(always)]
        fn default() -> Cdsr {
            Cdsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cdsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cdsr")
                .field("vdes", &self.vdes())
                .field("hdes", &self.hdes())
                .field("vsyncs", &self.vsyncs())
                .field("hsyncs", &self.hsyncs())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cdsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cdsr {{ vdes: {=bool:?}, hdes: {=bool:?}, vsyncs: {=bool:?}, hsyncs: {=bool:?} }}",
                self.vdes(),
                self.hdes(),
                self.vsyncs(),
                self.hsyncs()
            )
        }
    }
    #[doc = "Layer x color frame buffer address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfbar(pub u32);
    impl Cfbar {
        #[doc = "Color frame buffer start address."]
        #[must_use]
        #[inline(always)]
        pub const fn cfbadd(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Color frame buffer start address."]
        #[inline(always)]
        pub const fn set_cfbadd(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Cfbar {
        #[inline(always)]
        fn default() -> Cfbar {
            Cfbar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfbar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfbar").field("cfbadd", &self.cfbadd()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfbar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cfbar {{ cfbadd: {=u32:?} }}", self.cfbadd())
        }
    }
    #[doc = "Layer x color frame buffer line number register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfblnr(pub u32);
    impl Cfblnr {
        #[doc = "Frame buffer line number."]
        #[must_use]
        #[inline(always)]
        pub const fn cfblnbr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Frame buffer line number."]
        #[inline(always)]
        pub const fn set_cfblnbr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Cfblnr {
        #[inline(always)]
        fn default() -> Cfblnr {
            Cfblnr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfblnr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfblnr").field("cfblnbr", &self.cfblnbr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfblnr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cfblnr {{ cfblnbr: {=u16:?} }}", self.cfblnbr())
        }
    }
    #[doc = "Layer x color frame buffer length register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfblr(pub u32);
    impl Cfblr {
        #[doc = "Color frame buffer line length."]
        #[must_use]
        #[inline(always)]
        pub const fn cfbll(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Color frame buffer line length."]
        #[inline(always)]
        pub const fn set_cfbll(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
        #[doc = "Color frame buffer pitch in bytes. Signed (two's complement): negative values read the buffer from bottom to top."]
        #[must_use]
        #[inline(always)]
        pub const fn cfbp(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x7fff;
            val as u16
        }
        #[doc = "Color frame buffer pitch in bytes. Signed (two's complement): negative values read the buffer from bottom to top."]
        #[inline(always)]
        pub const fn set_cfbp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x7fff << 16usize)) | (((val as u32) & 0x7fff) << 16usize);
        }
    }
    impl Default for Cfblr {
        #[inline(always)]
        fn default() -> Cfblr {
            Cfblr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfblr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfblr")
                .field("cfbll", &self.cfbll())
                .field("cfbp", &self.cfbp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfblr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfblr {{ cfbll: {=u16:?}, cfbp: {=u16:?} }}",
                self.cfbll(),
                self.cfbp()
            )
        }
    }
    #[doc = "Layer x color keying configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ckcr(pub u32);
    impl Ckcr {
        #[doc = "Color key blue value."]
        #[must_use]
        #[inline(always)]
        pub const fn ckblue(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Color key blue value."]
        #[inline(always)]
        pub const fn set_ckblue(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Color key green value."]
        #[must_use]
        #[inline(always)]
        pub const fn ckgreen(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Color key green value."]
        #[inline(always)]
        pub const fn set_ckgreen(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Color key red value."]
        #[must_use]
        #[inline(always)]
        pub const fn ckred(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Color key red value."]
        #[inline(always)]
        pub const fn set_ckred(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
    }
    impl Default for Ckcr {
        #[inline(always)]
        fn default() -> Ckcr {
            Ckcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ckcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ckcr")
                .field("ckblue", &self.ckblue())
                .field("ckgreen", &self.ckgreen())
                .field("ckred", &self.ckred())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ckcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ckcr {{ ckblue: {=u8:?}, ckgreen: {=u8:?}, ckred: {=u8:?} }}",
                self.ckblue(),
                self.ckgreen(),
                self.ckred()
            )
        }
    }
    #[doc = "Layer x CLUT write register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clutwr(pub u32);
    impl Clutwr {
        #[doc = "Blue value."]
        #[must_use]
        #[inline(always)]
        pub const fn blue(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Blue value."]
        #[inline(always)]
        pub const fn set_blue(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Green value."]
        #[must_use]
        #[inline(always)]
        pub const fn green(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Green value."]
        #[inline(always)]
        pub const fn set_green(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Red value."]
        #[must_use]
        #[inline(always)]
        pub const fn red(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Red value."]
        #[inline(always)]
        pub const fn set_red(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "CLUT address."]
        #[must_use]
        #[inline(always)]
        pub const fn clutadd(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "CLUT address."]
        #[inline(always)]
        pub const fn set_clutadd(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Clutwr {
        #[inline(always)]
        fn default() -> Clutwr {
            Clutwr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Clutwr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clutwr")
                .field("blue", &self.blue())
                .field("green", &self.green())
                .field("red", &self.red())
                .field("clutadd", &self.clutadd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clutwr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Clutwr {{ blue: {=u8:?}, green: {=u8:?}, red: {=u8:?}, clutadd: {=u8:?} }}",
                self.blue(),
                self.green(),
                self.red(),
                self.clutadd()
            )
        }
    }
    #[doc = "LTDC current position status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cpsr(pub u32);
    impl Cpsr {
        #[doc = "Current Y position."]
        #[must_use]
        #[inline(always)]
        pub const fn cypos(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Current Y position."]
        #[inline(always)]
        pub const fn set_cypos(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Current X position."]
        #[must_use]
        #[inline(always)]
        pub const fn cxpos(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Current X position."]
        #[inline(always)]
        pub const fn set_cxpos(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Cpsr {
        #[inline(always)]
        fn default() -> Cpsr {
            Cpsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cpsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cpsr")
                .field("cypos", &self.cypos())
                .field("cxpos", &self.cxpos())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cpsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cpsr {{ cypos: {=u16:?}, cxpos: {=u16:?} }}",
                self.cypos(),
                self.cxpos()
            )
        }
    }
    #[doc = "Layer x control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Layer enable."]
        #[must_use]
        #[inline(always)]
        pub const fn len(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Layer enable."]
        #[inline(always)]
        pub const fn set_len(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Color keying enable."]
        #[must_use]
        #[inline(always)]
        pub const fn colken(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Color keying enable."]
        #[inline(always)]
        pub const fn set_colken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Color look-up table enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cluten(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Color look-up table enable."]
        #[inline(always)]
        pub const fn set_cluten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Horizontal mirroring enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hmen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Horizontal mirroring enable."]
        #[inline(always)]
        pub const fn set_hmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Default color blending enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dcben(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Default color blending enable."]
        #[inline(always)]
        pub const fn set_dcben(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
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
                .field("len", &self.len())
                .field("colken", &self.colken())
                .field("cluten", &self.cluten())
                .field("hmen", &self.hmen())
                .field("dcben", &self.dcben())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ len: {=bool:?}, colken: {=bool:?}, cluten: {=bool:?}, hmen: {=bool:?}, dcben: {=bool:?} }}",
                self.len(),
                self.colken(),
                self.cluten(),
                self.hmen(),
                self.dcben()
            )
        }
    }
    #[doc = "Layer x conversion YCbCr RGB 0 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cyr0r(pub u32);
    impl Cyr0r {
        #[doc = "Cr-to-red coefficient, with bits 9:8 as positive integer and 7:0 as decimals."]
        #[must_use]
        #[inline(always)]
        pub const fn cr2r(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Cr-to-red coefficient, with bits 9:8 as positive integer and 7:0 as decimals."]
        #[inline(always)]
        pub const fn set_cr2r(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Cb-to-blue coefficient, with bits 9:8 as positive integer and 7:0 as decimals."]
        #[must_use]
        #[inline(always)]
        pub const fn cb2b(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Cb-to-blue coefficient, with bits 9:8 as positive integer and 7:0 as decimals."]
        #[inline(always)]
        pub const fn set_cb2b(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Cyr0r {
        #[inline(always)]
        fn default() -> Cyr0r {
            Cyr0r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cyr0r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cyr0r")
                .field("cr2r", &self.cr2r())
                .field("cb2b", &self.cb2b())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cyr0r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cyr0r {{ cr2r: {=u16:?}, cb2b: {=u16:?} }}",
                self.cr2r(),
                self.cb2b()
            )
        }
    }
    #[doc = "Layer x conversion YCbCr RGB 1 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cyr1r(pub u32);
    impl Cyr1r {
        #[doc = "Cr-to-green coefficient, with bits 9:8 as positive integer and 7:0 as decimals."]
        #[must_use]
        #[inline(always)]
        pub const fn cr2g(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Cr-to-green coefficient, with bits 9:8 as positive integer and 7:0 as decimals."]
        #[inline(always)]
        pub const fn set_cr2g(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Cb-to-green coefficient, with bits 9:8 as positive integer and 7:0 as decimals."]
        #[must_use]
        #[inline(always)]
        pub const fn cb2g(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Cb-to-green coefficient, with bits 9:8 as positive integer and 7:0 as decimals."]
        #[inline(always)]
        pub const fn set_cb2g(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Cyr1r {
        #[inline(always)]
        fn default() -> Cyr1r {
            Cyr1r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cyr1r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cyr1r")
                .field("cr2g", &self.cr2g())
                .field("cb2g", &self.cb2g())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cyr1r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cyr1r {{ cr2g: {=u16:?}, cb2g: {=u16:?} }}",
                self.cr2g(),
                self.cb2g()
            )
        }
    }
    #[doc = "Layer x default color configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dccr(pub u32);
    impl Dccr {
        #[doc = "Default color blue."]
        #[must_use]
        #[inline(always)]
        pub const fn dcblue(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Default color blue."]
        #[inline(always)]
        pub const fn set_dcblue(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Default color green."]
        #[must_use]
        #[inline(always)]
        pub const fn dcgreen(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Default color green."]
        #[inline(always)]
        pub const fn set_dcgreen(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Default color red."]
        #[must_use]
        #[inline(always)]
        pub const fn dcred(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Default color red."]
        #[inline(always)]
        pub const fn set_dcred(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Default color alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn dcalpha(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Default color alpha."]
        #[inline(always)]
        pub const fn set_dcalpha(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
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
                .field("dcblue", &self.dcblue())
                .field("dcgreen", &self.dcgreen())
                .field("dcred", &self.dcred())
                .field("dcalpha", &self.dcalpha())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dccr {{ dcblue: {=u8:?}, dcgreen: {=u8:?}, dcred: {=u8:?}, dcalpha: {=u8:?} }}",
                self.dcblue(),
                self.dcgreen(),
                self.dcred(),
                self.dcalpha()
            )
        }
    }
    #[doc = "LTDC expected CRC register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ecrcr(pub u32);
    impl Ecrcr {
        #[doc = "Expected CRC of frame."]
        #[must_use]
        #[inline(always)]
        pub const fn ecrc(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Expected CRC of frame."]
        #[inline(always)]
        pub const fn set_ecrc(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Ecrcr {
        #[inline(always)]
        fn default() -> Ecrcr {
            Ecrcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ecrcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ecrcr").field("ecrc", &self.ecrc()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ecrcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ecrcr {{ ecrc: {=u16:?} }}", self.ecrc())
        }
    }
    #[doc = "LTDC external display control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Edcr(pub u32);
    impl Edcr {
        #[doc = "Output conversion to YCbCr 422 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ocyen(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Output conversion to YCbCr 422 enable."]
        #[inline(always)]
        pub const fn set_ocyen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Output conversion to YCbCr 422."]
        #[must_use]
        #[inline(always)]
        pub const fn ocysel(&self) -> super::vals::Ocysel {
            let val = (self.0 >> 26usize) & 0x01;
            super::vals::Ocysel::from_bits(val as u8)
        }
        #[doc = "Output conversion to YCbCr 422."]
        #[inline(always)]
        pub const fn set_ocysel(&mut self, val: super::vals::Ocysel) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val.to_bits() as u32) & 0x01) << 26usize);
        }
        #[doc = "Output conversion to YCbCr 422."]
        #[must_use]
        #[inline(always)]
        pub const fn ocyco(&self) -> super::vals::Ocyco {
            let val = (self.0 >> 27usize) & 0x01;
            super::vals::Ocyco::from_bits(val as u8)
        }
        #[doc = "Output conversion to YCbCr 422."]
        #[inline(always)]
        pub const fn set_ocyco(&mut self, val: super::vals::Ocyco) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val.to_bits() as u32) & 0x01) << 27usize);
        }
    }
    impl Default for Edcr {
        #[inline(always)]
        fn default() -> Edcr {
            Edcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Edcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Edcr")
                .field("ocyen", &self.ocyen())
                .field("ocysel", &self.ocysel())
                .field("ocyco", &self.ocyco())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Edcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Edcr {{ ocyen: {=bool:?}, ocysel: {:?}, ocyco: {:?} }}",
                self.ocyen(),
                self.ocysel(),
                self.ocyco()
            )
        }
    }
    #[doc = "Layer x flexible pixel format 0 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fpf0r(pub u32);
    impl Fpf0r {
        #[doc = "Location of the alpha component inside the pixel memory word (in bits)."]
        #[must_use]
        #[inline(always)]
        pub const fn apos(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "Location of the alpha component inside the pixel memory word (in bits)."]
        #[inline(always)]
        pub const fn set_apos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
        #[doc = "Width of the alpha component (in bits)."]
        #[must_use]
        #[inline(always)]
        pub const fn alen(&self) -> u8 {
            let val = (self.0 >> 5usize) & 0x0f;
            val as u8
        }
        #[doc = "Width of the alpha component (in bits)."]
        #[inline(always)]
        pub const fn set_alen(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 5usize)) | (((val as u32) & 0x0f) << 5usize);
        }
        #[doc = "Location of the red component inside the pixel memory word (in bits)."]
        #[must_use]
        #[inline(always)]
        pub const fn rpos(&self) -> u8 {
            let val = (self.0 >> 9usize) & 0x1f;
            val as u8
        }
        #[doc = "Location of the red component inside the pixel memory word (in bits)."]
        #[inline(always)]
        pub const fn set_rpos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 9usize)) | (((val as u32) & 0x1f) << 9usize);
        }
        #[doc = "Width of the red component (in bits)."]
        #[must_use]
        #[inline(always)]
        pub const fn rlen(&self) -> u8 {
            let val = (self.0 >> 14usize) & 0x0f;
            val as u8
        }
        #[doc = "Width of the red component (in bits)."]
        #[inline(always)]
        pub const fn set_rlen(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 14usize)) | (((val as u32) & 0x0f) << 14usize);
        }
    }
    impl Default for Fpf0r {
        #[inline(always)]
        fn default() -> Fpf0r {
            Fpf0r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fpf0r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fpf0r")
                .field("apos", &self.apos())
                .field("alen", &self.alen())
                .field("rpos", &self.rpos())
                .field("rlen", &self.rlen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fpf0r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fpf0r {{ apos: {=u8:?}, alen: {=u8:?}, rpos: {=u8:?}, rlen: {=u8:?} }}",
                self.apos(),
                self.alen(),
                self.rpos(),
                self.rlen()
            )
        }
    }
    #[doc = "Layer x flexible pixel format 1 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fpf1r(pub u32);
    impl Fpf1r {
        #[doc = "Location of the green component inside the pixel memory word (in bits)."]
        #[must_use]
        #[inline(always)]
        pub const fn gpos(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "Location of the green component inside the pixel memory word (in bits)."]
        #[inline(always)]
        pub const fn set_gpos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
        #[doc = "Width of the green component (in bits)."]
        #[must_use]
        #[inline(always)]
        pub const fn glen(&self) -> u8 {
            let val = (self.0 >> 5usize) & 0x0f;
            val as u8
        }
        #[doc = "Width of the green component (in bits)."]
        #[inline(always)]
        pub const fn set_glen(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 5usize)) | (((val as u32) & 0x0f) << 5usize);
        }
        #[doc = "Location of the blue component inside the pixel memory word (in bits)."]
        #[must_use]
        #[inline(always)]
        pub const fn bpos(&self) -> u8 {
            let val = (self.0 >> 9usize) & 0x1f;
            val as u8
        }
        #[doc = "Location of the blue component inside the pixel memory word (in bits)."]
        #[inline(always)]
        pub const fn set_bpos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 9usize)) | (((val as u32) & 0x1f) << 9usize);
        }
        #[doc = "Width of the blue component (in bits)."]
        #[must_use]
        #[inline(always)]
        pub const fn blen(&self) -> u8 {
            let val = (self.0 >> 14usize) & 0x0f;
            val as u8
        }
        #[doc = "Width of the blue component (in bits)."]
        #[inline(always)]
        pub const fn set_blen(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 14usize)) | (((val as u32) & 0x0f) << 14usize);
        }
        #[doc = "Pixel size (in bytes)."]
        #[must_use]
        #[inline(always)]
        pub const fn psize(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0x07;
            val as u8
        }
        #[doc = "Pixel size (in bytes)."]
        #[inline(always)]
        pub const fn set_psize(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 18usize)) | (((val as u32) & 0x07) << 18usize);
        }
    }
    impl Default for Fpf1r {
        #[inline(always)]
        fn default() -> Fpf1r {
            Fpf1r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fpf1r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fpf1r")
                .field("gpos", &self.gpos())
                .field("glen", &self.glen())
                .field("bpos", &self.bpos())
                .field("blen", &self.blen())
                .field("psize", &self.psize())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fpf1r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fpf1r {{ gpos: {=u8:?}, glen: {=u8:?}, bpos: {=u8:?}, blen: {=u8:?}, psize: {=u8:?} }}",
                self.gpos(),
                self.glen(),
                self.bpos(),
                self.blen(),
                self.psize()
            )
        }
    }
    #[doc = "LTDC FIFO underrun threshold register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Futr(pub u32);
    impl Futr {
        #[doc = "Threshold to trigger a FIFO underrun interrupt (per FIFO word, 64 bits)."]
        #[must_use]
        #[inline(always)]
        pub const fn thre(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Threshold to trigger a FIFO underrun interrupt (per FIFO word, 64 bits)."]
        #[inline(always)]
        pub const fn set_thre(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Futr {
        #[inline(always)]
        fn default() -> Futr {
            Futr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Futr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Futr").field("thre", &self.thre()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Futr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Futr {{ thre: {=u16:?} }}", self.thre())
        }
    }
    #[doc = "LTDC global configuration 1 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gc1r(pub u32);
    impl Gc1r {
        #[doc = "Width of blue channel output."]
        #[must_use]
        #[inline(always)]
        pub const fn wbch(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Width of blue channel output."]
        #[inline(always)]
        pub const fn set_wbch(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Width of green channel output."]
        #[must_use]
        #[inline(always)]
        pub const fn wgch(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Width of green channel output."]
        #[inline(always)]
        pub const fn set_wgch(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Width of red channel output."]
        #[must_use]
        #[inline(always)]
        pub const fn wrch(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Width of red channel output."]
        #[inline(always)]
        pub const fn set_wrch(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Precise blending ability."]
        #[must_use]
        #[inline(always)]
        pub const fn prba(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Precise blending ability."]
        #[inline(always)]
        pub const fn set_prba(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Dithering technique implemented."]
        #[must_use]
        #[inline(always)]
        pub const fn dt(&self) -> super::vals::Dt {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Dt::from_bits(val as u8)
        }
        #[doc = "Dithering technique implemented."]
        #[inline(always)]
        pub const fn set_dt(&mut self, val: super::vals::Dt) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "Gamma correction technique implemented."]
        #[must_use]
        #[inline(always)]
        pub const fn gct(&self) -> super::vals::Gct {
            let val = (self.0 >> 17usize) & 0x07;
            super::vals::Gct::from_bits(val as u8)
        }
        #[doc = "Gamma correction technique implemented."]
        #[inline(always)]
        pub const fn set_gct(&mut self, val: super::vals::Gct) {
            self.0 = (self.0 & !(0x07 << 17usize)) | (((val.to_bits() as u32) & 0x07) << 17usize);
        }
        #[doc = "Shadow registers ability."]
        #[must_use]
        #[inline(always)]
        pub const fn shra(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Shadow registers ability."]
        #[inline(always)]
        pub const fn set_shra(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Background color programmability (unique color blended as background)."]
        #[must_use]
        #[inline(always)]
        pub const fn bcp(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Background color programmability (unique color blended as background)."]
        #[inline(always)]
        pub const fn set_bcp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Background blending ability."]
        #[must_use]
        #[inline(always)]
        pub const fn bba(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Background blending ability."]
        #[inline(always)]
        pub const fn set_bba(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Line-IRQ: line position programmability."]
        #[must_use]
        #[inline(always)]
        pub const fn lnip(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Line-IRQ: line position programmability."]
        #[inline(always)]
        pub const fn set_lnip(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Timing programmability."]
        #[must_use]
        #[inline(always)]
        pub const fn tp(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Timing programmability."]
        #[inline(always)]
        pub const fn set_tp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Sync polarity programmability."]
        #[must_use]
        #[inline(always)]
        pub const fn spp(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Sync polarity programmability."]
        #[inline(always)]
        pub const fn set_spp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Dither width programmability."]
        #[must_use]
        #[inline(always)]
        pub const fn dwp(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Dither width programmability."]
        #[inline(always)]
        pub const fn set_dwp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Status register ability."]
        #[must_use]
        #[inline(always)]
        pub const fn stra(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Status register ability."]
        #[inline(always)]
        pub const fn set_stra(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Configuration reading mode ability."]
        #[must_use]
        #[inline(always)]
        pub const fn crma(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Configuration reading mode ability."]
        #[inline(always)]
        pub const fn set_crma(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Blind mode ability."]
        #[must_use]
        #[inline(always)]
        pub const fn bma(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Blind mode ability."]
        #[inline(always)]
        pub const fn set_bma(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Gc1r {
        #[inline(always)]
        fn default() -> Gc1r {
            Gc1r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gc1r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gc1r")
                .field("wbch", &self.wbch())
                .field("wgch", &self.wgch())
                .field("wrch", &self.wrch())
                .field("prba", &self.prba())
                .field("dt", &self.dt())
                .field("gct", &self.gct())
                .field("shra", &self.shra())
                .field("bcp", &self.bcp())
                .field("bba", &self.bba())
                .field("lnip", &self.lnip())
                .field("tp", &self.tp())
                .field("spp", &self.spp())
                .field("dwp", &self.dwp())
                .field("stra", &self.stra())
                .field("crma", &self.crma())
                .field("bma", &self.bma())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gc1r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gc1r {{ wbch: {=u8:?}, wgch: {=u8:?}, wrch: {=u8:?}, prba: {=bool:?}, dt: {:?}, gct: {:?}, shra: {=bool:?}, bcp: {=bool:?}, bba: {=bool:?}, lnip: {=bool:?}, tp: {=bool:?}, spp: {=bool:?}, dwp: {=bool:?}, stra: {=bool:?}, crma: {=bool:?}, bma: {=bool:?} }}",
                self.wbch(),
                self.wgch(),
                self.wrch(),
                self.prba(),
                self.dt(),
                self.gct(),
                self.shra(),
                self.bcp(),
                self.bba(),
                self.lnip(),
                self.tp(),
                self.spp(),
                self.dwp(),
                self.stra(),
                self.crma(),
                self.bma()
            )
        }
    }
    #[doc = "LTDC global configuration 2 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gc2r(pub u32);
    impl Gc2r {
        #[doc = "Background layer ability (pixels of background layer are read from memory)."]
        #[must_use]
        #[inline(always)]
        pub const fn bla(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Background layer ability (pixels of background layer are read from memory)."]
        #[inline(always)]
        pub const fn set_bla(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Slave timings synchronization ability."]
        #[must_use]
        #[inline(always)]
        pub const fn stsa(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Slave timings synchronization ability."]
        #[inline(always)]
        pub const fn set_stsa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Dual-view ability."]
        #[must_use]
        #[inline(always)]
        pub const fn dva(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Dual-view ability."]
        #[inline(always)]
        pub const fn set_dva(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Secondary RGB output port ability."]
        #[must_use]
        #[inline(always)]
        pub const fn dpa(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Secondary RGB output port ability."]
        #[inline(always)]
        pub const fn set_dpa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Bus width (Log2 of number of bytes)."]
        #[must_use]
        #[inline(always)]
        pub const fn bw(&self) -> super::vals::Bw {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Bw::from_bits(val as u8)
        }
        #[doc = "Bus width (Log2 of number of bytes)."]
        #[inline(always)]
        pub const fn set_bw(&mut self, val: super::vals::Bw) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "External display control ability."]
        #[must_use]
        #[inline(always)]
        pub const fn edca(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "External display control ability."]
        #[inline(always)]
        pub const fn set_edca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Output conversion ability (RGB to YCbCr)."]
        #[must_use]
        #[inline(always)]
        pub const fn oca(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Output conversion ability (RGB to YCbCr)."]
        #[inline(always)]
        pub const fn set_oca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "AXIID ability."]
        #[must_use]
        #[inline(always)]
        pub const fn axiida(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "AXIID ability."]
        #[inline(always)]
        pub const fn set_axiida(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Rotation support ability."]
        #[must_use]
        #[inline(always)]
        pub const fn rota(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Rotation support ability."]
        #[inline(always)]
        pub const fn set_rota(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Second interrupt set ability."]
        #[must_use]
        #[inline(always)]
        pub const fn sisa(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Second interrupt set ability."]
        #[inline(always)]
        pub const fn set_sisa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Single frame mode ability."]
        #[must_use]
        #[inline(always)]
        pub const fn sfa(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Single frame mode ability."]
        #[inline(always)]
        pub const fn set_sfa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "CRC ability."]
        #[must_use]
        #[inline(always)]
        pub const fn crca(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "CRC ability."]
        #[inline(always)]
        pub const fn set_crca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Blending order ability."]
        #[must_use]
        #[inline(always)]
        pub const fn boa(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Blending order ability."]
        #[inline(always)]
        pub const fn set_boa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Gc2r {
        #[inline(always)]
        fn default() -> Gc2r {
            Gc2r(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gc2r {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gc2r")
                .field("bla", &self.bla())
                .field("stsa", &self.stsa())
                .field("dva", &self.dva())
                .field("dpa", &self.dpa())
                .field("bw", &self.bw())
                .field("edca", &self.edca())
                .field("oca", &self.oca())
                .field("axiida", &self.axiida())
                .field("rota", &self.rota())
                .field("sisa", &self.sisa())
                .field("sfa", &self.sfa())
                .field("crca", &self.crca())
                .field("boa", &self.boa())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gc2r {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gc2r {{ bla: {=bool:?}, stsa: {=bool:?}, dva: {=bool:?}, dpa: {=bool:?}, bw: {:?}, edca: {=bool:?}, oca: {=bool:?}, axiida: {=bool:?}, rota: {=bool:?}, sisa: {=bool:?}, sfa: {=bool:?}, crca: {=bool:?}, boa: {=bool:?} }}",
                self.bla(),
                self.stsa(),
                self.dva(),
                self.dpa(),
                self.bw(),
                self.edca(),
                self.oca(),
                self.axiida(),
                self.rota(),
                self.sisa(),
                self.sfa(),
                self.crca(),
                self.boa()
            )
        }
    }
    #[doc = "LTDC gamma correction configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gccr(pub u32);
    impl Gccr {
        #[doc = "Address of the R,G,B table where the COMP component is written."]
        #[must_use]
        #[inline(always)]
        pub const fn addr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Address of the R,G,B table where the COMP component is written."]
        #[inline(always)]
        pub const fn set_addr(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Color component to be written, in either (or all) the R,G,B tables."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Color component to be written, in either (or all) the R,G,B tables."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Write trigger to the blue table."]
        #[must_use]
        #[inline(always)]
        pub const fn ben(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Write trigger to the blue table."]
        #[inline(always)]
        pub const fn set_ben(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Write trigger to the green table."]
        #[must_use]
        #[inline(always)]
        pub const fn gen_(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Write trigger to the green table."]
        #[inline(always)]
        pub const fn set_gen_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Write trigger to the red table."]
        #[must_use]
        #[inline(always)]
        pub const fn ren(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Write trigger to the red table."]
        #[inline(always)]
        pub const fn set_ren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for Gccr {
        #[inline(always)]
        fn default() -> Gccr {
            Gccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gccr")
                .field("addr", &self.addr())
                .field("comp", &self.comp())
                .field("ben", &self.ben())
                .field("gen_", &self.gen_())
                .field("ren", &self.ren())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gccr {{ addr: {=u8:?}, comp: {=u8:?}, ben: {=bool:?}, gen_: {=bool:?}, ren: {=bool:?} }}",
                self.addr(),
                self.comp(),
                self.ben(),
                self.gen_(),
                self.ren()
            )
        }
    }
    #[doc = "LTDC global control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gcr(pub u32);
    impl Gcr {
        #[doc = "LTDC global enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ltdcen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LTDC global enable."]
        #[inline(always)]
        pub const fn set_ltdcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Gamma correction enable."]
        #[must_use]
        #[inline(always)]
        pub const fn gamen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Gamma correction enable."]
        #[inline(always)]
        pub const fn set_gamen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Dither blue width."]
        #[must_use]
        #[inline(always)]
        pub const fn dbw(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x07;
            val as u8
        }
        #[doc = "Dither blue width."]
        #[inline(always)]
        pub const fn set_dbw(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
        }
        #[doc = "Dither green width."]
        #[must_use]
        #[inline(always)]
        pub const fn dgw(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x07;
            val as u8
        }
        #[doc = "Dither green width."]
        #[inline(always)]
        pub const fn set_dgw(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val as u32) & 0x07) << 8usize);
        }
        #[doc = "Dither red width."]
        #[must_use]
        #[inline(always)]
        pub const fn drw(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Dither red width."]
        #[inline(always)]
        pub const fn set_drw(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Dither enable."]
        #[must_use]
        #[inline(always)]
        pub const fn den(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Dither enable."]
        #[inline(always)]
        pub const fn set_den(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "CRC enable."]
        #[must_use]
        #[inline(always)]
        pub const fn crcen(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "CRC enable."]
        #[inline(always)]
        pub const fn set_crcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Single-frame mode: mode enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sfen(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Single-frame mode: mode enable."]
        #[inline(always)]
        pub const fn set_sfen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Single-frame mode: software trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn sfswtr(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Single-frame mode: software trigger."]
        #[inline(always)]
        pub const fn set_sfswtr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Pixel clock polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn pcpol(&self) -> super::vals::Pcpol {
            let val = (self.0 >> 28usize) & 0x01;
            super::vals::Pcpol::from_bits(val as u8)
        }
        #[doc = "Pixel clock polarity."]
        #[inline(always)]
        pub const fn set_pcpol(&mut self, val: super::vals::Pcpol) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val.to_bits() as u32) & 0x01) << 28usize);
        }
        #[doc = "Blanking (no data/pixel) polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn depol(&self) -> super::vals::Depol {
            let val = (self.0 >> 29usize) & 0x01;
            super::vals::Depol::from_bits(val as u8)
        }
        #[doc = "Blanking (no data/pixel) polarity."]
        #[inline(always)]
        pub const fn set_depol(&mut self, val: super::vals::Depol) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val.to_bits() as u32) & 0x01) << 29usize);
        }
        #[doc = "Vertical synchronization polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn vspol(&self) -> super::vals::Vspol {
            let val = (self.0 >> 30usize) & 0x01;
            super::vals::Vspol::from_bits(val as u8)
        }
        #[doc = "Vertical synchronization polarity."]
        #[inline(always)]
        pub const fn set_vspol(&mut self, val: super::vals::Vspol) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val.to_bits() as u32) & 0x01) << 30usize);
        }
        #[doc = "Horizontal synchronization polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn hspol(&self) -> super::vals::Hspol {
            let val = (self.0 >> 31usize) & 0x01;
            super::vals::Hspol::from_bits(val as u8)
        }
        #[doc = "Horizontal synchronization polarity."]
        #[inline(always)]
        pub const fn set_hspol(&mut self, val: super::vals::Hspol) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val.to_bits() as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Gcr {
        #[inline(always)]
        fn default() -> Gcr {
            Gcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gcr")
                .field("ltdcen", &self.ltdcen())
                .field("gamen", &self.gamen())
                .field("dbw", &self.dbw())
                .field("dgw", &self.dgw())
                .field("drw", &self.drw())
                .field("den", &self.den())
                .field("crcen", &self.crcen())
                .field("sfen", &self.sfen())
                .field("sfswtr", &self.sfswtr())
                .field("pcpol", &self.pcpol())
                .field("depol", &self.depol())
                .field("vspol", &self.vspol())
                .field("hspol", &self.hspol())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gcr {{ ltdcen: {=bool:?}, gamen: {=bool:?}, dbw: {=u8:?}, dgw: {=u8:?}, drw: {=u8:?}, den: {=bool:?}, crcen: {=bool:?}, sfen: {=bool:?}, sfswtr: {=bool:?}, pcpol: {:?}, depol: {:?}, vspol: {:?}, hspol: {:?} }}",
                self.ltdcen(),
                self.gamen(),
                self.dbw(),
                self.dgw(),
                self.drw(),
                self.den(),
                self.crcen(),
                self.sfen(),
                self.sfswtr(),
                self.pcpol(),
                self.depol(),
                self.vspol(),
                self.hspol()
            )
        }
    }
    #[doc = "LTDC interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icr(pub u32);
    impl Icr {
        #[doc = "Clears the line interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn clif(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Clears the line interrupt flag."]
        #[inline(always)]
        pub const fn set_clif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clears the FIFO underrun warning interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cfuwif(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clears the FIFO underrun warning interrupt flag."]
        #[inline(always)]
        pub const fn set_cfuwif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Clears the transfer error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cterrif(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Clears the transfer error interrupt flag."]
        #[inline(always)]
        pub const fn set_cterrif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Clears register reload interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn crrif(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Clears register reload interrupt flag."]
        #[inline(always)]
        pub const fn set_crrif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Clears the FIFO underrun interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cfuif(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Clears the FIFO underrun interrupt flag."]
        #[inline(always)]
        pub const fn set_cfuif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Clears the CRC error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccrcif(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Clears the CRC error interrupt flag."]
        #[inline(always)]
        pub const fn set_ccrcif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Icr {
        #[inline(always)]
        fn default() -> Icr {
            Icr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Icr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Icr")
                .field("clif", &self.clif())
                .field("cfuwif", &self.cfuwif())
                .field("cterrif", &self.cterrif())
                .field("crrif", &self.crrif())
                .field("cfuif", &self.cfuif())
                .field("ccrcif", &self.ccrcif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icr {{ clif: {=bool:?}, cfuwif: {=bool:?}, cterrif: {=bool:?}, crrif: {=bool:?}, cfuif: {=bool:?}, ccrcif: {=bool:?} }}",
                self.clif(),
                self.cfuwif(),
                self.cterrif(),
                self.crrif(),
                self.cfuif(),
                self.ccrcif()
            )
        }
    }
    #[doc = "LTDC interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "Line interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Line interrupt enable."]
        #[inline(always)]
        pub const fn set_lie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "FIFO underrun warning interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn fuwie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "FIFO underrun warning interrupt enable."]
        #[inline(always)]
        pub const fn set_fuwie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Transfer error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn terrie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer error interrupt enable."]
        #[inline(always)]
        pub const fn set_terrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Register reload interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rrie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Register reload interrupt enable."]
        #[inline(always)]
        pub const fn set_rrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "FIFO underrun interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn fuie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "FIFO underrun interrupt enable."]
        #[inline(always)]
        pub const fn set_fuie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "CRC error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn crcie(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "CRC error interrupt enable."]
        #[inline(always)]
        pub const fn set_crcie(&mut self, val: bool) {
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
                .field("lie", &self.lie())
                .field("fuwie", &self.fuwie())
                .field("terrie", &self.terrie())
                .field("rrie", &self.rrie())
                .field("fuie", &self.fuie())
                .field("crcie", &self.crcie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier {{ lie: {=bool:?}, fuwie: {=bool:?}, terrie: {=bool:?}, rrie: {=bool:?}, fuie: {=bool:?}, crcie: {=bool:?} }}",
                self.lie(),
                self.fuwie(),
                self.terrie(),
                self.rrie(),
                self.fuie(),
                self.crcie()
            )
        }
    }
    #[doc = "LTDC interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Isr(pub u32);
    impl Isr {
        #[doc = "Line interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn lif(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Line interrupt flag."]
        #[inline(always)]
        pub const fn set_lif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "FIFO underrun warning interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn fuwif(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "FIFO underrun warning interrupt flag."]
        #[inline(always)]
        pub const fn set_fuwif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Transfer error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn terrif(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer error interrupt flag."]
        #[inline(always)]
        pub const fn set_terrif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Register reload interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rrif(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Register reload interrupt flag."]
        #[inline(always)]
        pub const fn set_rrif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "FIFO underrun interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn fuif(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "FIFO underrun interrupt flag."]
        #[inline(always)]
        pub const fn set_fuif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "CRC error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn crcif(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "CRC error interrupt flag."]
        #[inline(always)]
        pub const fn set_crcif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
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
                .field("lif", &self.lif())
                .field("fuwif", &self.fuwif())
                .field("terrif", &self.terrif())
                .field("rrif", &self.rrif())
                .field("fuif", &self.fuif())
                .field("crcif", &self.crcif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Isr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Isr {{ lif: {=bool:?}, fuwif: {=bool:?}, terrif: {=bool:?}, rrif: {=bool:?}, fuif: {=bool:?}, crcif: {=bool:?} }}",
                self.lif(),
                self.fuwif(),
                self.terrif(),
                self.rrif(),
                self.fuif(),
                self.crcif()
            )
        }
    }
    #[doc = "Line interrupt position configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lipcr(pub u32);
    impl Lipcr {
        #[doc = "Line interrupt position."]
        #[must_use]
        #[inline(always)]
        pub const fn lipos(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Line interrupt position."]
        #[inline(always)]
        pub const fn set_lipos(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Lipcr {
        #[inline(always)]
        fn default() -> Lipcr {
            Lipcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lipcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lipcr").field("lipos", &self.lipos()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lipcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lipcr {{ lipos: {=u16:?} }}", self.lipos())
        }
    }
    #[doc = "Layer x planar configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcr(pub u32);
    impl Pcr {
        #[doc = "YCbCr-to-RGB conversion enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ycen(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "YCbCr-to-RGB conversion enable."]
        #[inline(always)]
        pub const fn set_ycen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "YCbCr conversion mode."]
        #[must_use]
        #[inline(always)]
        pub const fn ycm(&self) -> super::vals::Ycm {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Ycm::from_bits(val as u8)
        }
        #[doc = "YCbCr conversion mode."]
        #[inline(always)]
        pub const fn set_ycm(&mut self, val: super::vals::Ycm) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Y component first."]
        #[must_use]
        #[inline(always)]
        pub const fn yf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Y component first."]
        #[inline(always)]
        pub const fn set_yf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Cb component first."]
        #[must_use]
        #[inline(always)]
        pub const fn cbf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Cb component first."]
        #[inline(always)]
        pub const fn set_cbf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Odd pixel first."]
        #[must_use]
        #[inline(always)]
        pub const fn of(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Odd pixel first."]
        #[inline(always)]
        pub const fn set_of(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Y rescale enable for the color dynamic range."]
        #[must_use]
        #[inline(always)]
        pub const fn yren(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Y rescale enable for the color dynamic range."]
        #[inline(always)]
        pub const fn set_yren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
    }
    impl Default for Pcr {
        #[inline(always)]
        fn default() -> Pcr {
            Pcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pcr")
                .field("ycen", &self.ycen())
                .field("ycm", &self.ycm())
                .field("yf", &self.yf())
                .field("cbf", &self.cbf())
                .field("of", &self.of())
                .field("yren", &self.yren())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcr {{ ycen: {=bool:?}, ycm: {:?}, yf: {=bool:?}, cbf: {=bool:?}, of: {=bool:?}, yren: {=bool:?} }}",
                self.ycen(),
                self.ycm(),
                self.yf(),
                self.cbf(),
                self.of(),
                self.yren()
            )
        }
    }
    #[doc = "Layer x pixel format configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pfcr(pub u32);
    impl Pfcr {
        #[doc = "Pixel format."]
        #[must_use]
        #[inline(always)]
        pub const fn pf(&self) -> super::vals::Pf {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Pf::from_bits(val as u8)
        }
        #[doc = "Pixel format."]
        #[inline(always)]
        pub const fn set_pf(&mut self, val: super::vals::Pf) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
    }
    impl Default for Pfcr {
        #[inline(always)]
        fn default() -> Pfcr {
            Pfcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pfcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pfcr").field("pf", &self.pf()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pfcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Pfcr {{ pf: {:?} }}", self.pf())
        }
    }
    #[doc = "Layer x reload control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rcr(pub u32);
    impl Rcr {
        #[doc = "Immediate reload trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn imr(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Immediate reload trigger."]
        #[inline(always)]
        pub const fn set_imr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Vertical blanking reload request."]
        #[must_use]
        #[inline(always)]
        pub const fn vbr(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical blanking reload request."]
        #[inline(always)]
        pub const fn set_vbr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Shadow reload control, global (centralized) reload masked."]
        #[must_use]
        #[inline(always)]
        pub const fn grmsk(&self) -> super::vals::Grmsk {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Grmsk::from_bits(val as u8)
        }
        #[doc = "Shadow reload control, global (centralized) reload masked."]
        #[inline(always)]
        pub const fn set_grmsk(&mut self, val: super::vals::Grmsk) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Rcr {
        #[inline(always)]
        fn default() -> Rcr {
            Rcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rcr")
                .field("imr", &self.imr())
                .field("vbr", &self.vbr())
                .field("grmsk", &self.grmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rcr {{ imr: {=bool:?}, vbr: {=bool:?}, grmsk: {:?} }}",
                self.imr(),
                self.vbr(),
                self.grmsk()
            )
        }
    }
    #[doc = "LTDC shadow reload configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Srcr(pub u32);
    impl Srcr {
        #[doc = "Immediate reload trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn imr(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Immediate reload trigger."]
        #[inline(always)]
        pub const fn set_imr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Vertical blanking reload request."]
        #[must_use]
        #[inline(always)]
        pub const fn vbr(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical blanking reload request."]
        #[inline(always)]
        pub const fn set_vbr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Srcr {
        #[inline(always)]
        fn default() -> Srcr {
            Srcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Srcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Srcr")
                .field("imr", &self.imr())
                .field("vbr", &self.vbr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Srcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Srcr {{ imr: {=bool:?}, vbr: {=bool:?} }}", self.imr(), self.vbr())
        }
    }
    #[doc = "LTDC synchronization size configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sscr(pub u32);
    impl Sscr {
        #[doc = "Vertical synchronization height (in units of horizontal scan line)."]
        #[must_use]
        #[inline(always)]
        pub const fn vsh(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Vertical synchronization height (in units of horizontal scan line)."]
        #[inline(always)]
        pub const fn set_vsh(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Horizontal synchronization width (in units of pixel clock period)."]
        #[must_use]
        #[inline(always)]
        pub const fn hsw(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Horizontal synchronization width (in units of pixel clock period)."]
        #[inline(always)]
        pub const fn set_hsw(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Sscr {
        #[inline(always)]
        fn default() -> Sscr {
            Sscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sscr")
                .field("vsh", &self.vsh())
                .field("hsw", &self.hsw())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Sscr {{ vsh: {=u16:?}, hsw: {=u16:?} }}", self.vsh(), self.hsw())
        }
    }
    #[doc = "LTDC total width configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Twcr(pub u32);
    impl Twcr {
        #[doc = "Total height (in units of horizontal scan line)."]
        #[must_use]
        #[inline(always)]
        pub const fn totalh(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Total height (in units of horizontal scan line)."]
        #[inline(always)]
        pub const fn set_totalh(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Total width (in units of pixel clock period)."]
        #[must_use]
        #[inline(always)]
        pub const fn totalw(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Total width (in units of pixel clock period)."]
        #[inline(always)]
        pub const fn set_totalw(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Twcr {
        #[inline(always)]
        fn default() -> Twcr {
            Twcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Twcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Twcr")
                .field("totalh", &self.totalh())
                .field("totalw", &self.totalw())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Twcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Twcr {{ totalh: {=u16:?}, totalw: {=u16:?} }}",
                self.totalh(),
                self.totalw()
            )
        }
    }
    #[doc = "Layer x window horizontal position configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Whpcr(pub u32);
    impl Whpcr {
        #[doc = "Window horizontal start position."]
        #[must_use]
        #[inline(always)]
        pub const fn whstpos(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Window horizontal start position."]
        #[inline(always)]
        pub const fn set_whstpos(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Window horizontal stop position."]
        #[must_use]
        #[inline(always)]
        pub const fn whsppos(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Window horizontal stop position."]
        #[inline(always)]
        pub const fn set_whsppos(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Whpcr {
        #[inline(always)]
        fn default() -> Whpcr {
            Whpcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Whpcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Whpcr")
                .field("whstpos", &self.whstpos())
                .field("whsppos", &self.whsppos())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Whpcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Whpcr {{ whstpos: {=u16:?}, whsppos: {=u16:?} }}",
                self.whstpos(),
                self.whsppos()
            )
        }
    }
    #[doc = "Layer x window vertical position configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wvpcr(pub u32);
    impl Wvpcr {
        #[doc = "Window vertical start position."]
        #[must_use]
        #[inline(always)]
        pub const fn wvstpos(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Window vertical start position."]
        #[inline(always)]
        pub const fn set_wvstpos(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Window vertical stop position."]
        #[must_use]
        #[inline(always)]
        pub const fn wvsppos(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Window vertical stop position."]
        #[inline(always)]
        pub const fn set_wvsppos(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Wvpcr {
        #[inline(always)]
        fn default() -> Wvpcr {
            Wvpcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wvpcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wvpcr")
                .field("wvstpos", &self.wvstpos())
                .field("wvsppos", &self.wvsppos())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wvpcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wvpcr {{ wvstpos: {=u16:?}, wvsppos: {=u16:?} }}",
                self.wvstpos(),
                self.wvsppos()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bf1 {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "Constant alpha."]
        Constant = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Pixel alpha x constant alpha."]
        Pixel = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Bf1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bf1 {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bf1 {
        #[inline(always)]
        fn from(val: u8) -> Bf1 {
            Bf1::from_bits(val)
        }
    }
    impl From<Bf1> for u8 {
        #[inline(always)]
        fn from(val: Bf1) -> u8 {
            Bf1::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bf2 {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        #[doc = "1 - constant alpha."]
        Constant = 0x05,
        _RESERVED_6 = 0x06,
        #[doc = "1 - (pixel alpha x constant alpha)."]
        Pixel = 0x07,
    }
    impl Bf2 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bf2 {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bf2 {
        #[inline(always)]
        fn from(val: u8) -> Bf2 {
            Bf2::from_bits(val)
        }
    }
    impl From<Bf2> for u8 {
        #[inline(always)]
        fn from(val: Bf2) -> u8 {
            Bf2::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bor {
        #[doc = "Layer set in background."]
        Background = 0x0,
        #[doc = "Layer set in foreground."]
        Foreground = 0x01,
    }
    impl Bor {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bor {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bor {
        #[inline(always)]
        fn from(val: u8) -> Bor {
            Bor::from_bits(val)
        }
    }
    impl From<Bor> for u8 {
        #[inline(always)]
        fn from(val: Bor) -> u8 {
            Bor::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bw {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "32-bit bus."]
        Bus32 = 0x02,
        #[doc = "64-bit bus."]
        Bus64 = 0x03,
        #[doc = "128-bit bus."]
        Bus128 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Bw {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bw {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bw {
        #[inline(always)]
        fn from(val: u8) -> Bw {
            Bw::from_bits(val)
        }
    }
    impl From<Bw> for u8 {
        #[inline(always)]
        fn from(val: Bw) -> u8 {
            Bw::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Depol {
        #[doc = "Blanking (no data/pixel) polarity is active low."]
        ActiveLow = 0x0,
        #[doc = "Blanking (no data/pixel) polarity is active high."]
        ActiveHigh = 0x01,
    }
    impl Depol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Depol {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Depol {
        #[inline(always)]
        fn from(val: u8) -> Depol {
            Depol::from_bits(val)
        }
    }
    impl From<Depol> for u8 {
        #[inline(always)]
        fn from(val: Depol) -> u8 {
            Depol::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dt {
        #[doc = "No dithering."]
        NoDithering = 0x0,
        #[doc = "Ordered 4x4 Bayer."]
        Ordered = 0x01,
        #[doc = "Ordered 4x4 custom dithering."]
        OrderedCustom = 0x02,
        #[doc = "Pseudo-random LFSR."]
        PseudoRandom = 0x03,
    }
    impl Dt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dt {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dt {
        #[inline(always)]
        fn from(val: u8) -> Dt {
            Dt::from_bits(val)
        }
    }
    impl From<Dt> for u8 {
        #[inline(always)]
        fn from(val: Dt) -> u8 {
            Dt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Gct {
        #[doc = "No gamma."]
        NoGamma = 0x0,
        #[doc = "Gamma with 256 samples."]
        GammaSamples = 0x01,
        #[doc = "Gamma with 8 interpolated segments."]
        GammaInterpolated = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Gct {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Gct {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Gct {
        #[inline(always)]
        fn from(val: u8) -> Gct {
            Gct::from_bits(val)
        }
    }
    impl From<Gct> for u8 {
        #[inline(always)]
        fn from(val: Gct) -> u8 {
            Gct::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Grmsk {
        #[doc = "Global reload masked for this layer (control from LTDC_SRCR disabled)."]
        Masked = 0x0,
        #[doc = "Global reload active for this layer (control from LTDC_SRCR enabled)."]
        Active = 0x01,
    }
    impl Grmsk {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Grmsk {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Grmsk {
        #[inline(always)]
        fn from(val: u8) -> Grmsk {
            Grmsk::from_bits(val)
        }
    }
    impl From<Grmsk> for u8 {
        #[inline(always)]
        fn from(val: Grmsk) -> u8 {
            Grmsk::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hspol {
        #[doc = "Horizontal synchronization polarity is active low."]
        ActiveLow = 0x0,
        #[doc = "Horizontal synchronization polarity is active high."]
        ActiveHigh = 0x01,
    }
    impl Hspol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hspol {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hspol {
        #[inline(always)]
        fn from(val: u8) -> Hspol {
            Hspol::from_bits(val)
        }
    }
    impl From<Hspol> for u8 {
        #[inline(always)]
        fn from(val: Hspol) -> u8 {
            Hspol::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ocyco {
        #[doc = "Cb is output first (Y0Cb, then Y1Cr, Y2Cb and so on)."]
        CbFirst = 0x0,
        #[doc = "Cr is output first (Y0Cr, then Y1Cb, Y2Cr and so on)."]
        CrFirst = 0x01,
    }
    impl Ocyco {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ocyco {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ocyco {
        #[inline(always)]
        fn from(val: u8) -> Ocyco {
            Ocyco::from_bits(val)
        }
    }
    impl From<Ocyco> for u8 {
        #[inline(always)]
        fn from(val: Ocyco) -> u8 {
            Ocyco::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ocysel {
        #[doc = "Use ITU-R BT.601 set (for typically SDTV analog-like displays)."]
        Bt601 = 0x0,
        #[doc = "Use ITU-R BT.709 set (for typically HDTV digital-like displays)."]
        Bt709 = 0x01,
    }
    impl Ocysel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ocysel {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ocysel {
        #[inline(always)]
        fn from(val: u8) -> Ocysel {
            Ocysel::from_bits(val)
        }
    }
    impl From<Ocysel> for u8 {
        #[inline(always)]
        fn from(val: Ocysel) -> u8 {
            Ocysel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pcpol {
        #[doc = "The pixel and sync data are generated at the rising-edge of the output LCD_CLK clock."]
        RisingEdge = 0x0,
        #[doc = "The pixel and sync data are generated at the falling-edge of the output LCD_CLK clock."]
        FallingEdge = 0x01,
    }
    impl Pcpol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pcpol {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pcpol {
        #[inline(always)]
        fn from(val: u8) -> Pcpol {
            Pcpol::from_bits(val)
        }
    }
    impl From<Pcpol> for u8 {
        #[inline(always)]
        fn from(val: Pcpol) -> u8 {
            Pcpol::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pf {
        #[doc = "ARGB8888 (32 bpp)."]
        Argb8888 = 0x0,
        #[doc = "ABGR8888 (32 bpp)."]
        Abgr8888 = 0x01,
        #[doc = "RGBA8888 (32 bpp)."]
        Rgba8888 = 0x02,
        #[doc = "BGRA8888 (32 bpp)."]
        Bgra8888 = 0x03,
        #[doc = "RGB565 (16 bpp, A = 255)."]
        Rgb565 = 0x04,
        #[doc = "BGR565 (16 bpp, A = 255)."]
        Bgr565 = 0x05,
        #[doc = "RGB888 (24 bpp packed, A = 255)."]
        Rgb888 = 0x06,
        #[doc = "Flexible pixel format selected."]
        Flexible = 0x07,
    }
    impl Pf {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pf {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pf {
        #[inline(always)]
        fn from(val: u8) -> Pf {
            Pf::from_bits(val)
        }
    }
    impl From<Pf> for u8 {
        #[inline(always)]
        fn from(val: Pf) -> u8 {
            Pf::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Vspol {
        #[doc = "Vertical synchronization is active low."]
        ActiveLow = 0x0,
        #[doc = "Vertical synchronization is active high."]
        ActiveHigh = 0x01,
    }
    impl Vspol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Vspol {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Vspol {
        #[inline(always)]
        fn from(val: u8) -> Vspol {
            Vspol::from_bits(val)
        }
    }
    impl From<Vspol> for u8 {
        #[inline(always)]
        fn from(val: Vspol) -> u8 {
            Vspol::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ycm {
        #[doc = "Interleaved 422 (Cb and Cr component are replicated horizontally for pixels P and P+1)."]
        Interleaved = 0x0,
        #[doc = "Semi-planar 420: (Cb and Cr component are replicated horizontally and vertically.the layer main configuration defines the access to the Y buffer, and auxiliary registers define the access to the Cb and Cr buffers)."]
        SemiPlanar = 0x01,
        #[doc = "Full-planar 420: (Cb and Cr component are replicated horizontally and vertically. the layer main configuration defines the access to the Y buffer, and auxiliary registers define the access to the Cb and Cr buffers)."]
        FullPlanar = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ycm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ycm {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ycm {
        #[inline(always)]
        fn from(val: u8) -> Ycm {
            Ycm::from_bits(val)
        }
    }
    impl From<Ycm> for u8 {
        #[inline(always)]
        fn from(val: Ycm) -> u8 {
            Ycm::to_bits(val)
        }
    }
}
