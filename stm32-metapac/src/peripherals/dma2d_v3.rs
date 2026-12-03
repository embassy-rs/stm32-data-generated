#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "DMA2D address block description."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dma2d {
    ptr: *mut u8,
}
unsafe impl Send for Dma2d {}
unsafe impl Sync for Dma2d {}
impl Dma2d {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DMA2D control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "DMA2D interrupt status register."]
    #[inline(always)]
    pub const fn isr(self) -> crate::common::Reg<regs::Isr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "DMA2D interrupt enable register."]
    #[inline(always)]
    pub const fn ier(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "DMA2D interrupt flag clear register."]
    #[inline(always)]
    pub const fn ifcr(self) -> crate::common::Reg<regs::Ifcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "DMA2D foreground memory address register."]
    #[inline(always)]
    pub const fn fgmar(self) -> crate::common::Reg<regs::Fgmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "DMA2D foreground offset register."]
    #[inline(always)]
    pub const fn fgor(self) -> crate::common::Reg<regs::Fgor, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "DMA2D foreground memory skip register."]
    #[inline(always)]
    pub const fn fgmsr(self) -> crate::common::Reg<regs::Fgmsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "DMA2D foreground PFC control register."]
    #[inline(always)]
    pub const fn fgpfccr(self) -> crate::common::Reg<regs::Fgpfccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "DMA2D foreground color register."]
    #[inline(always)]
    pub const fn fgcolr(self) -> crate::common::Reg<regs::Fgcolr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "DMA2D foreground CLUT memory address register."]
    #[inline(always)]
    pub const fn fgcmar(self) -> crate::common::Reg<regs::Fgcmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "DMA2D background memory address register."]
    #[inline(always)]
    pub const fn bgmar(self) -> crate::common::Reg<regs::Bgmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "DMA2D background offset register."]
    #[inline(always)]
    pub const fn bgor(self) -> crate::common::Reg<regs::Bgor, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "DMA2D background memory skip register."]
    #[inline(always)]
    pub const fn bgmsr(self) -> crate::common::Reg<regs::Bgmsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x8cusize) as _) }
    }
    #[doc = "DMA2D background PFC control register."]
    #[inline(always)]
    pub const fn bgpfccr(self) -> crate::common::Reg<regs::Bgpfccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "DMA2D background color register."]
    #[inline(always)]
    pub const fn bgcolr(self) -> crate::common::Reg<regs::Bgcolr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "DMA2D background CLUT memory address register."]
    #[inline(always)]
    pub const fn bgcmar(self) -> crate::common::Reg<regs::Bgcmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "DMA2D output PFC control register."]
    #[inline(always)]
    pub const fn opfccr(self) -> crate::common::Reg<regs::Opfccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc0usize) as _) }
    }
    #[doc = "DMA2D output color register."]
    #[inline(always)]
    pub const fn ocolr(self) -> crate::common::Reg<regs::Ocolr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc4usize) as _) }
    }
    #[doc = "DMA2D output memory address register."]
    #[inline(always)]
    pub const fn omar(self) -> crate::common::Reg<regs::Omar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc8usize) as _) }
    }
    #[doc = "DMA2D output offset register."]
    #[inline(always)]
    pub const fn oor(self) -> crate::common::Reg<regs::Oor, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xccusize) as _) }
    }
    #[doc = "DMA2D number of line register."]
    #[inline(always)]
    pub const fn nlr(self) -> crate::common::Reg<regs::Nlr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd0usize) as _) }
    }
    #[doc = "DMA2D line watermark register."]
    #[inline(always)]
    pub const fn lwr(self) -> crate::common::Reg<regs::Lwr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe0usize) as _) }
    }
    #[doc = "DMA2D AHB master timer configuration register."]
    #[inline(always)]
    pub const fn amtcr(self) -> crate::common::Reg<regs::Amtcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf0usize) as _) }
    }
    #[doc = "DMA2D stencil buffer configuration register."]
    #[inline(always)]
    pub const fn sbcr(self) -> crate::common::Reg<regs::Sbcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "DMA2D stencil buffer memory address register."]
    #[inline(always)]
    pub const fn sbmar(self) -> crate::common::Reg<regs::Sbmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "DMA2D stencil buffer offset register."]
    #[inline(always)]
    pub const fn sbor(self) -> crate::common::Reg<regs::Sbor, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize) as _) }
    }
    #[doc = "DMA2D stencil buffer memory skip register."]
    #[inline(always)]
    pub const fn sbmsr(self) -> crate::common::Reg<regs::Sbmsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0110usize) as _) }
    }
    #[doc = "DMA2D tile buffer configuration register."]
    #[inline(always)]
    pub const fn tbcr(self) -> crate::common::Reg<regs::Tbcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0140usize) as _) }
    }
    #[doc = "DMA2D scaler configuration register."]
    #[inline(always)]
    pub const fn scr(self) -> crate::common::Reg<regs::Scr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize) as _) }
    }
    #[doc = "DMA2D scaler number of line register."]
    #[inline(always)]
    pub const fn snlr(self) -> crate::common::Reg<regs::Snlr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0184usize) as _) }
    }
    #[doc = "DMA2D scaler step register."]
    #[inline(always)]
    pub const fn ssr(self) -> crate::common::Reg<regs::Ssr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0188usize) as _) }
    }
    #[doc = "DMA2D scaler phase register."]
    #[inline(always)]
    pub const fn spr(self) -> crate::common::Reg<regs::Spr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x018cusize) as _) }
    }
    #[doc = "DMA2D general purpose flag configuration register."]
    #[inline(always)]
    pub const fn gpfcr(self) -> crate::common::Reg<regs::Gpfcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "DMA2D general purpose flag register."]
    #[inline(always)]
    pub const fn gpfr(self) -> crate::common::Reg<regs::Gpfr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "DMA2D general purpose flag set register."]
    #[inline(always)]
    pub const fn gpfsr(self) -> crate::common::Reg<regs::Gpfsr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0208usize) as _) }
    }
    #[doc = "DMA2D general purpose flag reset register."]
    #[inline(always)]
    pub const fn gpfrr(self) -> crate::common::Reg<regs::Gpfrr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x020cusize) as _) }
    }
    #[doc = "DMA2D command list configuration register."]
    #[inline(always)]
    pub const fn clcr(self) -> crate::common::Reg<regs::Clcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0240usize) as _) }
    }
    #[doc = "DMA2D command list status register."]
    #[inline(always)]
    pub const fn clsr(self) -> crate::common::Reg<regs::Clsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0244usize) as _) }
    }
    #[doc = "DMA2D ring buffer base address register."]
    #[inline(always)]
    pub const fn rbbar(self) -> crate::common::Reg<regs::Rbbar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0250usize) as _) }
    }
    #[doc = "DMA2D ring buffer head pointer register."]
    #[inline(always)]
    pub const fn rbhpr(self) -> crate::common::Reg<regs::Rbhpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0254usize) as _) }
    }
    #[doc = "DMA2D ring buffer write pointer register."]
    #[inline(always)]
    pub const fn rbwpr(self) -> crate::common::Reg<regs::Rbwpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0258usize) as _) }
    }
    #[doc = "DMA2D linear buffer current base address register."]
    #[inline(always)]
    pub const fn lbcbar(self) -> crate::common::Reg<regs::Lbcbar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0260usize) as _) }
    }
    #[doc = "DMA2D linear buffer current size register."]
    #[inline(always)]
    pub const fn lbcsr(self) -> crate::common::Reg<regs::Lbcsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0264usize) as _) }
    }
    #[doc = "DMA2D linear buffer current address register."]
    #[inline(always)]
    pub const fn lbcar(self) -> crate::common::Reg<regs::Lbcar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0268usize) as _) }
    }
    #[doc = "DMA2D foreground CLUT0."]
    #[inline(always)]
    pub const fn fgclut(self, n: usize) -> crate::common::Reg<regs::Clut, crate::common::RW> {
        assert!(n < 256usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0400usize + n * 4usize) as _) }
    }
    #[doc = "DMA2D background CLUT0."]
    #[inline(always)]
    pub const fn bgclut(self, n: usize) -> crate::common::Reg<regs::Clut, crate::common::RW> {
        assert!(n < 256usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0800usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "DMA2D AHB master timer configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Amtcr(pub u32);
    impl Amtcr {
        #[doc = "Dead-time functionality enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Dead-time functionality enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Dead time."]
        #[must_use]
        #[inline(always)]
        pub const fn dt(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Dead time."]
        #[inline(always)]
        pub const fn set_dt(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
    }
    impl Default for Amtcr {
        #[inline(always)]
        fn default() -> Amtcr {
            Amtcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Amtcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Amtcr")
                .field("en", &self.en())
                .field("dt", &self.dt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Amtcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Amtcr {{ en: {=bool:?}, dt: {=u8:?} }}", self.en(), self.dt())
        }
    }
    #[doc = "DMA2D background CLUT memory address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bgcmar(pub u32);
    impl Bgcmar {
        #[doc = "Memory address."]
        #[must_use]
        #[inline(always)]
        pub const fn ma(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Memory address."]
        #[inline(always)]
        pub const fn set_ma(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Bgcmar {
        #[inline(always)]
        fn default() -> Bgcmar {
            Bgcmar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bgcmar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bgcmar").field("ma", &self.ma()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bgcmar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Bgcmar {{ ma: {=u32:?} }}", self.ma())
        }
    }
    #[doc = "DMA2D background color register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bgcolr(pub u32);
    impl Bgcolr {
        #[doc = "Blue value for the A1, A2, A4 or A8 mode of the foreground image."]
        #[must_use]
        #[inline(always)]
        pub const fn blue(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Blue value for the A1, A2, A4 or A8 mode of the foreground image."]
        #[inline(always)]
        pub const fn set_blue(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Green value for the A1, A2, A4 or A8 mode of the foreground image."]
        #[must_use]
        #[inline(always)]
        pub const fn green(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Green value for the A1, A2, A4 or A8 mode of the foreground image."]
        #[inline(always)]
        pub const fn set_green(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Red value for the A1, A2, A4 or A8 mode of the layer image."]
        #[must_use]
        #[inline(always)]
        pub const fn red(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Red value for the A1, A2, A4 or A8 mode of the layer image."]
        #[inline(always)]
        pub const fn set_red(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
    }
    impl Default for Bgcolr {
        #[inline(always)]
        fn default() -> Bgcolr {
            Bgcolr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bgcolr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bgcolr")
                .field("blue", &self.blue())
                .field("green", &self.green())
                .field("red", &self.red())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bgcolr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bgcolr {{ blue: {=u8:?}, green: {=u8:?}, red: {=u8:?} }}",
                self.blue(),
                self.green(),
                self.red()
            )
        }
    }
    #[doc = "DMA2D background memory address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bgmar(pub u32);
    impl Bgmar {
        #[doc = "Memory address."]
        #[must_use]
        #[inline(always)]
        pub const fn ma(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Memory address."]
        #[inline(always)]
        pub const fn set_ma(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Bgmar {
        #[inline(always)]
        fn default() -> Bgmar {
            Bgmar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bgmar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bgmar").field("ma", &self.ma()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bgmar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Bgmar {{ ma: {=u32:?} }}", self.ma())
        }
    }
    #[doc = "DMA2D background memory skip register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bgmsr(pub u32);
    impl Bgmsr {
        #[doc = "Horizontal pre pixels."]
        #[must_use]
        #[inline(always)]
        pub const fn hpre(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Horizontal pre pixels."]
        #[inline(always)]
        pub const fn set_hpre(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Horizontal trailing pixels."]
        #[must_use]
        #[inline(always)]
        pub const fn htrail(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Horizontal trailing pixels."]
        #[inline(always)]
        pub const fn set_htrail(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Vertical pre lines."]
        #[must_use]
        #[inline(always)]
        pub const fn vpre(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Vertical pre lines."]
        #[inline(always)]
        pub const fn set_vpre(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Vertical trailing lines."]
        #[must_use]
        #[inline(always)]
        pub const fn vtrail(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x0f;
            val as u8
        }
        #[doc = "Vertical trailing lines."]
        #[inline(always)]
        pub const fn set_vtrail(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 24usize)) | (((val as u32) & 0x0f) << 24usize);
        }
    }
    impl Default for Bgmsr {
        #[inline(always)]
        fn default() -> Bgmsr {
            Bgmsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bgmsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bgmsr")
                .field("hpre", &self.hpre())
                .field("htrail", &self.htrail())
                .field("vpre", &self.vpre())
                .field("vtrail", &self.vtrail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bgmsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bgmsr {{ hpre: {=u8:?}, htrail: {=u8:?}, vpre: {=u8:?}, vtrail: {=u8:?} }}",
                self.hpre(),
                self.htrail(),
                self.vpre(),
                self.vtrail()
            )
        }
    }
    #[doc = "DMA2D background offset register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bgor(pub u32);
    impl Bgor {
        #[doc = "Line offset."]
        #[must_use]
        #[inline(always)]
        pub const fn lo(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Line offset."]
        #[inline(always)]
        pub const fn set_lo(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Bgor {
        #[inline(always)]
        fn default() -> Bgor {
            Bgor(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bgor {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bgor").field("lo", &self.lo()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bgor {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Bgor {{ lo: {=u16:?} }}", self.lo())
        }
    }
    #[doc = "DMA2D background PFC control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bgpfccr(pub u32);
    impl Bgpfccr {
        #[doc = "Color mode."]
        #[must_use]
        #[inline(always)]
        pub const fn cm(&self) -> super::vals::BgpfccrCm {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::BgpfccrCm::from_bits(val as u8)
        }
        #[doc = "Color mode."]
        #[inline(always)]
        pub const fn set_cm(&mut self, val: super::vals::BgpfccrCm) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "Start."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> super::vals::BgpfccrStart {
            let val = (self.0 >> 5usize) & 0x01;
            super::vals::BgpfccrStart::from_bits(val as u8)
        }
        #[doc = "Start."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: super::vals::BgpfccrStart) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
        }
        #[doc = "CLUT size."]
        #[must_use]
        #[inline(always)]
        pub const fn cs(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "CLUT size."]
        #[inline(always)]
        pub const fn set_cs(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Alpha mode."]
        #[must_use]
        #[inline(always)]
        pub const fn am(&self) -> super::vals::BgpfccrAm {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::BgpfccrAm::from_bits(val as u8)
        }
        #[doc = "Alpha mode."]
        #[inline(always)]
        pub const fn set_am(&mut self, val: super::vals::BgpfccrAm) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Chroma sub-sampling."]
        #[must_use]
        #[inline(always)]
        pub const fn css(&self) -> super::vals::BgpfccrCss {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::BgpfccrCss::from_bits(val as u8)
        }
        #[doc = "Chroma sub-sampling."]
        #[inline(always)]
        pub const fn set_css(&mut self, val: super::vals::BgpfccrCss) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Alpha inverted."]
        #[must_use]
        #[inline(always)]
        pub const fn ai(&self) -> super::vals::BgpfccrAi {
            let val = (self.0 >> 20usize) & 0x01;
            super::vals::BgpfccrAi::from_bits(val as u8)
        }
        #[doc = "Alpha inverted."]
        #[inline(always)]
        pub const fn set_ai(&mut self, val: super::vals::BgpfccrAi) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val.to_bits() as u32) & 0x01) << 20usize);
        }
        #[doc = "Red/Blue swap."]
        #[must_use]
        #[inline(always)]
        pub const fn rbs(&self) -> super::vals::BgpfccrRbs {
            let val = (self.0 >> 21usize) & 0x01;
            super::vals::BgpfccrRbs::from_bits(val as u8)
        }
        #[doc = "Red/Blue swap."]
        #[inline(always)]
        pub const fn set_rbs(&mut self, val: super::vals::BgpfccrRbs) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val.to_bits() as u32) & 0x01) << 21usize);
        }
        #[doc = "Alpha position."]
        #[must_use]
        #[inline(always)]
        pub const fn apos(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Alpha position."]
        #[inline(always)]
        pub const fn set_apos(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Alpha value."]
        #[must_use]
        #[inline(always)]
        pub const fn alpha(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Alpha value."]
        #[inline(always)]
        pub const fn set_alpha(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Bgpfccr {
        #[inline(always)]
        fn default() -> Bgpfccr {
            Bgpfccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bgpfccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bgpfccr")
                .field("cm", &self.cm())
                .field("start", &self.start())
                .field("cs", &self.cs())
                .field("am", &self.am())
                .field("css", &self.css())
                .field("ai", &self.ai())
                .field("rbs", &self.rbs())
                .field("apos", &self.apos())
                .field("alpha", &self.alpha())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bgpfccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bgpfccr {{ cm: {:?}, start: {:?}, cs: {=u8:?}, am: {:?}, css: {:?}, ai: {:?}, rbs: {:?}, apos: {=bool:?}, alpha: {=u8:?} }}",
                self.cm(),
                self.start(),
                self.cs(),
                self.am(),
                self.css(),
                self.ai(),
                self.rbs(),
                self.apos(),
                self.alpha()
            )
        }
    }
    #[doc = "DMA2D command list configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clcr(pub u32);
    impl Clcr {
        #[doc = "Start."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Start."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Suspend."]
        #[must_use]
        #[inline(always)]
        pub const fn susp(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Suspend."]
        #[inline(always)]
        pub const fn set_susp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Abort."]
        #[must_use]
        #[inline(always)]
        pub const fn abort(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Abort."]
        #[inline(always)]
        pub const fn set_abort(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Ring buffer size."]
        #[must_use]
        #[inline(always)]
        pub const fn rbs(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x07;
            val as u8
        }
        #[doc = "Ring buffer size."]
        #[inline(always)]
        pub const fn set_rbs(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
        }
    }
    impl Default for Clcr {
        #[inline(always)]
        fn default() -> Clcr {
            Clcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Clcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clcr")
                .field("start", &self.start())
                .field("susp", &self.susp())
                .field("abort", &self.abort())
                .field("rbs", &self.rbs())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Clcr {{ start: {=bool:?}, susp: {=bool:?}, abort: {=bool:?}, rbs: {=u8:?} }}",
                self.start(),
                self.susp(),
                self.abort(),
                self.rbs()
            )
        }
    }
    #[doc = "DMA2D command list status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clsr(pub u32);
    impl Clsr {
        #[doc = "SUSP bit suspend."]
        #[must_use]
        #[inline(always)]
        pub const fn susps(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "SUSP bit suspend."]
        #[inline(always)]
        pub const fn set_susps(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "General purpose flag 0 suspend."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf0s(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 0 suspend."]
        #[inline(always)]
        pub const fn set_gpf0s(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "General purpose flag 1 suspend."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf1s(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 1 suspend."]
        #[inline(always)]
        pub const fn set_gpf1s(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "General purpose flag 2 suspend."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf2s(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 2 suspend."]
        #[inline(always)]
        pub const fn set_gpf2s(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "General purpose flag 3 suspend."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf3s(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 3 suspend."]
        #[inline(always)]
        pub const fn set_gpf3s(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Linear command list read error."]
        #[must_use]
        #[inline(always)]
        pub const fn lclre(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Linear command list read error."]
        #[inline(always)]
        pub const fn set_lclre(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Linear command list instruction error."]
        #[must_use]
        #[inline(always)]
        pub const fn lclie(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Linear command list instruction error."]
        #[inline(always)]
        pub const fn set_lclie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Linear command list multiple start error."]
        #[must_use]
        #[inline(always)]
        pub const fn lclmse(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Linear command list multiple start error."]
        #[inline(always)]
        pub const fn set_lclmse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Clsr {
        #[inline(always)]
        fn default() -> Clsr {
            Clsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Clsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clsr")
                .field("susps", &self.susps())
                .field("gpf0s", &self.gpf0s())
                .field("gpf1s", &self.gpf1s())
                .field("gpf2s", &self.gpf2s())
                .field("gpf3s", &self.gpf3s())
                .field("lclre", &self.lclre())
                .field("lclie", &self.lclie())
                .field("lclmse", &self.lclmse())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Clsr {{ susps: {=bool:?}, gpf0s: {=bool:?}, gpf1s: {=bool:?}, gpf2s: {=bool:?}, gpf3s: {=bool:?}, lclre: {=bool:?}, lclie: {=bool:?}, lclmse: {=bool:?} }}",
                self.susps(),
                self.gpf0s(),
                self.gpf1s(),
                self.gpf2s(),
                self.gpf3s(),
                self.lclre(),
                self.lclie(),
                self.lclmse()
            )
        }
    }
    #[doc = "DMA2D background CLUT0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clut(pub u32);
    impl Clut {
        #[doc = "Blue."]
        #[must_use]
        #[inline(always)]
        pub const fn blue(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Blue."]
        #[inline(always)]
        pub const fn set_blue(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Green."]
        #[must_use]
        #[inline(always)]
        pub const fn green(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Green."]
        #[inline(always)]
        pub const fn set_green(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Red."]
        #[must_use]
        #[inline(always)]
        pub const fn red(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Red."]
        #[inline(always)]
        pub const fn set_red(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Alpha."]
        #[must_use]
        #[inline(always)]
        pub const fn alpha(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Alpha."]
        #[inline(always)]
        pub const fn set_alpha(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Clut {
        #[inline(always)]
        fn default() -> Clut {
            Clut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Clut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clut")
                .field("blue", &self.blue())
                .field("green", &self.green())
                .field("red", &self.red())
                .field("alpha", &self.alpha())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Clut {{ blue: {=u8:?}, green: {=u8:?}, red: {=u8:?}, alpha: {=u8:?} }}",
                self.blue(),
                self.green(),
                self.red(),
                self.alpha()
            )
        }
    }
    #[doc = "DMA2D control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Start."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> super::vals::CrStart {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::CrStart::from_bits(val as u8)
        }
        #[doc = "Start."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: super::vals::CrStart) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Suspend."]
        #[must_use]
        #[inline(always)]
        pub const fn susp(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Suspend."]
        #[inline(always)]
        pub const fn set_susp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Abort."]
        #[must_use]
        #[inline(always)]
        pub const fn abort(&self) -> super::vals::Abort {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Abort::from_bits(val as u8)
        }
        #[doc = "Abort."]
        #[inline(always)]
        pub const fn set_abort(&mut self, val: super::vals::Abort) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "Line offset mode."]
        #[must_use]
        #[inline(always)]
        pub const fn lom(&self) -> super::vals::Lom {
            let val = (self.0 >> 6usize) & 0x01;
            super::vals::Lom::from_bits(val as u8)
        }
        #[doc = "Line offset mode."]
        #[inline(always)]
        pub const fn set_lom(&mut self, val: super::vals::Lom) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
        }
        #[doc = "DMA2D mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Mode {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "DMA2D mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Mode) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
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
                .field("start", &self.start())
                .field("susp", &self.susp())
                .field("abort", &self.abort())
                .field("lom", &self.lom())
                .field("mode", &self.mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ start: {:?}, susp: {=bool:?}, abort: {:?}, lom: {:?}, mode: {:?} }}",
                self.start(),
                self.susp(),
                self.abort(),
                self.lom(),
                self.mode()
            )
        }
    }
    #[doc = "DMA2D foreground CLUT memory address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fgcmar(pub u32);
    impl Fgcmar {
        #[doc = "Memory address."]
        #[must_use]
        #[inline(always)]
        pub const fn ma(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Memory address."]
        #[inline(always)]
        pub const fn set_ma(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Fgcmar {
        #[inline(always)]
        fn default() -> Fgcmar {
            Fgcmar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fgcmar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fgcmar").field("ma", &self.ma()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fgcmar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fgcmar {{ ma: {=u32:?} }}", self.ma())
        }
    }
    #[doc = "DMA2D foreground color register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fgcolr(pub u32);
    impl Fgcolr {
        #[doc = "Blue value for the A1, A2, A4 or A8 mode of the foreground image."]
        #[must_use]
        #[inline(always)]
        pub const fn blue(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Blue value for the A1, A2, A4 or A8 mode of the foreground image."]
        #[inline(always)]
        pub const fn set_blue(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Green value for the A1, A2, A4 or A8 mode of the foreground image."]
        #[must_use]
        #[inline(always)]
        pub const fn green(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Green value for the A1, A2, A4 or A8 mode of the foreground image."]
        #[inline(always)]
        pub const fn set_green(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Red value for the A1, A2, A4 or A8 mode of the layer image."]
        #[must_use]
        #[inline(always)]
        pub const fn red(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Red value for the A1, A2, A4 or A8 mode of the layer image."]
        #[inline(always)]
        pub const fn set_red(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
    }
    impl Default for Fgcolr {
        #[inline(always)]
        fn default() -> Fgcolr {
            Fgcolr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fgcolr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fgcolr")
                .field("blue", &self.blue())
                .field("green", &self.green())
                .field("red", &self.red())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fgcolr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fgcolr {{ blue: {=u8:?}, green: {=u8:?}, red: {=u8:?} }}",
                self.blue(),
                self.green(),
                self.red()
            )
        }
    }
    #[doc = "DMA2D foreground memory address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fgmar(pub u32);
    impl Fgmar {
        #[doc = "Memory address."]
        #[must_use]
        #[inline(always)]
        pub const fn ma(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Memory address."]
        #[inline(always)]
        pub const fn set_ma(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Fgmar {
        #[inline(always)]
        fn default() -> Fgmar {
            Fgmar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fgmar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fgmar").field("ma", &self.ma()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fgmar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fgmar {{ ma: {=u32:?} }}", self.ma())
        }
    }
    #[doc = "DMA2D foreground memory skip register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fgmsr(pub u32);
    impl Fgmsr {
        #[doc = "Horizontal pre pixels."]
        #[must_use]
        #[inline(always)]
        pub const fn hpre(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Horizontal pre pixels."]
        #[inline(always)]
        pub const fn set_hpre(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Horizontal trailing pixels."]
        #[must_use]
        #[inline(always)]
        pub const fn htrail(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Horizontal trailing pixels."]
        #[inline(always)]
        pub const fn set_htrail(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Vertical pre lines."]
        #[must_use]
        #[inline(always)]
        pub const fn vpre(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Vertical pre lines."]
        #[inline(always)]
        pub const fn set_vpre(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Vertical trailing lines."]
        #[must_use]
        #[inline(always)]
        pub const fn vtrail(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x0f;
            val as u8
        }
        #[doc = "Vertical trailing lines."]
        #[inline(always)]
        pub const fn set_vtrail(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 24usize)) | (((val as u32) & 0x0f) << 24usize);
        }
    }
    impl Default for Fgmsr {
        #[inline(always)]
        fn default() -> Fgmsr {
            Fgmsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fgmsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fgmsr")
                .field("hpre", &self.hpre())
                .field("htrail", &self.htrail())
                .field("vpre", &self.vpre())
                .field("vtrail", &self.vtrail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fgmsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fgmsr {{ hpre: {=u8:?}, htrail: {=u8:?}, vpre: {=u8:?}, vtrail: {=u8:?} }}",
                self.hpre(),
                self.htrail(),
                self.vpre(),
                self.vtrail()
            )
        }
    }
    #[doc = "DMA2D foreground offset register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fgor(pub u32);
    impl Fgor {
        #[doc = "Line offset."]
        #[must_use]
        #[inline(always)]
        pub const fn lo(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Line offset."]
        #[inline(always)]
        pub const fn set_lo(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Fgor {
        #[inline(always)]
        fn default() -> Fgor {
            Fgor(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fgor {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fgor").field("lo", &self.lo()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fgor {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fgor {{ lo: {=u16:?} }}", self.lo())
        }
    }
    #[doc = "DMA2D foreground PFC control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fgpfccr(pub u32);
    impl Fgpfccr {
        #[doc = "Color mode."]
        #[must_use]
        #[inline(always)]
        pub const fn cm(&self) -> super::vals::FgpfccrCm {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::FgpfccrCm::from_bits(val as u8)
        }
        #[doc = "Color mode."]
        #[inline(always)]
        pub const fn set_cm(&mut self, val: super::vals::FgpfccrCm) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "Start."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> super::vals::FgpfccrStart {
            let val = (self.0 >> 5usize) & 0x01;
            super::vals::FgpfccrStart::from_bits(val as u8)
        }
        #[doc = "Start."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: super::vals::FgpfccrStart) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
        }
        #[doc = "CLUT size."]
        #[must_use]
        #[inline(always)]
        pub const fn cs(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "CLUT size."]
        #[inline(always)]
        pub const fn set_cs(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Alpha mode."]
        #[must_use]
        #[inline(always)]
        pub const fn am(&self) -> super::vals::FgpfccrAm {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::FgpfccrAm::from_bits(val as u8)
        }
        #[doc = "Alpha mode."]
        #[inline(always)]
        pub const fn set_am(&mut self, val: super::vals::FgpfccrAm) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Chroma sub-sampling."]
        #[must_use]
        #[inline(always)]
        pub const fn css(&self) -> super::vals::FgpfccrCss {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::FgpfccrCss::from_bits(val as u8)
        }
        #[doc = "Chroma sub-sampling."]
        #[inline(always)]
        pub const fn set_css(&mut self, val: super::vals::FgpfccrCss) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Alpha inverted."]
        #[must_use]
        #[inline(always)]
        pub const fn ai(&self) -> super::vals::FgpfccrAi {
            let val = (self.0 >> 20usize) & 0x01;
            super::vals::FgpfccrAi::from_bits(val as u8)
        }
        #[doc = "Alpha inverted."]
        #[inline(always)]
        pub const fn set_ai(&mut self, val: super::vals::FgpfccrAi) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val.to_bits() as u32) & 0x01) << 20usize);
        }
        #[doc = "Red/Blue swap."]
        #[must_use]
        #[inline(always)]
        pub const fn rbs(&self) -> super::vals::FgpfccrRbs {
            let val = (self.0 >> 21usize) & 0x01;
            super::vals::FgpfccrRbs::from_bits(val as u8)
        }
        #[doc = "Red/Blue swap."]
        #[inline(always)]
        pub const fn set_rbs(&mut self, val: super::vals::FgpfccrRbs) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val.to_bits() as u32) & 0x01) << 21usize);
        }
        #[doc = "Alpha position."]
        #[must_use]
        #[inline(always)]
        pub const fn apos(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Alpha position."]
        #[inline(always)]
        pub const fn set_apos(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Alpha value."]
        #[must_use]
        #[inline(always)]
        pub const fn alpha(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Alpha value."]
        #[inline(always)]
        pub const fn set_alpha(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Fgpfccr {
        #[inline(always)]
        fn default() -> Fgpfccr {
            Fgpfccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fgpfccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fgpfccr")
                .field("cm", &self.cm())
                .field("start", &self.start())
                .field("cs", &self.cs())
                .field("am", &self.am())
                .field("css", &self.css())
                .field("ai", &self.ai())
                .field("rbs", &self.rbs())
                .field("apos", &self.apos())
                .field("alpha", &self.alpha())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fgpfccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fgpfccr {{ cm: {:?}, start: {:?}, cs: {=u8:?}, am: {:?}, css: {:?}, ai: {:?}, rbs: {:?}, apos: {=bool:?}, alpha: {=u8:?} }}",
                self.cm(),
                self.start(),
                self.cs(),
                self.am(),
                self.css(),
                self.ai(),
                self.rbs(),
                self.apos(),
                self.alpha()
            )
        }
    }
    #[doc = "DMA2D general purpose flag configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gpfcr(pub u32);
    impl Gpfcr {
        #[doc = "General purpose flag 0 interrupt configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf0ic(&self) -> super::vals::Gpfic {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Gpfic::from_bits(val as u8)
        }
        #[doc = "General purpose flag 0 interrupt configuration."]
        #[inline(always)]
        pub const fn set_gpf0ic(&mut self, val: super::vals::Gpfic) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "General purpose flag 1 interrupt configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf1ic(&self) -> super::vals::Gpfic {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Gpfic::from_bits(val as u8)
        }
        #[doc = "General purpose flag 1 interrupt configuration."]
        #[inline(always)]
        pub const fn set_gpf1ic(&mut self, val: super::vals::Gpfic) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "General purpose flag 2 interrupt configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf2ic(&self) -> super::vals::Gpfic {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Gpfic::from_bits(val as u8)
        }
        #[doc = "General purpose flag 2 interrupt configuration."]
        #[inline(always)]
        pub const fn set_gpf2ic(&mut self, val: super::vals::Gpfic) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "General purpose flag 3 interrupt configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf3ic(&self) -> super::vals::Gpfic {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Gpfic::from_bits(val as u8)
        }
        #[doc = "General purpose flag 3 interrupt configuration."]
        #[inline(always)]
        pub const fn set_gpf3ic(&mut self, val: super::vals::Gpfic) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "General purpose flag 0 suspend configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf0sc(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 0 suspend configuration."]
        #[inline(always)]
        pub const fn set_gpf0sc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "General purpose flag 1 suspend configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf1sc(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 1 suspend configuration."]
        #[inline(always)]
        pub const fn set_gpf1sc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "General purpose flag 2 suspend configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf2sc(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 2 suspend configuration."]
        #[inline(always)]
        pub const fn set_gpf2sc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "General purpose flag 3 suspend configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf3sc(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 3 suspend configuration."]
        #[inline(always)]
        pub const fn set_gpf3sc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Gpfcr {
        #[inline(always)]
        fn default() -> Gpfcr {
            Gpfcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gpfcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gpfcr")
                .field("gpf0ic", &self.gpf0ic())
                .field("gpf1ic", &self.gpf1ic())
                .field("gpf2ic", &self.gpf2ic())
                .field("gpf3ic", &self.gpf3ic())
                .field("gpf0sc", &self.gpf0sc())
                .field("gpf1sc", &self.gpf1sc())
                .field("gpf2sc", &self.gpf2sc())
                .field("gpf3sc", &self.gpf3sc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gpfcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gpfcr {{ gpf0ic: {:?}, gpf1ic: {:?}, gpf2ic: {:?}, gpf3ic: {:?}, gpf0sc: {=bool:?}, gpf1sc: {=bool:?}, gpf2sc: {=bool:?}, gpf3sc: {=bool:?} }}",
                self.gpf0ic(),
                self.gpf1ic(),
                self.gpf2ic(),
                self.gpf3ic(),
                self.gpf0sc(),
                self.gpf1sc(),
                self.gpf2sc(),
                self.gpf3sc()
            )
        }
    }
    #[doc = "DMA2D general purpose flag register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gpfr(pub u32);
    impl Gpfr {
        #[doc = "General purpose flag 0."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 0."]
        #[inline(always)]
        pub const fn set_gpf0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "General purpose flag 1."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 1."]
        #[inline(always)]
        pub const fn set_gpf1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "General purpose flag 2."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 2."]
        #[inline(always)]
        pub const fn set_gpf2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "General purpose flag 3."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 3."]
        #[inline(always)]
        pub const fn set_gpf3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Gpfr {
        #[inline(always)]
        fn default() -> Gpfr {
            Gpfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gpfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gpfr")
                .field("gpf0", &self.gpf0())
                .field("gpf1", &self.gpf1())
                .field("gpf2", &self.gpf2())
                .field("gpf3", &self.gpf3())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gpfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gpfr {{ gpf0: {=bool:?}, gpf1: {=bool:?}, gpf2: {=bool:?}, gpf3: {=bool:?} }}",
                self.gpf0(),
                self.gpf1(),
                self.gpf2(),
                self.gpf3()
            )
        }
    }
    #[doc = "DMA2D general purpose flag reset register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gpfrr(pub u32);
    impl Gpfrr {
        #[doc = "Reset general purpose flag 0."]
        #[must_use]
        #[inline(always)]
        pub const fn rgpf0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Reset general purpose flag 0."]
        #[inline(always)]
        pub const fn set_rgpf0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Reset general purpose flag 1."]
        #[must_use]
        #[inline(always)]
        pub const fn rgpf1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Reset general purpose flag 1."]
        #[inline(always)]
        pub const fn set_rgpf1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Reset general purpose flag 2."]
        #[must_use]
        #[inline(always)]
        pub const fn rgpf2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Reset general purpose flag 2."]
        #[inline(always)]
        pub const fn set_rgpf2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Reset general purpose flag 3."]
        #[must_use]
        #[inline(always)]
        pub const fn rgpf3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Reset general purpose flag 3."]
        #[inline(always)]
        pub const fn set_rgpf3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Gpfrr {
        #[inline(always)]
        fn default() -> Gpfrr {
            Gpfrr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gpfrr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gpfrr")
                .field("rgpf0", &self.rgpf0())
                .field("rgpf1", &self.rgpf1())
                .field("rgpf2", &self.rgpf2())
                .field("rgpf3", &self.rgpf3())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gpfrr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gpfrr {{ rgpf0: {=bool:?}, rgpf1: {=bool:?}, rgpf2: {=bool:?}, rgpf3: {=bool:?} }}",
                self.rgpf0(),
                self.rgpf1(),
                self.rgpf2(),
                self.rgpf3()
            )
        }
    }
    #[doc = "DMA2D general purpose flag set register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gpfsr(pub u32);
    impl Gpfsr {
        #[doc = "Set general purpose flag 0."]
        #[must_use]
        #[inline(always)]
        pub const fn sgpf0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Set general purpose flag 0."]
        #[inline(always)]
        pub const fn set_sgpf0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Set general purpose flag 1."]
        #[must_use]
        #[inline(always)]
        pub const fn sgpf1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Set general purpose flag 1."]
        #[inline(always)]
        pub const fn set_sgpf1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Set general purpose flag 2."]
        #[must_use]
        #[inline(always)]
        pub const fn sgpf2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Set general purpose flag 2."]
        #[inline(always)]
        pub const fn set_sgpf2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Set general purpose flag 3."]
        #[must_use]
        #[inline(always)]
        pub const fn sgpf3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Set general purpose flag 3."]
        #[inline(always)]
        pub const fn set_sgpf3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Gpfsr {
        #[inline(always)]
        fn default() -> Gpfsr {
            Gpfsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gpfsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gpfsr")
                .field("sgpf0", &self.sgpf0())
                .field("sgpf1", &self.sgpf1())
                .field("sgpf2", &self.sgpf2())
                .field("sgpf3", &self.sgpf3())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gpfsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gpfsr {{ sgpf0: {=bool:?}, sgpf1: {=bool:?}, sgpf2: {=bool:?}, sgpf3: {=bool:?} }}",
                self.sgpf0(),
                self.sgpf1(),
                self.sgpf2(),
                self.sgpf3()
            )
        }
    }
    #[doc = "DMA2D interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "Transfer error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn teie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer error interrupt enable."]
        #[inline(always)]
        pub const fn set_teie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Transfer complete interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tcie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer complete interrupt enable."]
        #[inline(always)]
        pub const fn set_tcie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Transfer watermark interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn twie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer watermark interrupt enable."]
        #[inline(always)]
        pub const fn set_twie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "CLUT access error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn caeie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "CLUT access error interrupt enable."]
        #[inline(always)]
        pub const fn set_caeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "CLUT transfer complete interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ctcie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "CLUT transfer complete interrupt enable."]
        #[inline(always)]
        pub const fn set_ctcie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Configuration error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ceie(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Configuration error interrupt enable."]
        #[inline(always)]
        pub const fn set_ceie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Ring buffer completed interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rbcie(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Ring buffer completed interrupt enable."]
        #[inline(always)]
        pub const fn set_rbcie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Ring buffer error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rbeie(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Ring buffer error interrupt enable."]
        #[inline(always)]
        pub const fn set_rbeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Command list suspended interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn clsie(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Command list suspended interrupt enable."]
        #[inline(always)]
        pub const fn set_clsie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Command list error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cleie(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Command list error interrupt enable."]
        #[inline(always)]
        pub const fn set_cleie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "General purpose flag 0 interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf0ie(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 0 interrupt enable."]
        #[inline(always)]
        pub const fn set_gpf0ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "General purpose flag 1 interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf1ie(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 1 interrupt enable."]
        #[inline(always)]
        pub const fn set_gpf1ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "General purpose flag 2 interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf2ie(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 2 interrupt enable."]
        #[inline(always)]
        pub const fn set_gpf2ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "General purpose flag 3 interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf3ie(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 3 interrupt enable."]
        #[inline(always)]
        pub const fn set_gpf3ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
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
                .field("teie", &self.teie())
                .field("tcie", &self.tcie())
                .field("twie", &self.twie())
                .field("caeie", &self.caeie())
                .field("ctcie", &self.ctcie())
                .field("ceie", &self.ceie())
                .field("rbcie", &self.rbcie())
                .field("rbeie", &self.rbeie())
                .field("clsie", &self.clsie())
                .field("cleie", &self.cleie())
                .field("gpf0ie", &self.gpf0ie())
                .field("gpf1ie", &self.gpf1ie())
                .field("gpf2ie", &self.gpf2ie())
                .field("gpf3ie", &self.gpf3ie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier {{ teie: {=bool:?}, tcie: {=bool:?}, twie: {=bool:?}, caeie: {=bool:?}, ctcie: {=bool:?}, ceie: {=bool:?}, rbcie: {=bool:?}, rbeie: {=bool:?}, clsie: {=bool:?}, cleie: {=bool:?}, gpf0ie: {=bool:?}, gpf1ie: {=bool:?}, gpf2ie: {=bool:?}, gpf3ie: {=bool:?} }}",
                self.teie(),
                self.tcie(),
                self.twie(),
                self.caeie(),
                self.ctcie(),
                self.ceie(),
                self.rbcie(),
                self.rbeie(),
                self.clsie(),
                self.cleie(),
                self.gpf0ie(),
                self.gpf1ie(),
                self.gpf2ie(),
                self.gpf3ie()
            )
        }
    }
    #[doc = "DMA2D interrupt flag clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ifcr(pub u32);
    impl Ifcr {
        #[doc = "Clear transfer error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cteif(&self) -> super::vals::Cteif {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Cteif::from_bits(val as u8)
        }
        #[doc = "Clear transfer error interrupt flag."]
        #[inline(always)]
        pub const fn set_cteif(&mut self, val: super::vals::Cteif) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear transfer complete interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ctcif(&self) -> super::vals::Ctcif {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Ctcif::from_bits(val as u8)
        }
        #[doc = "Clear transfer complete interrupt flag."]
        #[inline(always)]
        pub const fn set_ctcif(&mut self, val: super::vals::Ctcif) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Clear transfer watermark interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ctwif(&self) -> super::vals::Ctwif {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Ctwif::from_bits(val as u8)
        }
        #[doc = "Clear transfer watermark interrupt flag."]
        #[inline(always)]
        pub const fn set_ctwif(&mut self, val: super::vals::Ctwif) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "Clear CLUT access error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccaeif(&self) -> super::vals::Ccaeif {
            let val = (self.0 >> 3usize) & 0x01;
            super::vals::Ccaeif::from_bits(val as u8)
        }
        #[doc = "Clear CLUT access error interrupt flag."]
        #[inline(always)]
        pub const fn set_ccaeif(&mut self, val: super::vals::Ccaeif) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
        }
        #[doc = "Clear CLUT transfer complete interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cctcif(&self) -> super::vals::Cctcif {
            let val = (self.0 >> 4usize) & 0x01;
            super::vals::Cctcif::from_bits(val as u8)
        }
        #[doc = "Clear CLUT transfer complete interrupt flag."]
        #[inline(always)]
        pub const fn set_cctcif(&mut self, val: super::vals::Cctcif) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
        }
        #[doc = "Clear configuration error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cceif(&self) -> super::vals::Cceif {
            let val = (self.0 >> 5usize) & 0x01;
            super::vals::Cceif::from_bits(val as u8)
        }
        #[doc = "Clear configuration error interrupt flag."]
        #[inline(always)]
        pub const fn set_cceif(&mut self, val: super::vals::Cceif) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
        }
        #[doc = "Clear ring buffer completed interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn crbcif(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Clear ring buffer completed interrupt flag."]
        #[inline(always)]
        pub const fn set_crbcif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Clear ring buffer error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn crbeif(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Clear ring buffer error interrupt flag."]
        #[inline(always)]
        pub const fn set_crbeif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Clear command list suspended interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cclsif(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Clear command list suspended interrupt flag."]
        #[inline(always)]
        pub const fn set_cclsif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Clear command list error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccleif(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Clear command list error interrupt flag."]
        #[inline(always)]
        pub const fn set_ccleif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Clear general purpose flag 0 interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cgpf0if(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Clear general purpose flag 0 interrupt flag."]
        #[inline(always)]
        pub const fn set_cgpf0if(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Clear general purpose flag 1interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cgpf1if(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Clear general purpose flag 1interrupt flag."]
        #[inline(always)]
        pub const fn set_cgpf1if(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Clear general purpose flag 2 interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cgpf2if(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Clear general purpose flag 2 interrupt flag."]
        #[inline(always)]
        pub const fn set_cgpf2if(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Clear general purpose flag 3 interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cgpf3if(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Clear general purpose flag 3 interrupt flag."]
        #[inline(always)]
        pub const fn set_cgpf3if(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ifcr {
        #[inline(always)]
        fn default() -> Ifcr {
            Ifcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ifcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ifcr")
                .field("cteif", &self.cteif())
                .field("ctcif", &self.ctcif())
                .field("ctwif", &self.ctwif())
                .field("ccaeif", &self.ccaeif())
                .field("cctcif", &self.cctcif())
                .field("cceif", &self.cceif())
                .field("crbcif", &self.crbcif())
                .field("crbeif", &self.crbeif())
                .field("cclsif", &self.cclsif())
                .field("ccleif", &self.ccleif())
                .field("cgpf0if", &self.cgpf0if())
                .field("cgpf1if", &self.cgpf1if())
                .field("cgpf2if", &self.cgpf2if())
                .field("cgpf3if", &self.cgpf3if())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ifcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ifcr {{ cteif: {:?}, ctcif: {:?}, ctwif: {:?}, ccaeif: {:?}, cctcif: {:?}, cceif: {:?}, crbcif: {=bool:?}, crbeif: {=bool:?}, cclsif: {=bool:?}, ccleif: {=bool:?}, cgpf0if: {=bool:?}, cgpf1if: {=bool:?}, cgpf2if: {=bool:?}, cgpf3if: {=bool:?} }}",
                self.cteif(),
                self.ctcif(),
                self.ctwif(),
                self.ccaeif(),
                self.cctcif(),
                self.cceif(),
                self.crbcif(),
                self.crbeif(),
                self.cclsif(),
                self.ccleif(),
                self.cgpf0if(),
                self.cgpf1if(),
                self.cgpf2if(),
                self.cgpf3if()
            )
        }
    }
    #[doc = "DMA2D interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Isr(pub u32);
    impl Isr {
        #[doc = "Transfer error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn teif(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer error interrupt flag."]
        #[inline(always)]
        pub const fn set_teif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Transfer complete interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn tcif(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer complete interrupt flag."]
        #[inline(always)]
        pub const fn set_tcif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Transfer watermark interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn twif(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer watermark interrupt flag."]
        #[inline(always)]
        pub const fn set_twif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "CLUT access error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn caeif(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "CLUT access error interrupt flag."]
        #[inline(always)]
        pub const fn set_caeif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "CLUT transfer complete interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ctcif(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "CLUT transfer complete interrupt flag."]
        #[inline(always)]
        pub const fn set_ctcif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Configuration error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ceif(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Configuration error interrupt flag."]
        #[inline(always)]
        pub const fn set_ceif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Ring buffer completed interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rbcif(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Ring buffer completed interrupt flag."]
        #[inline(always)]
        pub const fn set_rbcif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Ring buffer error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rbeif(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Ring buffer error interrupt flag."]
        #[inline(always)]
        pub const fn set_rbeif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Command list suspended interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn clsif(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Command list suspended interrupt flag."]
        #[inline(always)]
        pub const fn set_clsif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Command list error interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cleif(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Command list error interrupt flag."]
        #[inline(always)]
        pub const fn set_cleif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "General purpose flag 0 interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf0if(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 0 interrupt flag."]
        #[inline(always)]
        pub const fn set_gpf0if(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "General purpose flag 1 interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf1if(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 1 interrupt flag."]
        #[inline(always)]
        pub const fn set_gpf1if(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "General purpose flag 2 interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf2if(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 2 interrupt flag."]
        #[inline(always)]
        pub const fn set_gpf2if(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "General purpose flag 3 interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn gpf3if(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose flag 3 interrupt flag."]
        #[inline(always)]
        pub const fn set_gpf3if(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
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
                .field("teif", &self.teif())
                .field("tcif", &self.tcif())
                .field("twif", &self.twif())
                .field("caeif", &self.caeif())
                .field("ctcif", &self.ctcif())
                .field("ceif", &self.ceif())
                .field("rbcif", &self.rbcif())
                .field("rbeif", &self.rbeif())
                .field("clsif", &self.clsif())
                .field("cleif", &self.cleif())
                .field("gpf0if", &self.gpf0if())
                .field("gpf1if", &self.gpf1if())
                .field("gpf2if", &self.gpf2if())
                .field("gpf3if", &self.gpf3if())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Isr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Isr {{ teif: {=bool:?}, tcif: {=bool:?}, twif: {=bool:?}, caeif: {=bool:?}, ctcif: {=bool:?}, ceif: {=bool:?}, rbcif: {=bool:?}, rbeif: {=bool:?}, clsif: {=bool:?}, cleif: {=bool:?}, gpf0if: {=bool:?}, gpf1if: {=bool:?}, gpf2if: {=bool:?}, gpf3if: {=bool:?} }}",
                self.teif(),
                self.tcif(),
                self.twif(),
                self.caeif(),
                self.ctcif(),
                self.ceif(),
                self.rbcif(),
                self.rbeif(),
                self.clsif(),
                self.cleif(),
                self.gpf0if(),
                self.gpf1if(),
                self.gpf2if(),
                self.gpf3if()
            )
        }
    }
    #[doc = "DMA2D linear buffer current address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lbcar(pub u32);
    impl Lbcar {
        #[doc = "Address."]
        #[must_use]
        #[inline(always)]
        pub const fn address(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Address."]
        #[inline(always)]
        pub const fn set_address(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Lbcar {
        #[inline(always)]
        fn default() -> Lbcar {
            Lbcar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lbcar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lbcar").field("address", &self.address()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lbcar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lbcar {{ address: {=u32:?} }}", self.address())
        }
    }
    #[doc = "DMA2D linear buffer current base address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lbcbar(pub u32);
    impl Lbcbar {
        #[doc = "Address."]
        #[must_use]
        #[inline(always)]
        pub const fn address(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Address."]
        #[inline(always)]
        pub const fn set_address(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Lbcbar {
        #[inline(always)]
        fn default() -> Lbcbar {
            Lbcbar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lbcbar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lbcbar").field("address", &self.address()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lbcbar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lbcbar {{ address: {=u32:?} }}", self.address())
        }
    }
    #[doc = "DMA2D linear buffer current size register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lbcsr(pub u32);
    impl Lbcsr {
        #[doc = "Size."]
        #[must_use]
        #[inline(always)]
        pub const fn size(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Size."]
        #[inline(always)]
        pub const fn set_size(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Lbcsr {
        #[inline(always)]
        fn default() -> Lbcsr {
            Lbcsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lbcsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lbcsr").field("size", &self.size()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lbcsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lbcsr {{ size: {=u16:?} }}", self.size())
        }
    }
    #[doc = "DMA2D line watermark register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lwr(pub u32);
    impl Lwr {
        #[doc = "Line watermark for interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn lw(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Line watermark for interrupt generation."]
        #[inline(always)]
        pub const fn set_lw(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Lwr {
        #[inline(always)]
        fn default() -> Lwr {
            Lwr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lwr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lwr").field("lw", &self.lw()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lwr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lwr {{ lw: {=u16:?} }}", self.lw())
        }
    }
    #[doc = "DMA2D number of line register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nlr(pub u32);
    impl Nlr {
        #[doc = "Number of lines."]
        #[must_use]
        #[inline(always)]
        pub const fn nl(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Number of lines."]
        #[inline(always)]
        pub const fn set_nl(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Pixel per lines."]
        #[must_use]
        #[inline(always)]
        pub const fn pl(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x3fff;
            val as u16
        }
        #[doc = "Pixel per lines."]
        #[inline(always)]
        pub const fn set_pl(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 16usize)) | (((val as u32) & 0x3fff) << 16usize);
        }
    }
    impl Default for Nlr {
        #[inline(always)]
        fn default() -> Nlr {
            Nlr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Nlr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Nlr")
                .field("nl", &self.nl())
                .field("pl", &self.pl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Nlr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Nlr {{ nl: {=u16:?}, pl: {=u16:?} }}", self.nl(), self.pl())
        }
    }
    #[doc = "DMA2D output color register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ocolr(pub u32);
    impl Ocolr {
        #[doc = "Blue value of the output image in ARGB8888 or RGB888."]
        #[must_use]
        #[inline(always)]
        pub const fn blue(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Blue value of the output image in ARGB8888 or RGB888."]
        #[inline(always)]
        pub const fn set_blue(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Green value of the output image in ARGB8888 or RGB888."]
        #[must_use]
        #[inline(always)]
        pub const fn green(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Green value of the output image in ARGB8888 or RGB888."]
        #[inline(always)]
        pub const fn set_green(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Red value of the output image in ARGB8888 or RGB888 mode."]
        #[must_use]
        #[inline(always)]
        pub const fn red(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Red value of the output image in ARGB8888 or RGB888 mode."]
        #[inline(always)]
        pub const fn set_red(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Alpha channel value of the output color in ARGB8888 mode (otherwise reserved)."]
        #[must_use]
        #[inline(always)]
        pub const fn alpha(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Alpha channel value of the output color in ARGB8888 mode (otherwise reserved)."]
        #[inline(always)]
        pub const fn set_alpha(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Ocolr {
        #[inline(always)]
        fn default() -> Ocolr {
            Ocolr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ocolr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ocolr")
                .field("blue", &self.blue())
                .field("green", &self.green())
                .field("red", &self.red())
                .field("alpha", &self.alpha())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ocolr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ocolr {{ blue: {=u8:?}, green: {=u8:?}, red: {=u8:?}, alpha: {=u8:?} }}",
                self.blue(),
                self.green(),
                self.red(),
                self.alpha()
            )
        }
    }
    #[doc = "DMA2D output memory address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Omar(pub u32);
    impl Omar {
        #[doc = "Memory address."]
        #[must_use]
        #[inline(always)]
        pub const fn ma(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Memory address."]
        #[inline(always)]
        pub const fn set_ma(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Omar {
        #[inline(always)]
        fn default() -> Omar {
            Omar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Omar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Omar").field("ma", &self.ma()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Omar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Omar {{ ma: {=u32:?} }}", self.ma())
        }
    }
    #[doc = "DMA2D output offset register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Oor(pub u32);
    impl Oor {
        #[doc = "Line offset."]
        #[must_use]
        #[inline(always)]
        pub const fn lo(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Line offset."]
        #[inline(always)]
        pub const fn set_lo(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Oor {
        #[inline(always)]
        fn default() -> Oor {
            Oor(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Oor {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Oor").field("lo", &self.lo()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Oor {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Oor {{ lo: {=u16:?} }}", self.lo())
        }
    }
    #[doc = "DMA2D output PFC control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Opfccr(pub u32);
    impl Opfccr {
        #[doc = "Color mode."]
        #[must_use]
        #[inline(always)]
        pub const fn cm(&self) -> super::vals::OpfccrCm {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::OpfccrCm::from_bits(val as u8)
        }
        #[doc = "Color mode."]
        #[inline(always)]
        pub const fn set_cm(&mut self, val: super::vals::OpfccrCm) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "Swap bytes."]
        #[must_use]
        #[inline(always)]
        pub const fn sb(&self) -> super::vals::Sb {
            let val = (self.0 >> 8usize) & 0x01;
            super::vals::Sb::from_bits(val as u8)
        }
        #[doc = "Swap bytes."]
        #[inline(always)]
        pub const fn set_sb(&mut self, val: super::vals::Sb) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
        }
        #[doc = "Alpha Inverted."]
        #[must_use]
        #[inline(always)]
        pub const fn ai(&self) -> super::vals::OpfccrAi {
            let val = (self.0 >> 20usize) & 0x01;
            super::vals::OpfccrAi::from_bits(val as u8)
        }
        #[doc = "Alpha Inverted."]
        #[inline(always)]
        pub const fn set_ai(&mut self, val: super::vals::OpfccrAi) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val.to_bits() as u32) & 0x01) << 20usize);
        }
        #[doc = "Red/Blue swap."]
        #[must_use]
        #[inline(always)]
        pub const fn rbs(&self) -> super::vals::OpfccrRbs {
            let val = (self.0 >> 21usize) & 0x01;
            super::vals::OpfccrRbs::from_bits(val as u8)
        }
        #[doc = "Red/Blue swap."]
        #[inline(always)]
        pub const fn set_rbs(&mut self, val: super::vals::OpfccrRbs) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val.to_bits() as u32) & 0x01) << 21usize);
        }
        #[doc = "Alpha position."]
        #[must_use]
        #[inline(always)]
        pub const fn apos(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Alpha position."]
        #[inline(always)]
        pub const fn set_apos(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Opfccr {
        #[inline(always)]
        fn default() -> Opfccr {
            Opfccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Opfccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Opfccr")
                .field("cm", &self.cm())
                .field("sb", &self.sb())
                .field("ai", &self.ai())
                .field("rbs", &self.rbs())
                .field("apos", &self.apos())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Opfccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Opfccr {{ cm: {:?}, sb: {:?}, ai: {:?}, rbs: {:?}, apos: {=bool:?} }}",
                self.cm(),
                self.sb(),
                self.ai(),
                self.rbs(),
                self.apos()
            )
        }
    }
    #[doc = "DMA2D ring buffer base address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rbbar(pub u32);
    impl Rbbar {
        #[doc = "Address."]
        #[must_use]
        #[inline(always)]
        pub const fn address(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Address."]
        #[inline(always)]
        pub const fn set_address(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Rbbar {
        #[inline(always)]
        fn default() -> Rbbar {
            Rbbar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rbbar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rbbar").field("address", &self.address()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rbbar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Rbbar {{ address: {=u32:?} }}", self.address())
        }
    }
    #[doc = "DMA2D ring buffer head pointer register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rbhpr(pub u32);
    impl Rbhpr {
        #[doc = "Head Pointer."]
        #[must_use]
        #[inline(always)]
        pub const fn hp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Head Pointer."]
        #[inline(always)]
        pub const fn set_hp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
    }
    impl Default for Rbhpr {
        #[inline(always)]
        fn default() -> Rbhpr {
            Rbhpr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rbhpr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rbhpr").field("hp", &self.hp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rbhpr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Rbhpr {{ hp: {=u16:?} }}", self.hp())
        }
    }
    #[doc = "DMA2D ring buffer write pointer register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rbwpr(pub u32);
    impl Rbwpr {
        #[doc = "Write Pointer."]
        #[must_use]
        #[inline(always)]
        pub const fn wp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Write Pointer."]
        #[inline(always)]
        pub const fn set_wp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
    }
    impl Default for Rbwpr {
        #[inline(always)]
        fn default() -> Rbwpr {
            Rbwpr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rbwpr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rbwpr").field("wp", &self.wp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rbwpr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Rbwpr {{ wp: {=u16:?} }}", self.wp())
        }
    }
    #[doc = "DMA2D stencil buffer configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sbcr(pub u32);
    impl Sbcr {
        #[doc = "Source."]
        #[must_use]
        #[inline(always)]
        pub const fn src(&self) -> super::vals::Src {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Src::from_bits(val as u8)
        }
        #[doc = "Source."]
        #[inline(always)]
        pub const fn set_src(&mut self, val: super::vals::Src) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::SbcrBpp {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::SbcrBpp::from_bits(val as u8)
        }
        #[doc = "mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::SbcrBpp) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Alpha Inverted."]
        #[must_use]
        #[inline(always)]
        pub const fn ai(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Alpha Inverted."]
        #[inline(always)]
        pub const fn set_ai(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
    }
    impl Default for Sbcr {
        #[inline(always)]
        fn default() -> Sbcr {
            Sbcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sbcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sbcr")
                .field("src", &self.src())
                .field("mode", &self.mode())
                .field("ai", &self.ai())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sbcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sbcr {{ src: {:?}, mode: {:?}, ai: {=bool:?} }}",
                self.src(),
                self.mode(),
                self.ai()
            )
        }
    }
    #[doc = "DMA2D stencil buffer memory address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sbmar(pub u32);
    impl Sbmar {
        #[doc = "Memory address, address of the data used for the stencil buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn ma(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Memory address, address of the data used for the stencil buffer."]
        #[inline(always)]
        pub const fn set_ma(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Sbmar {
        #[inline(always)]
        fn default() -> Sbmar {
            Sbmar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sbmar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sbmar").field("ma", &self.ma()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sbmar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Sbmar {{ ma: {=u32:?} }}", self.ma())
        }
    }
    #[doc = "DMA2D stencil buffer memory skip register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sbmsr(pub u32);
    impl Sbmsr {
        #[doc = "Horizontal pre pixels."]
        #[must_use]
        #[inline(always)]
        pub const fn hpre(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Horizontal pre pixels."]
        #[inline(always)]
        pub const fn set_hpre(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Horizontal trailing pixels."]
        #[must_use]
        #[inline(always)]
        pub const fn htrail(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Horizontal trailing pixels."]
        #[inline(always)]
        pub const fn set_htrail(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
    }
    impl Default for Sbmsr {
        #[inline(always)]
        fn default() -> Sbmsr {
            Sbmsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sbmsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sbmsr")
                .field("hpre", &self.hpre())
                .field("htrail", &self.htrail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sbmsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sbmsr {{ hpre: {=u8:?}, htrail: {=u8:?} }}",
                self.hpre(),
                self.htrail()
            )
        }
    }
    #[doc = "DMA2D stencil buffer offset register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sbor(pub u32);
    impl Sbor {
        #[doc = "Line offset."]
        #[must_use]
        #[inline(always)]
        pub const fn lo(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Line offset."]
        #[inline(always)]
        pub const fn set_lo(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Sbor {
        #[inline(always)]
        fn default() -> Sbor {
            Sbor(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sbor {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sbor").field("lo", &self.lo()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sbor {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Sbor {{ lo: {=u16:?} }}", self.lo())
        }
    }
    #[doc = "DMA2D scaler configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Scr(pub u32);
    impl Scr {
        #[doc = "Source."]
        #[must_use]
        #[inline(always)]
        pub const fn src(&self) -> super::vals::Src {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Src::from_bits(val as u8)
        }
        #[doc = "Source."]
        #[inline(always)]
        pub const fn set_src(&mut self, val: super::vals::Src) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
    }
    impl Default for Scr {
        #[inline(always)]
        fn default() -> Scr {
            Scr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Scr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Scr").field("src", &self.src()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Scr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Scr {{ src: {:?} }}", self.src())
        }
    }
    #[doc = "DMA2D scaler number of line register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Snlr(pub u32);
    impl Snlr {
        #[doc = "Number of lines."]
        #[must_use]
        #[inline(always)]
        pub const fn nl(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Number of lines."]
        #[inline(always)]
        pub const fn set_nl(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Pixel per lines."]
        #[must_use]
        #[inline(always)]
        pub const fn pl(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x3fff;
            val as u16
        }
        #[doc = "Pixel per lines."]
        #[inline(always)]
        pub const fn set_pl(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 16usize)) | (((val as u32) & 0x3fff) << 16usize);
        }
    }
    impl Default for Snlr {
        #[inline(always)]
        fn default() -> Snlr {
            Snlr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Snlr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Snlr")
                .field("nl", &self.nl())
                .field("pl", &self.pl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Snlr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Snlr {{ nl: {=u16:?}, pl: {=u16:?} }}", self.nl(), self.pl())
        }
    }
    #[doc = "DMA2D scaler phase register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Spr(pub u32);
    impl Spr {
        #[doc = "horizontal phase."]
        #[must_use]
        #[inline(always)]
        pub const fn hphase(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "horizontal phase."]
        #[inline(always)]
        pub const fn set_hphase(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "vertical phase."]
        #[must_use]
        #[inline(always)]
        pub const fn vphase(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "vertical phase."]
        #[inline(always)]
        pub const fn set_vphase(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Spr {
        #[inline(always)]
        fn default() -> Spr {
            Spr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Spr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Spr")
                .field("hphase", &self.hphase())
                .field("vphase", &self.vphase())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Spr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Spr {{ hphase: {=u16:?}, vphase: {=u16:?} }}",
                self.hphase(),
                self.vphase()
            )
        }
    }
    #[doc = "DMA2D scaler step register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ssr(pub u32);
    impl Ssr {
        #[doc = "horizontal step."]
        #[must_use]
        #[inline(always)]
        pub const fn hstep(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "horizontal step."]
        #[inline(always)]
        pub const fn set_hstep(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "vertical step."]
        #[must_use]
        #[inline(always)]
        pub const fn vstep(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "vertical step."]
        #[inline(always)]
        pub const fn set_vstep(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Ssr {
        #[inline(always)]
        fn default() -> Ssr {
            Ssr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ssr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ssr")
                .field("hstep", &self.hstep())
                .field("vstep", &self.vstep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ssr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ssr {{ hstep: {=u16:?}, vstep: {=u16:?} }}",
                self.hstep(),
                self.vstep()
            )
        }
    }
    #[doc = "DMA2D tile buffer configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tbcr(pub u32);
    impl Tbcr {
        #[doc = "Source."]
        #[must_use]
        #[inline(always)]
        pub const fn src(&self) -> super::vals::Src {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Src::from_bits(val as u8)
        }
        #[doc = "Source."]
        #[inline(always)]
        pub const fn set_src(&mut self, val: super::vals::Src) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "X mirroring enable."]
        #[must_use]
        #[inline(always)]
        pub const fn xmen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "X mirroring enable."]
        #[inline(always)]
        pub const fn set_xmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Y mirroring enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ymen(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Y mirroring enable."]
        #[inline(always)]
        pub const fn set_ymen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "X/Y swap enable."]
        #[must_use]
        #[inline(always)]
        pub const fn xysen(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "X/Y swap enable."]
        #[inline(always)]
        pub const fn set_xysen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for Tbcr {
        #[inline(always)]
        fn default() -> Tbcr {
            Tbcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Tbcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tbcr")
                .field("src", &self.src())
                .field("xmen", &self.xmen())
                .field("ymen", &self.ymen())
                .field("xysen", &self.xysen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tbcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tbcr {{ src: {:?}, xmen: {=bool:?}, ymen: {=bool:?}, xysen: {=bool:?} }}",
                self.src(),
                self.xmen(),
                self.ymen(),
                self.xysen()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Abort {
        _RESERVED_0 = 0x0,
        #[doc = "Transfer abort requested."]
        AbortRequest = 0x01,
    }
    impl Abort {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Abort {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Abort {
        #[inline(always)]
        fn from(val: u8) -> Abort {
            Abort::from_bits(val)
        }
    }
    impl From<Abort> for u8 {
        #[inline(always)]
        fn from(val: Abort) -> u8 {
            Abort::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BgpfccrAi {
        #[doc = "Regular alpha."]
        RegularAlpha = 0x0,
        #[doc = "Inverted alpha."]
        InvertedAlpha = 0x01,
    }
    impl BgpfccrAi {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BgpfccrAi {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BgpfccrAi {
        #[inline(always)]
        fn from(val: u8) -> BgpfccrAi {
            BgpfccrAi::from_bits(val)
        }
    }
    impl From<BgpfccrAi> for u8 {
        #[inline(always)]
        fn from(val: BgpfccrAi) -> u8 {
            BgpfccrAi::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BgpfccrAm {
        #[doc = "No modification of the laeyr image alpha channel value."]
        NoModify = 0x0,
        #[doc = "Replace original layer image alpha channel value by ALPHA\\[7: 0\\]."]
        Replace = 0x01,
        #[doc = "Replace original layer image alpha channel value by ALPHA\\[7:0\\]
multiplied with original alpha channel value."]
        Multiply = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl BgpfccrAm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BgpfccrAm {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BgpfccrAm {
        #[inline(always)]
        fn from(val: u8) -> BgpfccrAm {
            BgpfccrAm::from_bits(val)
        }
    }
    impl From<BgpfccrAm> for u8 {
        #[inline(always)]
        fn from(val: BgpfccrAm) -> u8 {
            BgpfccrAm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BgpfccrCm {
        #[doc = "ARGB8888."]
        Argb8888 = 0x0,
        #[doc = "RGB888."]
        Rgb888 = 0x01,
        #[doc = "RGB565."]
        Rgb565 = 0x02,
        #[doc = "ARGB1555."]
        Argb1555 = 0x03,
        #[doc = "ARGB4444."]
        Argb4444 = 0x04,
        #[doc = "L8."]
        L8 = 0x05,
        #[doc = "AL44."]
        Al44 = 0x06,
        #[doc = "AL88."]
        Al88 = 0x07,
        #[doc = "L4."]
        L4 = 0x08,
        #[doc = "A8."]
        A8 = 0x09,
        #[doc = "A4."]
        A4 = 0x0a,
        #[doc = "JPEG."]
        YCbCr = 0x0b,
        #[doc = "A2."]
        A2 = 0x0c,
        #[doc = "A1."]
        A1 = 0x0d,
        #[doc = "ARGB2222."]
        Argb2222 = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl BgpfccrCm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BgpfccrCm {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BgpfccrCm {
        #[inline(always)]
        fn from(val: u8) -> BgpfccrCm {
            BgpfccrCm::from_bits(val)
        }
    }
    impl From<BgpfccrCm> for u8 {
        #[inline(always)]
        fn from(val: BgpfccrCm) -> u8 {
            BgpfccrCm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BgpfccrCss {
        #[doc = "4:4:4 (no chroma subsampling)."]
        Cs444 = 0x0,
        #[doc = "4:2:2."]
        Cs422 = 0x01,
        #[doc = "4:2:0."]
        Cs420 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl BgpfccrCss {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BgpfccrCss {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BgpfccrCss {
        #[inline(always)]
        fn from(val: u8) -> BgpfccrCss {
            BgpfccrCss::from_bits(val)
        }
    }
    impl From<BgpfccrCss> for u8 {
        #[inline(always)]
        fn from(val: BgpfccrCss) -> u8 {
            BgpfccrCss::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BgpfccrRbs {
        #[doc = "Regular mode (RGB or ARGB)."]
        Regular = 0x0,
        #[doc = "Swap mode (BGR or ABGR)."]
        Swap = 0x01,
    }
    impl BgpfccrRbs {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BgpfccrRbs {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BgpfccrRbs {
        #[inline(always)]
        fn from(val: u8) -> BgpfccrRbs {
            BgpfccrRbs::from_bits(val)
        }
    }
    impl From<BgpfccrRbs> for u8 {
        #[inline(always)]
        fn from(val: BgpfccrRbs) -> u8 {
            BgpfccrRbs::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BgpfccrStart {
        _RESERVED_0 = 0x0,
        #[doc = "Automatic CLUT loading on going."]
        Start = 0x01,
    }
    impl BgpfccrStart {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BgpfccrStart {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BgpfccrStart {
        #[inline(always)]
        fn from(val: u8) -> BgpfccrStart {
            BgpfccrStart::from_bits(val)
        }
    }
    impl From<BgpfccrStart> for u8 {
        #[inline(always)]
        fn from(val: BgpfccrStart) -> u8 {
            BgpfccrStart::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ccaeif {
        _RESERVED_0 = 0x0,
        #[doc = "Clear CAEIF flag in DMA2D_ISR."]
        Clear = 0x01,
    }
    impl Ccaeif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ccaeif {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ccaeif {
        #[inline(always)]
        fn from(val: u8) -> Ccaeif {
            Ccaeif::from_bits(val)
        }
    }
    impl From<Ccaeif> for u8 {
        #[inline(always)]
        fn from(val: Ccaeif) -> u8 {
            Ccaeif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cceif {
        _RESERVED_0 = 0x0,
        #[doc = "Clear CEIF flag in DMA2D_ISR."]
        Clear = 0x01,
    }
    impl Cceif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cceif {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cceif {
        #[inline(always)]
        fn from(val: u8) -> Cceif {
            Cceif::from_bits(val)
        }
    }
    impl From<Cceif> for u8 {
        #[inline(always)]
        fn from(val: Cceif) -> u8 {
            Cceif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cctcif {
        _RESERVED_0 = 0x0,
        #[doc = "Clear CTCIF flag in DMA2D_ISR."]
        Clear = 0x01,
    }
    impl Cctcif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cctcif {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cctcif {
        #[inline(always)]
        fn from(val: u8) -> Cctcif {
            Cctcif::from_bits(val)
        }
    }
    impl From<Cctcif> for u8 {
        #[inline(always)]
        fn from(val: Cctcif) -> u8 {
            Cctcif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum CrStart {
        _RESERVED_0 = 0x0,
        #[doc = "DMA2D data transfer on going."]
        Start = 0x01,
    }
    impl CrStart {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> CrStart {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for CrStart {
        #[inline(always)]
        fn from(val: u8) -> CrStart {
            CrStart::from_bits(val)
        }
    }
    impl From<CrStart> for u8 {
        #[inline(always)]
        fn from(val: CrStart) -> u8 {
            CrStart::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ctcif {
        _RESERVED_0 = 0x0,
        #[doc = "Clear TCIF flag in DMA2D_ISR."]
        Clear = 0x01,
    }
    impl Ctcif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ctcif {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ctcif {
        #[inline(always)]
        fn from(val: u8) -> Ctcif {
            Ctcif::from_bits(val)
        }
    }
    impl From<Ctcif> for u8 {
        #[inline(always)]
        fn from(val: Ctcif) -> u8 {
            Ctcif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cteif {
        _RESERVED_0 = 0x0,
        #[doc = "Clear TEIF flag in DMA2D_ISR."]
        Clear = 0x01,
    }
    impl Cteif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cteif {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cteif {
        #[inline(always)]
        fn from(val: u8) -> Cteif {
            Cteif::from_bits(val)
        }
    }
    impl From<Cteif> for u8 {
        #[inline(always)]
        fn from(val: Cteif) -> u8 {
            Cteif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ctwif {
        _RESERVED_0 = 0x0,
        #[doc = "Clear TWIF flag in DMA2D_ISR."]
        Clear = 0x01,
    }
    impl Ctwif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ctwif {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ctwif {
        #[inline(always)]
        fn from(val: u8) -> Ctwif {
            Ctwif::from_bits(val)
        }
    }
    impl From<Ctwif> for u8 {
        #[inline(always)]
        fn from(val: Ctwif) -> u8 {
            Ctwif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum FgpfccrAi {
        #[doc = "Regular alpha."]
        RegularAlpha = 0x0,
        #[doc = "Inverted alpha."]
        InvertedAlpha = 0x01,
    }
    impl FgpfccrAi {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> FgpfccrAi {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for FgpfccrAi {
        #[inline(always)]
        fn from(val: u8) -> FgpfccrAi {
            FgpfccrAi::from_bits(val)
        }
    }
    impl From<FgpfccrAi> for u8 {
        #[inline(always)]
        fn from(val: FgpfccrAi) -> u8 {
            FgpfccrAi::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum FgpfccrAm {
        #[doc = "No modification of the layer image alpha channel value."]
        NoModify = 0x0,
        #[doc = "Replace original layer image alpha channel value by ALPHA\\[7: 0\\]."]
        Replace = 0x01,
        #[doc = "Replace original layer image alpha channel value by ALPHA\\[7:0\\]
multiplied with original alpha channel value."]
        Multiply = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl FgpfccrAm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> FgpfccrAm {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for FgpfccrAm {
        #[inline(always)]
        fn from(val: u8) -> FgpfccrAm {
            FgpfccrAm::from_bits(val)
        }
    }
    impl From<FgpfccrAm> for u8 {
        #[inline(always)]
        fn from(val: FgpfccrAm) -> u8 {
            FgpfccrAm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum FgpfccrCm {
        #[doc = "ARGB8888."]
        Argb8888 = 0x0,
        #[doc = "RGB888."]
        Rgb888 = 0x01,
        #[doc = "RGB565."]
        Rgb565 = 0x02,
        #[doc = "ARGB1555."]
        Argb1555 = 0x03,
        #[doc = "ARGB4444."]
        Argb4444 = 0x04,
        #[doc = "L8."]
        L8 = 0x05,
        #[doc = "AL44."]
        Al44 = 0x06,
        #[doc = "AL88."]
        Al88 = 0x07,
        #[doc = "L4."]
        L4 = 0x08,
        #[doc = "A8."]
        A8 = 0x09,
        #[doc = "A4."]
        A4 = 0x0a,
        #[doc = "JPEG."]
        YCbCr = 0x0b,
        #[doc = "A2."]
        A2 = 0x0c,
        #[doc = "A1."]
        A1 = 0x0d,
        #[doc = "ARGB2222."]
        Argb2222 = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl FgpfccrCm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> FgpfccrCm {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for FgpfccrCm {
        #[inline(always)]
        fn from(val: u8) -> FgpfccrCm {
            FgpfccrCm::from_bits(val)
        }
    }
    impl From<FgpfccrCm> for u8 {
        #[inline(always)]
        fn from(val: FgpfccrCm) -> u8 {
            FgpfccrCm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum FgpfccrCss {
        #[doc = "4:4:4 (no chroma sub-sampling)."]
        Cs444 = 0x0,
        #[doc = "4:2:2."]
        Cs422 = 0x01,
        #[doc = "4:2:0."]
        Cs420 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl FgpfccrCss {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> FgpfccrCss {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for FgpfccrCss {
        #[inline(always)]
        fn from(val: u8) -> FgpfccrCss {
            FgpfccrCss::from_bits(val)
        }
    }
    impl From<FgpfccrCss> for u8 {
        #[inline(always)]
        fn from(val: FgpfccrCss) -> u8 {
            FgpfccrCss::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum FgpfccrRbs {
        #[doc = "Regular mode (RGB or ARGB)."]
        Regular = 0x0,
        #[doc = "Swap mode (BGR or ABGR)."]
        Swap = 0x01,
    }
    impl FgpfccrRbs {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> FgpfccrRbs {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for FgpfccrRbs {
        #[inline(always)]
        fn from(val: u8) -> FgpfccrRbs {
            FgpfccrRbs::from_bits(val)
        }
    }
    impl From<FgpfccrRbs> for u8 {
        #[inline(always)]
        fn from(val: FgpfccrRbs) -> u8 {
            FgpfccrRbs::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum FgpfccrStart {
        _RESERVED_0 = 0x0,
        #[doc = "Automatic CLUT loading on going."]
        Start = 0x01,
    }
    impl FgpfccrStart {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> FgpfccrStart {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for FgpfccrStart {
        #[inline(always)]
        fn from(val: u8) -> FgpfccrStart {
            FgpfccrStart::from_bits(val)
        }
    }
    impl From<FgpfccrStart> for u8 {
        #[inline(always)]
        fn from(val: FgpfccrStart) -> u8 {
            FgpfccrStart::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Gpfic {
        #[doc = "GPIF0 is never set."]
        Never = 0x0,
        #[doc = "GPIF0 is set on a rising edge of the GPF0."]
        RisingEdge = 0x01,
        #[doc = "GPIF0 is set on a falling edge of the GPF0."]
        FallingEdge = 0x02,
        #[doc = "GPIF0 is set on a rising or a falling edge of the GPF0."]
        BothEdges = 0x03,
    }
    impl Gpfic {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Gpfic {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Gpfic {
        #[inline(always)]
        fn from(val: u8) -> Gpfic {
            Gpfic::from_bits(val)
        }
    }
    impl From<Gpfic> for u8 {
        #[inline(always)]
        fn from(val: Gpfic) -> u8 {
            Gpfic::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lom {
        #[doc = "Line offsets expressed in pixels."]
        Pixels = 0x0,
        #[doc = "Line offsets expressed in bytes."]
        Bytes = 0x01,
    }
    impl Lom {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lom {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lom {
        #[inline(always)]
        fn from(val: u8) -> Lom {
            Lom::from_bits(val)
        }
    }
    impl From<Lom> for u8 {
        #[inline(always)]
        fn from(val: Lom) -> u8 {
            Lom::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode {
        #[doc = "Memory-to-memory (FG fetch only)."]
        MemoryToMemory = 0x0,
        #[doc = "Memory-to-memory with PFC (FG fetch only with FG PFC active)."]
        MemoryToMemoryPfc = 0x01,
        #[doc = "Memory-to-memory with blending (FG and BG fetch with PFC and blending)."]
        MemoryToMemoryPfcBlending = 0x02,
        #[doc = "Register-to-memory (no FG nor BG, only output stage active)."]
        RegisterToMemory = 0x03,
        #[doc = "Memory-to-memory with blending and fixed color FG (BG fetch only with FG and BGPFC active)."]
        MemoryToMemoryPfcBlendingFixedColorFg = 0x04,
        #[doc = "Memory-to-memory with blending and fixed color BG (FG fetch only with FG and BGPFC active)."]
        MemoryToMemoryPfcBlendingFixedColorBg = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mode {
        #[inline(always)]
        fn from(val: u8) -> Mode {
            Mode::from_bits(val)
        }
    }
    impl From<Mode> for u8 {
        #[inline(always)]
        fn from(val: Mode) -> u8 {
            Mode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum OpfccrAi {
        #[doc = "Regular alpha."]
        RegularAlpha = 0x0,
        #[doc = "Inverted alpha."]
        InvertedAlpha = 0x01,
    }
    impl OpfccrAi {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> OpfccrAi {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for OpfccrAi {
        #[inline(always)]
        fn from(val: u8) -> OpfccrAi {
            OpfccrAi::from_bits(val)
        }
    }
    impl From<OpfccrAi> for u8 {
        #[inline(always)]
        fn from(val: OpfccrAi) -> u8 {
            OpfccrAi::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum OpfccrCm {
        #[doc = "ARGB8888."]
        Argb8888 = 0x0,
        #[doc = "RGB888."]
        Rgb888 = 0x01,
        #[doc = "RGB565."]
        Rgb565 = 0x02,
        #[doc = "ARGB1555."]
        Argb1555 = 0x03,
        #[doc = "ARGB4444."]
        Argb4444 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        #[doc = "ARGB2222."]
        Argb2222 = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl OpfccrCm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> OpfccrCm {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for OpfccrCm {
        #[inline(always)]
        fn from(val: u8) -> OpfccrCm {
            OpfccrCm::from_bits(val)
        }
    }
    impl From<OpfccrCm> for u8 {
        #[inline(always)]
        fn from(val: OpfccrCm) -> u8 {
            OpfccrCm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum OpfccrRbs {
        #[doc = "Regular mode (RGB or ARGB)."]
        Regular = 0x0,
        #[doc = "Swap mode (BGR or ABGR)."]
        Swap = 0x01,
    }
    impl OpfccrRbs {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> OpfccrRbs {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for OpfccrRbs {
        #[inline(always)]
        fn from(val: u8) -> OpfccrRbs {
            OpfccrRbs::from_bits(val)
        }
    }
    impl From<OpfccrRbs> for u8 {
        #[inline(always)]
        fn from(val: OpfccrRbs) -> u8 {
            OpfccrRbs::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sb {
        #[doc = "Bytes in regular order in the output FIFO."]
        Regular = 0x0,
        #[doc = "Bytes swapped two by two in the output FIFO."]
        SwapBytes = 0x01,
    }
    impl Sb {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sb {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sb {
        #[inline(always)]
        fn from(val: u8) -> Sb {
            Sb::from_bits(val)
        }
    }
    impl From<Sb> for u8 {
        #[inline(always)]
        fn from(val: Sb) -> u8 {
            Sb::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SbcrBpp {
        #[doc = "1bpp (default after reset)."]
        Bpp1 = 0x0,
        #[doc = "2bpp."]
        Bpp2 = 0x01,
        #[doc = "4bpp."]
        Bpp4 = 0x02,
        #[doc = "8bpp."]
        Bpp8 = 0x03,
    }
    impl SbcrBpp {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SbcrBpp {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SbcrBpp {
        #[inline(always)]
        fn from(val: u8) -> SbcrBpp {
            SbcrBpp::from_bits(val)
        }
    }
    impl From<SbcrBpp> for u8 {
        #[inline(always)]
        fn from(val: SbcrBpp) -> u8 {
            SbcrBpp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Src {
        #[doc = "No stencil buffer (default after reset)."]
        Disabled = 0x0,
        #[doc = "Foreground plane."]
        Foreground = 0x01,
        #[doc = "Background plane."]
        Background = 0x02,
        #[doc = "Blender output."]
        Blender = 0x03,
    }
    impl Src {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Src {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Src {
        #[inline(always)]
        fn from(val: u8) -> Src {
            Src::from_bits(val)
        }
    }
    impl From<Src> for u8 {
        #[inline(always)]
        fn from(val: Src) -> u8 {
            Src::to_bits(val)
        }
    }
}
