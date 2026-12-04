#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Video encoder."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Venc {
    ptr: *mut u8,
}
unsafe impl Send for Venc {}
unsafe impl Sync for Venc {}
impl Venc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "VENC software register x (meaning per index, see RM0486 VENC_SWREGx). Indices 4, 160-230, 234-235, 239-255, 292-293, 445-448 and 450-496 are reserved. SWREG63 and SWREG296 are read-only, SWREG96-159 are write-only."]
    #[inline(always)]
    pub const fn swreg(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 499usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
}
