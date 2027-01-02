#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Penalties of one of the segments 1-3."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Seg {
    ptr: *mut u8,
}
unsafe impl Send for Seg {}
unsafe impl Sync for Seg {}
impl Seg {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Intra 16x16 mode 0-2 penalties."]
    #[inline(always)]
    pub const fn intra_penalty0(self) -> crate::common::Reg<regs::SegIntraPenalty0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Intra 16x16 mode 3 and intra 4x4 mode 0-1 penalties."]
    #[inline(always)]
    pub const fn intra_penalty1(self) -> crate::common::Reg<regs::SegIntraPenalty1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Intra 4x4 mode 2-4 penalties."]
    #[inline(always)]
    pub const fn intra_penalty2(self) -> crate::common::Reg<regs::SegIntraPenalty2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Intra 4x4 mode 5-7 penalties."]
    #[inline(always)]
    pub const fn intra_penalty3(self) -> crate::common::Reg<regs::SegIntraPenalty3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Intra 4x4 mode 8-9 penalties and previous mode favor."]
    #[inline(always)]
    pub const fn intra_penalty4(self) -> crate::common::Reg<regs::SegIntraPenalty4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Bit cost of inter type and intra 16x16 favor."]
    #[inline(always)]
    pub const fn cost(self) -> crate::common::Reg<regs::SegCost, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Inter favor, skip and golden penalties."]
    #[inline(always)]
    pub const fn favor(self) -> crate::common::Reg<regs::SegFavor, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Split 8x4, 8x8 and 16x8 penalties."]
    #[inline(always)]
    pub const fn split_penalty0(self) -> crate::common::Reg<regs::SegSplitPenalty0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Split 4x4, split zero and DMV penalties."]
    #[inline(always)]
    pub const fn split_penalty1(self) -> crate::common::Reg<regs::SegSplitPenalty1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Deadzone rate multipliers of planes 0-1."]
    #[inline(always)]
    pub const fn dz_rate0(self) -> crate::common::Reg<regs::SegDzRate0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Deadzone rate multipliers of planes 2-3."]
    #[inline(always)]
    pub const fn dz_rate1(self) -> crate::common::Reg<regs::SegDzRate1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Deadzone skip rates and DMV cost."]
    #[inline(always)]
    pub const fn dz_skip_rate(self) -> crate::common::Reg<regs::SegDzSkipRate, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
}
#[doc = "Penalties of one of the segments 4-31."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SegExt {
    ptr: *mut u8,
}
unsafe impl Send for SegExt {}
unsafe impl Sync for SegExt {}
impl SegExt {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Golden penalty, intra 16x16 and previous mode favor."]
    #[inline(always)]
    pub const fn favor0(self) -> crate::common::Reg<regs::SegExtFavor0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Inter favor and skip penalty."]
    #[inline(always)]
    pub const fn favor1(self) -> crate::common::Reg<regs::SegExtFavor1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Split 8x4, 8x8 and 16x8 penalties."]
    #[inline(always)]
    pub const fn split_penalty0(self) -> crate::common::Reg<regs::SegSplitPenalty0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Split 4x4 and DMV penalties."]
    #[inline(always)]
    pub const fn split_penalty1(self) -> crate::common::Reg<regs::SegExtSplitPenalty1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
}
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
    #[doc = "VENC ID register"]
    #[inline(always)]
    pub const fn swreg0(self) -> crate::common::Reg<regs::Swreg0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "VENC interrupt register"]
    #[inline(always)]
    pub const fn swreg1(self) -> crate::common::Reg<regs::Swreg1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "VENC bus interface configuration register"]
    #[inline(always)]
    pub const fn swreg2(self) -> crate::common::Reg<regs::Swreg2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "VENC device configuration register"]
    #[inline(always)]
    pub const fn swreg3(self) -> crate::common::Reg<regs::Swreg3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "SWREG5: Base address for output stream data"]
    #[inline(always)]
    pub const fn base_stream(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "SWREG6: Base address for output control data"]
    #[inline(always)]
    pub const fn base_control(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "SWREG7: Base address for reference luma"]
    #[inline(always)]
    pub const fn base_ref_lum(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "SWREG8: Base address for reference chroma"]
    #[inline(always)]
    pub const fn base_ref_chr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "SWREG9: Base address for reconstructed luma"]
    #[inline(always)]
    pub const fn base_rec_lum(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "SWREG10: Base address for reconstructed chroma"]
    #[inline(always)]
    pub const fn base_rec_chr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "SWREG11: Base address for input picture luma"]
    #[inline(always)]
    pub const fn base_in_lum(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "SWREG12: Base address for input picture cb"]
    #[inline(always)]
    pub const fn base_in_cb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "SWREG13: Base address for input picture cr"]
    #[inline(always)]
    pub const fn base_in_cr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "VENC encoder control register 0"]
    #[inline(always)]
    pub const fn swreg14(self) -> crate::common::Reg<regs::Swreg14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "VENC encoder control register 1"]
    #[inline(always)]
    pub const fn swreg15(self) -> crate::common::Reg<regs::Swreg15, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "VENC encoder control register 2"]
    #[inline(always)]
    pub const fn swreg16(self) -> crate::common::Reg<regs::Swreg16, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "VENC encoder control register 3"]
    #[inline(always)]
    pub const fn swreg17(self) -> crate::common::Reg<regs::Swreg17, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "VENC encoder control register 4"]
    #[inline(always)]
    pub const fn swreg18(self) -> crate::common::Reg<regs::Swreg18, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "VENC encoder control register 5"]
    #[inline(always)]
    pub const fn swreg19(self) -> crate::common::Reg<regs::Swreg19, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "VENC encoder control register 6"]
    #[inline(always)]
    pub const fn swreg20(self) -> crate::common::Reg<regs::Swreg20, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "VENC encoder control register 7"]
    #[inline(always)]
    pub const fn swreg21(self) -> crate::common::Reg<regs::Swreg21, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "SWREG22: Stream header remainder bits MSB (MSB aligned)"]
    #[inline(always)]
    pub const fn strm_hdr_rem1(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "SWREG23: Stream header remainder bits LSB (MSB aligned)"]
    #[inline(always)]
    pub const fn strm_hdr_rem2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "SWREG24: Stream buffer limit (64bit addresses) / output stream size (bits). HWStreamDataCount. If limit is reached buffer full IRQ is given."]
    #[inline(always)]
    pub const fn strm_buf_limit(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "VENC encoder control register 8"]
    #[inline(always)]
    pub const fn swreg25(self) -> crate::common::Reg<regs::Swreg25, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "SWREG26: Intra slice bitmap for slices 64..95. LSB=slice64. MSB=slice95. 1=intra."]
    #[inline(always)]
    pub const fn intra_slice_map3(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "VENC encoder control register 9"]
    #[inline(always)]
    pub const fn swreg27(self) -> crate::common::Reg<regs::Swreg27, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "SWREG28: H264 secondary ref pic base"]
    #[inline(always)]
    pub const fn h264_base_ref_lum2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "SWREG29: H264 secondary ref pic base"]
    #[inline(always)]
    pub const fn h264_base_ref_chr2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
    #[doc = "VENC encoder control register 12"]
    #[inline(always)]
    pub const fn swreg30(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "VENC encoder control register 13"]
    #[inline(always)]
    pub const fn swreg31(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
    #[doc = "VENC encoder control register 14"]
    #[inline(always)]
    pub const fn swreg32(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "VENC encoder control register 15"]
    #[inline(always)]
    pub const fn swreg33(self) -> crate::common::Reg<regs::Swreg33, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "VENC encoder control register 16"]
    #[inline(always)]
    pub const fn swreg34(self) -> crate::common::Reg<regs::Swreg34, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "VENC H.264 checkpoint word error 5-6/encoder control register 17"]
    #[inline(always)]
    pub const fn swreg35(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x8cusize) as _) }
    }
    #[doc = "VENC H.264 checkpoint delta QP 1-8/encoder control register 18"]
    #[inline(always)]
    pub const fn swreg36(self) -> crate::common::Reg<regs::Swreg36, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "VENC encoder control register 19, stream start offset"]
    #[inline(always)]
    pub const fn swreg37(self) -> crate::common::Reg<regs::Swreg37, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "VENC macroblock count output register"]
    #[inline(always)]
    pub const fn swreg38(self) -> crate::common::Reg<regs::Swreg38, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "SWREG39: Base address for next pic luminance"]
    #[inline(always)]
    pub const fn base_next_lum(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x9cusize) as _) }
    }
    #[doc = "VENC stabilization mode control register"]
    #[inline(always)]
    pub const fn swreg40(self) -> crate::common::Reg<regs::Swreg40, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa0usize) as _) }
    }
    #[doc = "SWREG41: Stabilization motion sum div8 output. max 253*253*255*1089/8"]
    #[inline(always)]
    pub const fn stab_motion_sum(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa4usize) as _) }
    }
    #[doc = "VENC stabilization GMV output, matrix 1, up-left position output register"]
    #[inline(always)]
    pub const fn swreg42(self) -> crate::common::Reg<regs::Swreg42, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa8usize) as _) }
    }
    #[doc = "VENC stabilization GMV output, matrix 2, up position output register"]
    #[inline(always)]
    pub const fn swreg43(self) -> crate::common::Reg<regs::Swreg43, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xacusize) as _) }
    }
    #[doc = "VENC stabilization matrix 3, up-right position output register"]
    #[inline(always)]
    pub const fn swreg44(self) -> crate::common::Reg<regs::Swreg44, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb0usize) as _) }
    }
    #[doc = "VENC stabilization matrix 4, left position output register"]
    #[inline(always)]
    pub const fn swreg45(self) -> crate::common::Reg<regs::Swreg45, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb4usize) as _) }
    }
    #[doc = "VENC stabilization matrix 5, GMV position output register"]
    #[inline(always)]
    pub const fn swreg46(self) -> crate::common::Reg<regs::Swreg46, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb8usize) as _) }
    }
    #[doc = "VENC stabilization matrix 6, right position output register"]
    #[inline(always)]
    pub const fn swreg47(self) -> crate::common::Reg<regs::Swreg47, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xbcusize) as _) }
    }
    #[doc = "VENC stabilization matrix 7, down-left position output register"]
    #[inline(always)]
    pub const fn swreg48(self) -> crate::common::Reg<regs::Swreg48, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc0usize) as _) }
    }
    #[doc = "VENC stabilization matrix 8, down position output register"]
    #[inline(always)]
    pub const fn swreg49(self) -> crate::common::Reg<regs::Swreg49, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc4usize) as _) }
    }
    #[doc = "VENC stabilization matrix 9, down-right position output register"]
    #[inline(always)]
    pub const fn swreg50(self) -> crate::common::Reg<regs::Swreg50, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc8usize) as _) }
    }
    #[doc = "SWREG51: Base address for cabac context tables (H264) or probability tables (VP8)"]
    #[inline(always)]
    pub const fn base_cabac_ctx(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xccusize) as _) }
    }
    #[doc = "SWREG52: Base address for MV output writing"]
    #[inline(always)]
    pub const fn base_mv_write(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd0usize) as _) }
    }
    #[doc = "VENC RGB to YUV conversion coefficient A - B register"]
    #[inline(always)]
    pub const fn swreg53(self) -> crate::common::Reg<regs::Swreg53, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd4usize) as _) }
    }
    #[doc = "VENC RGB to YUV conversion coefficient C - E register"]
    #[inline(always)]
    pub const fn swreg54(self) -> crate::common::Reg<regs::Swreg54, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd8usize) as _) }
    }
    #[doc = "VENC RGB to YUV conversion coefficient F, RGB mask MSB bit position register"]
    #[inline(always)]
    pub const fn swreg55(self) -> crate::common::Reg<regs::Swreg55, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xdcusize) as _) }
    }
    #[doc = "VENC intra area register"]
    #[inline(always)]
    pub const fn swreg56(self) -> crate::common::Reg<regs::Swreg56, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe0usize) as _) }
    }
    #[doc = "VENC CIR intra mb position register"]
    #[inline(always)]
    pub const fn swreg57(self) -> crate::common::Reg<regs::Swreg57, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe4usize) as _) }
    }
    #[doc = "SWREG58: Intra slice bitmap for slices 0..31. LSB=slice0. MSB=slice31. 1=intra."]
    #[inline(always)]
    pub const fn intra_slice_map1(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe8usize) as _) }
    }
    #[doc = "SWREG59: Intra slice bitmap for slices 32..63. LSB=slice32. MSB=slice63. 1=intra."]
    #[inline(always)]
    pub const fn intra_slice_map2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xecusize) as _) }
    }
    #[doc = "SWREG60-61: ROI area."]
    #[inline(always)]
    pub const fn roi(self, n: usize) -> crate::common::Reg<regs::Roi, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf0usize + n * 4usize) as _) }
    }
    #[doc = "VENC ROI area delta QP, MV register"]
    #[inline(always)]
    pub const fn swreg62(self) -> crate::common::Reg<regs::Swreg62, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf8usize) as _) }
    }
    #[doc = "VENC synthesis configuration register encoder 0 register"]
    #[inline(always)]
    pub const fn swreg63(self) -> crate::common::Reg<regs::Swreg63, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xfcusize) as _) }
    }
    #[doc = "SWREG64-79: JPEG luma quantization table, 4 values per register."]
    #[inline(always)]
    pub const fn jpeg_quant_luma(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 4usize) as _) }
    }
    #[doc = "SWREG71: Base address for the segment map, segmentId 2-bits/macroblock. Used for H.264 too. Overlaps JPEG_QUANT_LUMA."]
    #[inline(always)]
    pub const fn base_vp8_segment_map(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x011cusize) as _) }
    }
    #[doc = "SWREG80-95: JPEG chroma quantization table, 4 values per register."]
    #[inline(always)]
    pub const fn jpeg_quant_chroma(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0140usize + n * 4usize) as _) }
    }
    #[doc = "SWREG96-127: DMV 4p/1p penalty table, 4 values per register."]
    #[inline(always)]
    pub const fn dmv_penalty(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize + n * 4usize) as _) }
    }
    #[doc = "SWREG128-159: DMV qpel penalty table, 4 values per register."]
    #[inline(always)]
    pub const fn dmv_qpel_penalty(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize + n * 4usize) as _) }
    }
    #[doc = "SWREG231: Base address for output of down-scaled encoder image in YUYV 4:2:2 format"]
    #[inline(always)]
    pub const fn base_scaled_out_lum(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x039cusize) as _) }
    }
    #[doc = "VENC scaling control register"]
    #[inline(always)]
    pub const fn swreg232(self) -> crate::common::Reg<regs::Swreg232, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a0usize) as _) }
    }
    #[doc = "VENC scaling control register"]
    #[inline(always)]
    pub const fn swreg233(self) -> crate::common::Reg<regs::Swreg233, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a4usize) as _) }
    }
    #[doc = "SWREG236: Squared error output calculated for 13x13 pixels per macroblock. 32-bit max"]
    #[inline(always)]
    pub const fn squared_error(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b0usize) as _) }
    }
    #[doc = "VENC MAD 2 control and output register"]
    #[inline(always)]
    pub const fn swreg237(self) -> crate::common::Reg<regs::Swreg237, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b4usize) as _) }
    }
    #[doc = "VENC MAD 3 control and output register"]
    #[inline(always)]
    pub const fn swreg238(self) -> crate::common::Reg<regs::Swreg238, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b8usize) as _) }
    }
    #[doc = "SWREG256-291: Penalties of segments 1-3, index 0 is segment 1."]
    #[inline(always)]
    pub const fn seg(self, n: usize) -> Seg {
        assert!(n < 3usize);
        unsafe { Seg::from_ptr(self.ptr.wrapping_add(0x0400usize + n * 48usize) as _) }
    }
    #[doc = "VENC Mb boost register"]
    #[inline(always)]
    pub const fn swreg294(self) -> crate::common::Reg<regs::Swreg294, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0498usize) as _) }
    }
    #[doc = "VENC variance control, Pskop conding mode register"]
    #[inline(always)]
    pub const fn swreg295(self) -> crate::common::Reg<regs::Swreg295, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x049cusize) as _) }
    }
    #[doc = "VENC synthesis configuration register encoder 1 read only register"]
    #[inline(always)]
    pub const fn swreg296(self) -> crate::common::Reg<regs::Swreg296, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04a0usize) as _) }
    }
    #[doc = "VENC MBRC control register"]
    #[inline(always)]
    pub const fn swreg297(self) -> crate::common::Reg<regs::Swreg297, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04a4usize) as _) }
    }
    #[doc = "SWREG298-409: Penalties of segments 4-31, index 0 is segment 4."]
    #[inline(always)]
    pub const fn seg_ext(self, n: usize) -> SegExt {
        assert!(n < 28usize);
        unsafe { SegExt::from_ptr(self.ptr.wrapping_add(0x04a8usize + n * 16usize) as _) }
    }
    #[doc = "VENC MBRC control, QP, offset, enable register"]
    #[inline(always)]
    pub const fn swreg410(self) -> crate::common::Reg<regs::Swreg410, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0668usize) as _) }
    }
    #[doc = "VENC gain of MB QP delta. 8.8 format register"]
    #[inline(always)]
    pub const fn swreg411(self) -> crate::common::Reg<regs::Swreg411, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x066cusize) as _) }
    }
    #[doc = "SWREG412: Average of MB complexity"]
    #[inline(always)]
    pub const fn mb_complexity_average(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0670usize) as _) }
    }
    #[doc = "VENC reference compression control register"]
    #[inline(always)]
    pub const fn swreg413(self) -> crate::common::Reg<regs::Swreg413, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0674usize) as _) }
    }
    #[doc = "SWREG414: Base address for reference luma compression table"]
    #[inline(always)]
    pub const fn base_ref_lum_tbl(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0678usize) as _) }
    }
    #[doc = "SWREG415: Base address for reference chroma compression table"]
    #[inline(always)]
    pub const fn base_ref_chr_tbl(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x067cusize) as _) }
    }
    #[doc = "SWREG416: Base address for reconstructed luma compression table"]
    #[inline(always)]
    pub const fn base_rec_lum_tbl(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0680usize) as _) }
    }
    #[doc = "SWREG417: Base address for reconstructed chroma compression table"]
    #[inline(always)]
    pub const fn base_rec_chr_tbl(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0684usize) as _) }
    }
    #[doc = "SWREG418: Base address for second reference luma compression table"]
    #[inline(always)]
    pub const fn base_ref_lum_tbl2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0688usize) as _) }
    }
    #[doc = "SWREG419: Base address for second reference chroma compression table"]
    #[inline(always)]
    pub const fn base_ref_chr_tbl2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x068cusize) as _) }
    }
    #[doc = "VENC limit of chroma RFC buffer register"]
    #[inline(always)]
    pub const fn swreg420(self) -> crate::common::Reg<regs::Swreg420, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0690usize) as _) }
    }
    #[doc = "VENC reorder control register"]
    #[inline(always)]
    pub const fn swreg421(self) -> crate::common::Reg<regs::Swreg421, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0694usize) as _) }
    }
    #[doc = "VENC AXI read ID register"]
    #[inline(always)]
    pub const fn swreg422(self) -> crate::common::Reg<regs::Swreg422, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0698usize) as _) }
    }
    #[doc = "SWREG423: Base address MSB for reference luma compression table."]
    #[inline(always)]
    pub const fn base_ref_lum_tbl_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x069cusize) as _) }
    }
    #[doc = "SWREG424: Base address MSB for reference chroma compression table"]
    #[inline(always)]
    pub const fn base_ref_chr_tbl_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06a0usize) as _) }
    }
    #[doc = "SWREG425: Base address MSB for reconstructed luma compression table"]
    #[inline(always)]
    pub const fn base_rec_lum_tbl_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06a4usize) as _) }
    }
    #[doc = "SWREG426: Base address for reconstructed chroma compression table"]
    #[inline(always)]
    pub const fn base_rec_chr_tbl_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06a8usize) as _) }
    }
    #[doc = "SWREG427: Base address MSB for second reference luma compression table"]
    #[inline(always)]
    pub const fn base_ref_lum_tbl2_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06acusize) as _) }
    }
    #[doc = "SWREG428: Base address MSB for second reference chroma compression table"]
    #[inline(always)]
    pub const fn base_ref_chr_tbl2_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06b0usize) as _) }
    }
    #[doc = "SWREG429: High 32 bits of Base address for output stream data"]
    #[inline(always)]
    pub const fn base_stream_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06b4usize) as _) }
    }
    #[doc = "SWREG430: High 32 bits of Base address for output control data"]
    #[inline(always)]
    pub const fn base_control_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06b8usize) as _) }
    }
    #[doc = "SWREG431: High 32 bits of Base address for reference luma"]
    #[inline(always)]
    pub const fn base_ref_lum_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06bcusize) as _) }
    }
    #[doc = "SWREG432: High 32 bits of Base address for reference chroma"]
    #[inline(always)]
    pub const fn base_ref_chr_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06c0usize) as _) }
    }
    #[doc = "SWREG433: High 32 bits of Base address for reconstructed luma"]
    #[inline(always)]
    pub const fn base_rec_lum_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06c4usize) as _) }
    }
    #[doc = "SWREG434: High 32 bits of Base address for reconstructed chroma"]
    #[inline(always)]
    pub const fn base_rec_chr_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06c8usize) as _) }
    }
    #[doc = "SWREG435: High 32 bits of Base address for input picture luma"]
    #[inline(always)]
    pub const fn base_in_lum_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06ccusize) as _) }
    }
    #[doc = "SWREG436: High 32 bits of Base address for input picture cb"]
    #[inline(always)]
    pub const fn base_in_cb_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06d0usize) as _) }
    }
    #[doc = "SWREG437: High 32 bits of Base address for input picture cr"]
    #[inline(always)]
    pub const fn base_in_cr_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06d4usize) as _) }
    }
    #[doc = "VENC high 32 bits of base address for second reference luma register"]
    #[inline(always)]
    pub const fn swreg438(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06d8usize) as _) }
    }
    #[doc = "VENC high 32 bits of base address for second reference chroma register"]
    #[inline(always)]
    pub const fn swreg439(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06dcusize) as _) }
    }
    #[doc = "SWREG440: High 32 bits of H264 secondary ref pic base"]
    #[inline(always)]
    pub const fn h264_base_ref_lum2_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06e0usize) as _) }
    }
    #[doc = "SWREG441: High 32 bits of H264 secondary ref pic base"]
    #[inline(always)]
    pub const fn h264_base_ref_chr2_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06e4usize) as _) }
    }
    #[doc = "SWREG442: High 32 bits of Base address for next pic luminance"]
    #[inline(always)]
    pub const fn base_next_lum_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06e8usize) as _) }
    }
    #[doc = "SWREG443: High 32 bits of Base address for cabac context tables (H264) or probability tables (VP8)"]
    #[inline(always)]
    pub const fn base_cabac_ctx_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06ecusize) as _) }
    }
    #[doc = "SWREG444: High 32 bits of Base address for MV output writing"]
    #[inline(always)]
    pub const fn base_mv_write_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06f0usize) as _) }
    }
    #[doc = "SWREG449: High 32 bits of Base address for output of down-scaled encoder image in YUYV 4:2:2 format"]
    #[inline(always)]
    pub const fn base_scaled_out_lum_msb(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0704usize) as _) }
    }
    #[doc = "VENC low-latency control register"]
    #[inline(always)]
    pub const fn swreg497(self) -> crate::common::Reg<regs::Swreg497, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07c4usize) as _) }
    }
    #[doc = "VENC encoder line buffer offset register"]
    #[inline(always)]
    pub const fn swreg498(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07c8usize) as _) }
    }
}
pub mod regs {
    #[doc = "ROI area."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Roi(pub u32);
    impl Roi {
        #[doc = "ROI area bottom mb row (outside area)"]
        #[must_use]
        #[inline(always)]
        pub const fn bottom(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "ROI area bottom mb row (outside area)"]
        #[inline(always)]
        pub const fn set_bottom(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "ROI area top mb row (inside area)"]
        #[must_use]
        #[inline(always)]
        pub const fn top(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "ROI area top mb row (inside area)"]
        #[inline(always)]
        pub const fn set_top(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "ROI area right mb column (outside area) qp-=ROIx_DELTA_QP"]
        #[must_use]
        #[inline(always)]
        pub const fn right(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "ROI area right mb column (outside area) qp-=ROIx_DELTA_QP"]
        #[inline(always)]
        pub const fn set_right(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "ROI area left mb column (inside area) qp+=ROIx_DELTA_QP"]
        #[must_use]
        #[inline(always)]
        pub const fn left(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "ROI area left mb column (inside area) qp+=ROIx_DELTA_QP"]
        #[inline(always)]
        pub const fn set_left(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Roi {
        #[inline(always)]
        fn default() -> Roi {
            Roi(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Roi {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Roi")
                .field("bottom", &self.bottom())
                .field("top", &self.top())
                .field("right", &self.right())
                .field("left", &self.left())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Roi {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Roi {{ bottom: {=u8:?}, top: {=u8:?}, right: {=u8:?}, left: {=u8:?} }}",
                self.bottom(),
                self.top(),
                self.right(),
                self.left()
            )
        }
    }
    #[doc = "Bit cost of inter type and intra 16x16 favor."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegCost(pub u32);
    impl SegCost {
        #[doc = "Bit cost of inter type"]
        #[must_use]
        #[inline(always)]
        pub const fn cost_inter(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Bit cost of inter type"]
        #[inline(always)]
        pub const fn set_cost_inter(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Intra 16x16 mode favor in intra 16x16/4x4 selection"]
        #[must_use]
        #[inline(always)]
        pub const fn i16_favor(&self) -> u16 {
            let val = (self.0 >> 12usize) & 0xffff;
            val as u16
        }
        #[doc = "Intra 16x16 mode favor in intra 16x16/4x4 selection"]
        #[inline(always)]
        pub const fn set_i16_favor(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 12usize)) | (((val as u32) & 0xffff) << 12usize);
        }
    }
    impl Default for SegCost {
        #[inline(always)]
        fn default() -> SegCost {
            SegCost(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegCost {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegCost")
                .field("cost_inter", &self.cost_inter())
                .field("i16_favor", &self.i16_favor())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegCost {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegCost {{ cost_inter: {=u16:?}, i16_favor: {=u16:?} }}",
                self.cost_inter(),
                self.i16_favor()
            )
        }
    }
    #[doc = "Deadzone rate multipliers of planes 0-1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegDzRate0(pub u32);
    impl SegDzRate0 {
        #[doc = "Deadzone rate multiplier for plane 0"]
        #[must_use]
        #[inline(always)]
        pub const fn dz_rate_m0(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Deadzone rate multiplier for plane 0"]
        #[inline(always)]
        pub const fn set_dz_rate_m0(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
        #[doc = "Deadzone rate multiplier for plane 1"]
        #[must_use]
        #[inline(always)]
        pub const fn dz_rate_m1(&self) -> u16 {
            let val = (self.0 >> 14usize) & 0x3fff;
            val as u16
        }
        #[doc = "Deadzone rate multiplier for plane 1"]
        #[inline(always)]
        pub const fn set_dz_rate_m1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 14usize)) | (((val as u32) & 0x3fff) << 14usize);
        }
    }
    impl Default for SegDzRate0 {
        #[inline(always)]
        fn default() -> SegDzRate0 {
            SegDzRate0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegDzRate0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegDzRate0")
                .field("dz_rate_m0", &self.dz_rate_m0())
                .field("dz_rate_m1", &self.dz_rate_m1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegDzRate0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegDzRate0 {{ dz_rate_m0: {=u16:?}, dz_rate_m1: {=u16:?} }}",
                self.dz_rate_m0(),
                self.dz_rate_m1()
            )
        }
    }
    #[doc = "Deadzone rate multipliers of planes 2-3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegDzRate1(pub u32);
    impl SegDzRate1 {
        #[doc = "Deadzone rate multiplier for plane 2"]
        #[must_use]
        #[inline(always)]
        pub const fn dz_rate_m2(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Deadzone rate multiplier for plane 2"]
        #[inline(always)]
        pub const fn set_dz_rate_m2(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
        #[doc = "Deadzone rate multiplier for plane 3"]
        #[must_use]
        #[inline(always)]
        pub const fn dz_rate_m3(&self) -> u16 {
            let val = (self.0 >> 14usize) & 0x3fff;
            val as u16
        }
        #[doc = "Deadzone rate multiplier for plane 3"]
        #[inline(always)]
        pub const fn set_dz_rate_m3(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 14usize)) | (((val as u32) & 0x3fff) << 14usize);
        }
    }
    impl Default for SegDzRate1 {
        #[inline(always)]
        fn default() -> SegDzRate1 {
            SegDzRate1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegDzRate1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegDzRate1")
                .field("dz_rate_m2", &self.dz_rate_m2())
                .field("dz_rate_m3", &self.dz_rate_m3())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegDzRate1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegDzRate1 {{ dz_rate_m2: {=u16:?}, dz_rate_m3: {=u16:?} }}",
                self.dz_rate_m2(),
                self.dz_rate_m3()
            )
        }
    }
    #[doc = "Deadzone skip rates and DMV cost."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegDzSkipRate(pub u32);
    impl SegDzSkipRate {
        #[doc = "Deadzone rate for macroblock skip token 0"]
        #[must_use]
        #[inline(always)]
        pub const fn dz_skip_rate0(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Deadzone rate for macroblock skip token 0"]
        #[inline(always)]
        pub const fn set_dz_skip_rate0(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Deadzone rate for macroblock skip token 1"]
        #[must_use]
        #[inline(always)]
        pub const fn dz_skip_rate1(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Deadzone rate for macroblock skip token 1"]
        #[inline(always)]
        pub const fn set_dz_skip_rate1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "Coeff for dmv penalty for intra/inter selection"]
        #[must_use]
        #[inline(always)]
        pub const fn dmv_cost_const(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x0fff;
            val as u16
        }
        #[doc = "Coeff for dmv penalty for intra/inter selection"]
        #[inline(always)]
        pub const fn set_dmv_cost_const(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 20usize)) | (((val as u32) & 0x0fff) << 20usize);
        }
    }
    impl Default for SegDzSkipRate {
        #[inline(always)]
        fn default() -> SegDzSkipRate {
            SegDzSkipRate(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegDzSkipRate {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegDzSkipRate")
                .field("dz_skip_rate0", &self.dz_skip_rate0())
                .field("dz_skip_rate1", &self.dz_skip_rate1())
                .field("dmv_cost_const", &self.dmv_cost_const())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegDzSkipRate {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegDzSkipRate {{ dz_skip_rate0: {=u16:?}, dz_skip_rate1: {=u16:?}, dmv_cost_const: {=u16:?} }}",
                self.dz_skip_rate0(),
                self.dz_skip_rate1(),
                self.dmv_cost_const()
            )
        }
    }
    #[doc = "Golden penalty, intra 16x16 and previous mode favor."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegExtFavor0(pub u32);
    impl SegExtFavor0 {
        #[doc = "Penalty value for second reference frame zero-mv. VP8 golden / H.264 LTR. \\[0..255\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn golden_penalty(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Penalty value for second reference frame zero-mv. VP8 golden / H.264 LTR. \\[0..255\\]"]
        #[inline(always)]
        pub const fn set_golden_penalty(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Intra 16x16 mode favor in intra 16x16/4x4 selection"]
        #[must_use]
        #[inline(always)]
        pub const fn i16_favor(&self) -> u16 {
            let val = (self.0 >> 8usize) & 0xffff;
            val as u16
        }
        #[doc = "Intra 16x16 mode favor in intra 16x16/4x4 selection"]
        #[inline(always)]
        pub const fn set_i16_favor(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 8usize)) | (((val as u32) & 0xffff) << 8usize);
        }
        #[doc = "Intra 4x4 previous mode favor for H.264"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_prev_mode_favor(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Intra 4x4 previous mode favor for H.264"]
        #[inline(always)]
        pub const fn set_i4_prev_mode_favor(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for SegExtFavor0 {
        #[inline(always)]
        fn default() -> SegExtFavor0 {
            SegExtFavor0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegExtFavor0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegExtFavor0")
                .field("golden_penalty", &self.golden_penalty())
                .field("i16_favor", &self.i16_favor())
                .field("i4_prev_mode_favor", &self.i4_prev_mode_favor())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegExtFavor0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegExtFavor0 {{ golden_penalty: {=u8:?}, i16_favor: {=u16:?}, i4_prev_mode_favor: {=u8:?} }}",
                self.golden_penalty(),
                self.i16_favor(),
                self.i4_prev_mode_favor()
            )
        }
    }
    #[doc = "Inter favor and skip penalty."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegExtFavor1(pub u32);
    impl SegExtFavor1 {
        #[doc = "Inter MB mode favor in intra/inter selection"]
        #[must_use]
        #[inline(always)]
        pub const fn inter_favor(&self) -> u16 {
            let val = (self.0 >> 8usize) & 0xffff;
            val as u16
        }
        #[doc = "Inter MB mode favor in intra/inter selection"]
        #[inline(always)]
        pub const fn set_inter_favor(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 8usize)) | (((val as u32) & 0xffff) << 8usize);
        }
        #[doc = "Skip mode (zero/nearest/near) penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn skip_penalty(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Skip mode (zero/nearest/near) penalty"]
        #[inline(always)]
        pub const fn set_skip_penalty(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for SegExtFavor1 {
        #[inline(always)]
        fn default() -> SegExtFavor1 {
            SegExtFavor1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegExtFavor1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegExtFavor1")
                .field("inter_favor", &self.inter_favor())
                .field("skip_penalty", &self.skip_penalty())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegExtFavor1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegExtFavor1 {{ inter_favor: {=u16:?}, skip_penalty: {=u8:?} }}",
                self.inter_favor(),
                self.skip_penalty()
            )
        }
    }
    #[doc = "Split 4x4 and DMV penalties."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegExtSplitPenalty1(pub u32);
    impl SegExtSplitPenalty1 {
        #[doc = "Penalty for using 4x4 MV."]
        #[must_use]
        #[inline(always)]
        pub const fn split_penalty4x4(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "Penalty for using 4x4 MV."]
        #[inline(always)]
        pub const fn set_split_penalty4x4(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Differential MV penalty for 1/4p ME. DMVPenaltyQp"]
        #[must_use]
        #[inline(always)]
        pub const fn dmv_penalty_qp(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x03ff;
            val as u16
        }
        #[doc = "Differential MV penalty for 1/4p ME. DMVPenaltyQp"]
        #[inline(always)]
        pub const fn set_dmv_penalty_qp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 20usize)) | (((val as u32) & 0x03ff) << 20usize);
        }
    }
    impl Default for SegExtSplitPenalty1 {
        #[inline(always)]
        fn default() -> SegExtSplitPenalty1 {
            SegExtSplitPenalty1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegExtSplitPenalty1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegExtSplitPenalty1")
                .field("split_penalty4x4", &self.split_penalty4x4())
                .field("dmv_penalty_qp", &self.dmv_penalty_qp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegExtSplitPenalty1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegExtSplitPenalty1 {{ split_penalty4x4: {=u16:?}, dmv_penalty_qp: {=u16:?} }}",
                self.split_penalty4x4(),
                self.dmv_penalty_qp()
            )
        }
    }
    #[doc = "Inter favor, skip and golden penalties."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegFavor(pub u32);
    impl SegFavor {
        #[doc = "Inter MB mode favor in intra/inter selection"]
        #[must_use]
        #[inline(always)]
        pub const fn inter_favor(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Inter MB mode favor in intra/inter selection"]
        #[inline(always)]
        pub const fn set_inter_favor(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Skip mode (zero/nearest/near) penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn skip_penalty(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Skip mode (zero/nearest/near) penalty"]
        #[inline(always)]
        pub const fn set_skip_penalty(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Penalty value for second reference frame zero-mv. VP8 golden / H.264 LTR. \\[0..255\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn golden_penalty(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Penalty value for second reference frame zero-mv. VP8 golden / H.264 LTR. \\[0..255\\]"]
        #[inline(always)]
        pub const fn set_golden_penalty(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for SegFavor {
        #[inline(always)]
        fn default() -> SegFavor {
            SegFavor(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegFavor {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegFavor")
                .field("inter_favor", &self.inter_favor())
                .field("skip_penalty", &self.skip_penalty())
                .field("golden_penalty", &self.golden_penalty())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegFavor {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegFavor {{ inter_favor: {=u16:?}, skip_penalty: {=u8:?}, golden_penalty: {=u8:?} }}",
                self.inter_favor(),
                self.skip_penalty(),
                self.golden_penalty()
            )
        }
    }
    #[doc = "Intra 16x16 mode 0-2 penalties."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegIntraPenalty0(pub u32);
    impl SegIntraPenalty0 {
        #[doc = "Intra 16x16 mode 0 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i16_mode0_penalty(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 16x16 mode 0 penalty"]
        #[inline(always)]
        pub const fn set_i16_mode0_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Intra 16x16 mode 1 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i16_mode1_penalty(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 16x16 mode 1 penalty"]
        #[inline(always)]
        pub const fn set_i16_mode1_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "Intra 16x16 mode 2 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i16_mode2_penalty(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 16x16 mode 2 penalty"]
        #[inline(always)]
        pub const fn set_i16_mode2_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 20usize)) | (((val as u32) & 0x03ff) << 20usize);
        }
    }
    impl Default for SegIntraPenalty0 {
        #[inline(always)]
        fn default() -> SegIntraPenalty0 {
            SegIntraPenalty0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegIntraPenalty0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegIntraPenalty0")
                .field("i16_mode0_penalty", &self.i16_mode0_penalty())
                .field("i16_mode1_penalty", &self.i16_mode1_penalty())
                .field("i16_mode2_penalty", &self.i16_mode2_penalty())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegIntraPenalty0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegIntraPenalty0 {{ i16_mode0_penalty: {=u16:?}, i16_mode1_penalty: {=u16:?}, i16_mode2_penalty: {=u16:?} }}",
                self.i16_mode0_penalty(),
                self.i16_mode1_penalty(),
                self.i16_mode2_penalty()
            )
        }
    }
    #[doc = "Intra 16x16 mode 3 and intra 4x4 mode 0-1 penalties."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegIntraPenalty1(pub u32);
    impl SegIntraPenalty1 {
        #[doc = "Intra 16x16 mode 3 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i16_mode3_penalty(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 16x16 mode 3 penalty"]
        #[inline(always)]
        pub const fn set_i16_mode3_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Intra 4x4 mode 0 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode0_penalty(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 0 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode0_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "Intra 4x4 mode 1 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode1_penalty(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 1 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode1_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 20usize)) | (((val as u32) & 0x03ff) << 20usize);
        }
    }
    impl Default for SegIntraPenalty1 {
        #[inline(always)]
        fn default() -> SegIntraPenalty1 {
            SegIntraPenalty1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegIntraPenalty1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegIntraPenalty1")
                .field("i16_mode3_penalty", &self.i16_mode3_penalty())
                .field("i4_mode0_penalty", &self.i4_mode0_penalty())
                .field("i4_mode1_penalty", &self.i4_mode1_penalty())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegIntraPenalty1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegIntraPenalty1 {{ i16_mode3_penalty: {=u16:?}, i4_mode0_penalty: {=u16:?}, i4_mode1_penalty: {=u16:?} }}",
                self.i16_mode3_penalty(),
                self.i4_mode0_penalty(),
                self.i4_mode1_penalty()
            )
        }
    }
    #[doc = "Intra 4x4 mode 2-4 penalties."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegIntraPenalty2(pub u32);
    impl SegIntraPenalty2 {
        #[doc = "Intra 4x4 mode 2 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode2_penalty(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 2 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode2_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Intra 4x4 mode 3 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode3_penalty(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 3 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode3_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "Intra 4x4 mode 4 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode4_penalty(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 4 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode4_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 20usize)) | (((val as u32) & 0x03ff) << 20usize);
        }
    }
    impl Default for SegIntraPenalty2 {
        #[inline(always)]
        fn default() -> SegIntraPenalty2 {
            SegIntraPenalty2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegIntraPenalty2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegIntraPenalty2")
                .field("i4_mode2_penalty", &self.i4_mode2_penalty())
                .field("i4_mode3_penalty", &self.i4_mode3_penalty())
                .field("i4_mode4_penalty", &self.i4_mode4_penalty())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegIntraPenalty2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegIntraPenalty2 {{ i4_mode2_penalty: {=u16:?}, i4_mode3_penalty: {=u16:?}, i4_mode4_penalty: {=u16:?} }}",
                self.i4_mode2_penalty(),
                self.i4_mode3_penalty(),
                self.i4_mode4_penalty()
            )
        }
    }
    #[doc = "Intra 4x4 mode 5-7 penalties."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegIntraPenalty3(pub u32);
    impl SegIntraPenalty3 {
        #[doc = "Intra 4x4 mode 5 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode5_penalty(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 5 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode5_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Intra 4x4 mode 6 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode6_penalty(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 6 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode6_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "Intra 4x4 mode 7 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode7_penalty(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 7 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode7_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 20usize)) | (((val as u32) & 0x03ff) << 20usize);
        }
    }
    impl Default for SegIntraPenalty3 {
        #[inline(always)]
        fn default() -> SegIntraPenalty3 {
            SegIntraPenalty3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegIntraPenalty3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegIntraPenalty3")
                .field("i4_mode5_penalty", &self.i4_mode5_penalty())
                .field("i4_mode6_penalty", &self.i4_mode6_penalty())
                .field("i4_mode7_penalty", &self.i4_mode7_penalty())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegIntraPenalty3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegIntraPenalty3 {{ i4_mode5_penalty: {=u16:?}, i4_mode6_penalty: {=u16:?}, i4_mode7_penalty: {=u16:?} }}",
                self.i4_mode5_penalty(),
                self.i4_mode6_penalty(),
                self.i4_mode7_penalty()
            )
        }
    }
    #[doc = "Intra 4x4 mode 8-9 penalties and previous mode favor."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegIntraPenalty4(pub u32);
    impl SegIntraPenalty4 {
        #[doc = "Intra 4x4 mode 8 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode8_penalty(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 8 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode8_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Intra 4x4 mode 9 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_mode9_penalty(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Intra 4x4 mode 9 penalty"]
        #[inline(always)]
        pub const fn set_i4_mode9_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "Intra 4x4 previous mode favor for H.264"]
        #[must_use]
        #[inline(always)]
        pub const fn i4_prev_mode_favor(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0xff;
            val as u8
        }
        #[doc = "Intra 4x4 previous mode favor for H.264"]
        #[inline(always)]
        pub const fn set_i4_prev_mode_favor(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 20usize)) | (((val as u32) & 0xff) << 20usize);
        }
    }
    impl Default for SegIntraPenalty4 {
        #[inline(always)]
        fn default() -> SegIntraPenalty4 {
            SegIntraPenalty4(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegIntraPenalty4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegIntraPenalty4")
                .field("i4_mode8_penalty", &self.i4_mode8_penalty())
                .field("i4_mode9_penalty", &self.i4_mode9_penalty())
                .field("i4_prev_mode_favor", &self.i4_prev_mode_favor())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegIntraPenalty4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegIntraPenalty4 {{ i4_mode8_penalty: {=u16:?}, i4_mode9_penalty: {=u16:?}, i4_prev_mode_favor: {=u8:?} }}",
                self.i4_mode8_penalty(),
                self.i4_mode9_penalty(),
                self.i4_prev_mode_favor()
            )
        }
    }
    #[doc = "Split 8x4, 8x8 and 16x8 penalties."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegSplitPenalty0(pub u32);
    impl SegSplitPenalty0 {
        #[doc = "Penalty for using 8x4 or 4x8 MV."]
        #[must_use]
        #[inline(always)]
        pub const fn split_penalty8x4(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Penalty for using 8x4 or 4x8 MV."]
        #[inline(always)]
        pub const fn set_split_penalty8x4(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Penalty for using 8x8 MV."]
        #[must_use]
        #[inline(always)]
        pub const fn split_penalty8x8(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Penalty for using 8x8 MV."]
        #[inline(always)]
        pub const fn set_split_penalty8x8(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "Penalty for using 16x8 or 8x16 MV."]
        #[must_use]
        #[inline(always)]
        pub const fn split_penalty16x8(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x03ff;
            val as u16
        }
        #[doc = "Penalty for using 16x8 or 8x16 MV."]
        #[inline(always)]
        pub const fn set_split_penalty16x8(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 20usize)) | (((val as u32) & 0x03ff) << 20usize);
        }
    }
    impl Default for SegSplitPenalty0 {
        #[inline(always)]
        fn default() -> SegSplitPenalty0 {
            SegSplitPenalty0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegSplitPenalty0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegSplitPenalty0")
                .field("split_penalty8x4", &self.split_penalty8x4())
                .field("split_penalty8x8", &self.split_penalty8x8())
                .field("split_penalty16x8", &self.split_penalty16x8())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegSplitPenalty0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegSplitPenalty0 {{ split_penalty8x4: {=u16:?}, split_penalty8x8: {=u16:?}, split_penalty16x8: {=u16:?} }}",
                self.split_penalty8x4(),
                self.split_penalty8x8(),
                self.split_penalty16x8()
            )
        }
    }
    #[doc = "Split 4x4, split zero and DMV penalties."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SegSplitPenalty1(pub u32);
    impl SegSplitPenalty1 {
        #[doc = "Penalty for using 4x4 MV."]
        #[must_use]
        #[inline(always)]
        pub const fn split_penalty4x4(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "Penalty for using 4x4 MV."]
        #[inline(always)]
        pub const fn set_split_penalty4x4(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Penalty for using zero-MV in 16x8/8x16/8x8 split"]
        #[must_use]
        #[inline(always)]
        pub const fn split_zero_penalty(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Penalty for using zero-MV in 16x8/8x16/8x8 split"]
        #[inline(always)]
        pub const fn set_split_zero_penalty(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "Differential MV penalty for 1/4p ME. DMVPenaltyQp"]
        #[must_use]
        #[inline(always)]
        pub const fn dmv_penalty_qp(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x03ff;
            val as u16
        }
        #[doc = "Differential MV penalty for 1/4p ME. DMVPenaltyQp"]
        #[inline(always)]
        pub const fn set_dmv_penalty_qp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 20usize)) | (((val as u32) & 0x03ff) << 20usize);
        }
    }
    impl Default for SegSplitPenalty1 {
        #[inline(always)]
        fn default() -> SegSplitPenalty1 {
            SegSplitPenalty1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SegSplitPenalty1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SegSplitPenalty1")
                .field("split_penalty4x4", &self.split_penalty4x4())
                .field("split_zero_penalty", &self.split_zero_penalty())
                .field("dmv_penalty_qp", &self.dmv_penalty_qp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SegSplitPenalty1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SegSplitPenalty1 {{ split_penalty4x4: {=u16:?}, split_zero_penalty: {=u16:?}, dmv_penalty_qp: {=u16:?} }}",
                self.split_penalty4x4(),
                self.split_zero_penalty(),
                self.dmv_penalty_qp()
            )
        }
    }
    #[doc = "VENC ID register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg0(pub u32);
    impl Swreg0 {
        #[doc = "Build number defined in synthesis."]
        #[must_use]
        #[inline(always)]
        pub const fn product_build(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Build number defined in synthesis."]
        #[inline(always)]
        pub const fn set_product_build(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Minor number"]
        #[must_use]
        #[inline(always)]
        pub const fn product_minor(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0xff;
            val as u8
        }
        #[doc = "Minor number"]
        #[inline(always)]
        pub const fn set_product_minor(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 4usize)) | (((val as u32) & 0xff) << 4usize);
        }
        #[doc = "Major number"]
        #[must_use]
        #[inline(always)]
        pub const fn product_major(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x0f;
            val as u8
        }
        #[doc = "Major number"]
        #[inline(always)]
        pub const fn set_product_major(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
        }
        #[doc = "Product ID"]
        #[must_use]
        #[inline(always)]
        pub const fn product_id(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Product ID"]
        #[inline(always)]
        pub const fn set_product_id(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Swreg0 {
        #[inline(always)]
        fn default() -> Swreg0 {
            Swreg0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg0")
                .field("product_build", &self.product_build())
                .field("product_minor", &self.product_minor())
                .field("product_major", &self.product_major())
                .field("product_id", &self.product_id())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg0 {{ product_build: {=u8:?}, product_minor: {=u8:?}, product_major: {=u8:?}, product_id: {=u16:?} }}",
                self.product_build(),
                self.product_minor(),
                self.product_major(),
                self.product_id()
            )
        }
    }
    #[doc = "VENC interrupt register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg1(pub u32);
    impl Swreg1 {
        #[doc = "HINTenc Interrupt from HW. SW resets at IRQ handler."]
        #[must_use]
        #[inline(always)]
        pub const fn irq(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "HINTenc Interrupt from HW. SW resets at IRQ handler."]
        #[inline(always)]
        pub const fn set_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "IRQ disable. No interrupts from HW. SW must use polling."]
        #[must_use]
        #[inline(always)]
        pub const fn irq_disable(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ disable. No interrupts from HW. SW must use polling."]
        #[inline(always)]
        pub const fn set_irq_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "IRQ frame ready status bit. Encoder has finished a frame."]
        #[must_use]
        #[inline(always)]
        pub const fn irq_frame_ready(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ frame ready status bit. Encoder has finished a frame."]
        #[inline(always)]
        pub const fn set_irq_frame_ready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "IRQ bus error status bit."]
        #[must_use]
        #[inline(always)]
        pub const fn irq_bus_error(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ bus error status bit."]
        #[inline(always)]
        pub const fn set_irq_bus_error(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IRQ SW reset status bit."]
        #[must_use]
        #[inline(always)]
        pub const fn irq_reset(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ SW reset status bit."]
        #[inline(always)]
        pub const fn set_irq_reset(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IRQ buffer full status bit. bufferFullInterrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn irq_buffer(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ buffer full status bit. bufferFullInterrupt"]
        #[inline(always)]
        pub const fn set_irq_buffer(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "IRQ HW timeout status bit. HW encoding failed."]
        #[must_use]
        #[inline(always)]
        pub const fn irq_timeout(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ HW timeout status bit. HW encoding failed."]
        #[inline(always)]
        pub const fn set_irq_timeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "IRQ slice ready status bit. Slice is ready but frame encoding continues."]
        #[must_use]
        #[inline(always)]
        pub const fn irq_slice_ready(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ slice ready status bit. Slice is ready but frame encoding continues."]
        #[inline(always)]
        pub const fn set_irq_slice_ready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "IRQ stream format fuse status bit. Format disabled by fuse."]
        #[must_use]
        #[inline(always)]
        pub const fn irq_fuse(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ stream format fuse status bit. Format disabled by fuse."]
        #[inline(always)]
        pub const fn set_irq_fuse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "IRQ line buffer status bit. One line buffer reading has been done."]
        #[must_use]
        #[inline(always)]
        pub const fn irq_low_latency(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ line buffer status bit. One line buffer reading has been done."]
        #[inline(always)]
        pub const fn set_irq_low_latency(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "IRQ Compressed reference buffer overflow status bit."]
        #[must_use]
        #[inline(always)]
        pub const fn irq_rfc_buf_overflow(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "IRQ Compressed reference buffer overflow status bit."]
        #[inline(always)]
        pub const fn set_irq_rfc_buf_overflow(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Swreg1 {
        #[inline(always)]
        fn default() -> Swreg1 {
            Swreg1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg1")
                .field("irq", &self.irq())
                .field("irq_disable", &self.irq_disable())
                .field("irq_frame_ready", &self.irq_frame_ready())
                .field("irq_bus_error", &self.irq_bus_error())
                .field("irq_reset", &self.irq_reset())
                .field("irq_buffer", &self.irq_buffer())
                .field("irq_timeout", &self.irq_timeout())
                .field("irq_slice_ready", &self.irq_slice_ready())
                .field("irq_fuse", &self.irq_fuse())
                .field("irq_low_latency", &self.irq_low_latency())
                .field("irq_rfc_buf_overflow", &self.irq_rfc_buf_overflow())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg1 {{ irq: {=bool:?}, irq_disable: {=bool:?}, irq_frame_ready: {=bool:?}, irq_bus_error: {=bool:?}, irq_reset: {=bool:?}, irq_buffer: {=bool:?}, irq_timeout: {=bool:?}, irq_slice_ready: {=bool:?}, irq_fuse: {=bool:?}, irq_low_latency: {=bool:?}, irq_rfc_buf_overflow: {=bool:?} }}",
                self.irq(),
                self.irq_disable(),
                self.irq_frame_ready(),
                self.irq_bus_error(),
                self.irq_reset(),
                self.irq_buffer(),
                self.irq_timeout(),
                self.irq_slice_ready(),
                self.irq_fuse(),
                self.irq_low_latency(),
                self.irq_rfc_buf_overflow()
            )
        }
    }
    #[doc = "VENC encoder control register 0"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg14(pub u32);
    impl Swreg14 {
        #[doc = "Encoder enable"]
        #[must_use]
        #[inline(always)]
        pub const fn enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Encoder enable"]
        #[inline(always)]
        pub const fn set_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Encoding mode. streamType. 1=VP8. 2=JPEG. 3=H264"]
        #[must_use]
        #[inline(always)]
        pub const fn encoding_mode(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x03;
            val as u8
        }
        #[doc = "Encoding mode. streamType. 1=VP8. 2=JPEG. 3=H264"]
        #[inline(always)]
        pub const fn set_encoding_mode(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val as u32) & 0x03) << 1usize);
        }
        #[doc = "Encoded picture type. frameType. 0=INTER. 1=INTRA(IDR). 2=MVC-INTER. 3=MVC-INTER(ref mod)."]
        #[must_use]
        #[inline(always)]
        pub const fn picture_type(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x03;
            val as u8
        }
        #[doc = "Encoded picture type. frameType. 0=INTER. 1=INTRA(IDR). 2=MVC-INTER. 3=MVC-INTER(ref mod)."]
        #[inline(always)]
        pub const fn set_picture_type(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val as u32) & 0x03) << 3usize);
        }
        #[doc = "Disable writing of reconstructed image. recWriteDisable"]
        #[must_use]
        #[inline(always)]
        pub const fn rec_write_disable(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Disable writing of reconstructed image. recWriteDisable"]
        #[inline(always)]
        pub const fn set_rec_write_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Size of buffer used when writing reconstructed image. 0=1 MB buffered (write burst for every MB). 1=4 MBs buffered (write burst for every fourth MB)"]
        #[must_use]
        #[inline(always)]
        pub const fn rec_write_buffer(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Size of buffer used when writing reconstructed image. 0=1 MB buffered (write burst for every MB). 1=4 MBs buffered (write burst for every fourth MB)"]
        #[inline(always)]
        pub const fn set_rec_write_buffer(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Encoded height. lumHeight (macroblocks) H264:\\[6..255\\]
JPEG:\\[2..511\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn height(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x01ff;
            val as u16
        }
        #[doc = "Encoded height. lumHeight (macroblocks) H264:\\[6..255\\]
JPEG:\\[2..511\\]"]
        #[inline(always)]
        pub const fn set_height(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 10usize)) | (((val as u32) & 0x01ff) << 10usize);
        }
        #[doc = "Encoded width. lumWidth (macroblocks) H264:\\[9..255\\]
JPEG:\\[6..511\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn width(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x01ff;
            val as u16
        }
        #[doc = "Encoded width. lumWidth (macroblocks) H264:\\[9..255\\]
JPEG:\\[6..511\\]"]
        #[inline(always)]
        pub const fn set_width(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 19usize)) | (((val as u32) & 0x01ff) << 19usize);
        }
        #[doc = "Enable interrupt for slice ready"]
        #[must_use]
        #[inline(always)]
        pub const fn int_slice_ready(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Enable interrupt for slice ready"]
        #[inline(always)]
        pub const fn set_int_slice_ready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Enable writing size of each NAL unit to BaseControl, nalSizeWriteOut"]
        #[must_use]
        #[inline(always)]
        pub const fn nal_size_write(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Enable writing size of each NAL unit to BaseControl, nalSizeWriteOut"]
        #[inline(always)]
        pub const fn set_nal_size_write(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Enable writing MV and SAD of each MB to BaseMvWrite"]
        #[must_use]
        #[inline(always)]
        pub const fn mv_write(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Enable writing MV and SAD of each MB to BaseMvWrite"]
        #[inline(always)]
        pub const fn set_mv_write(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Enable interrupt for timeout"]
        #[must_use]
        #[inline(always)]
        pub const fn int_timeout(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Enable interrupt for timeout"]
        #[inline(always)]
        pub const fn set_int_timeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Swreg14 {
        #[inline(always)]
        fn default() -> Swreg14 {
            Swreg14(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg14 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg14")
                .field("enable", &self.enable())
                .field("encoding_mode", &self.encoding_mode())
                .field("picture_type", &self.picture_type())
                .field("rec_write_disable", &self.rec_write_disable())
                .field("rec_write_buffer", &self.rec_write_buffer())
                .field("height", &self.height())
                .field("width", &self.width())
                .field("int_slice_ready", &self.int_slice_ready())
                .field("nal_size_write", &self.nal_size_write())
                .field("mv_write", &self.mv_write())
                .field("int_timeout", &self.int_timeout())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg14 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg14 {{ enable: {=bool:?}, encoding_mode: {=u8:?}, picture_type: {=u8:?}, rec_write_disable: {=bool:?}, rec_write_buffer: {=bool:?}, height: {=u16:?}, width: {=u16:?}, int_slice_ready: {=bool:?}, nal_size_write: {=bool:?}, mv_write: {=bool:?}, int_timeout: {=bool:?} }}",
                self.enable(),
                self.encoding_mode(),
                self.picture_type(),
                self.rec_write_disable(),
                self.rec_write_buffer(),
                self.height(),
                self.width(),
                self.int_slice_ready(),
                self.nal_size_write(),
                self.mv_write(),
                self.int_timeout()
            )
        }
    }
    #[doc = "VENC encoder control register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg15(pub u32);
    impl Swreg15 {
        #[doc = "Input image rotation. 0=disabled. 1=90 degrees right. 2=90 degrees left. 3=180 degrees right."]
        #[must_use]
        #[inline(always)]
        pub const fn input_rot(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Input image rotation. 0=disabled. 1=90 degrees right. 2=90 degrees left. 3=180 degrees right."]
        #[inline(always)]
        pub const fn set_input_rot(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Input image format. inputFormat. YUV420P/YUV420SP/YUYV422/UYVY422/RGB565/RGB555/RGB444/RGB888/RGB101010/P010SP/P010P"]
        #[must_use]
        #[inline(always)]
        pub const fn input_format(&self) -> u8 {
            let val = (self.0 >> 2usize) & 0x0f;
            val as u8
        }
        #[doc = "Input image format. inputFormat. YUV420P/YUV420SP/YUYV422/UYVY422/RGB565/RGB555/RGB444/RGB888/RGB101010/P010SP/P010P"]
        #[inline(always)]
        pub const fn set_input_format(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 2usize)) | (((val as u32) & 0x0f) << 2usize);
        }
        #[doc = "Overfill pixels on bottom edge of image. YFill. \\[0..15\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn y_fill(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x0f;
            val as u8
        }
        #[doc = "Overfill pixels on bottom edge of image. YFill. \\[0..15\\]"]
        #[inline(always)]
        pub const fn set_y_fill(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 6usize)) | (((val as u32) & 0x0f) << 6usize);
        }
        #[doc = "Overfill pixels on right edge of image div4 \\[0..3\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn x_fill(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x03;
            val as u8
        }
        #[doc = "Overfill pixels on right edge of image div4 \\[0..3\\]"]
        #[inline(always)]
        pub const fn set_x_fill(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val as u32) & 0x03) << 10usize);
        }
        #[doc = "Input luminance row length. lumWidthSrc (bytes) \\[96..8192\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn row_length(&self) -> u16 {
            let val = (self.0 >> 12usize) & 0x3fff;
            val as u16
        }
        #[doc = "Input luminance row length. lumWidthSrc (bytes) \\[96..8192\\]"]
        #[inline(always)]
        pub const fn set_row_length(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 12usize)) | (((val as u32) & 0x3fff) << 12usize);
        }
        #[doc = "Input luminance offset (bytes) \\[0..7\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn lum_offset(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x07;
            val as u8
        }
        #[doc = "Input luminance offset (bytes) \\[0..7\\]"]
        #[inline(always)]
        pub const fn set_lum_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 26usize)) | (((val as u32) & 0x07) << 26usize);
        }
        #[doc = "Input chrominance offset (bytes) \\[0..7\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn chr_offset(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x07;
            val as u8
        }
        #[doc = "Input chrominance offset (bytes) \\[0..7\\]"]
        #[inline(always)]
        pub const fn set_chr_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 29usize)) | (((val as u32) & 0x07) << 29usize);
        }
    }
    impl Default for Swreg15 {
        #[inline(always)]
        fn default() -> Swreg15 {
            Swreg15(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg15 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg15")
                .field("input_rot", &self.input_rot())
                .field("input_format", &self.input_format())
                .field("y_fill", &self.y_fill())
                .field("x_fill", &self.x_fill())
                .field("row_length", &self.row_length())
                .field("lum_offset", &self.lum_offset())
                .field("chr_offset", &self.chr_offset())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg15 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg15 {{ input_rot: {=u8:?}, input_format: {=u8:?}, y_fill: {=u8:?}, x_fill: {=u8:?}, row_length: {=u16:?}, lum_offset: {=u8:?}, chr_offset: {=u8:?} }}",
                self.input_rot(),
                self.input_format(),
                self.y_fill(),
                self.x_fill(),
                self.row_length(),
                self.lum_offset(),
                self.chr_offset()
            )
        }
    }
    #[doc = "VENC encoder control register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg16(pub u32);
    impl Swreg16 {
        #[doc = "H.264 Constrained intra prediction enable. constIntraPred"]
        #[must_use]
        #[inline(always)]
        pub const fn constr_ip(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "H.264 Constrained intra prediction enable. constIntraPred"]
        #[inline(always)]
        pub const fn set_constr_ip(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "H.264 IDR picture ID"]
        #[must_use]
        #[inline(always)]
        pub const fn idr_pic_id(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x0f;
            val as u8
        }
        #[doc = "H.264 IDR picture ID"]
        #[inline(always)]
        pub const fn set_idr_pic_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 1usize)) | (((val as u32) & 0x0f) << 1usize);
        }
        #[doc = "H.264 Chroma qp index offset \\[-12..12\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn chroma_qp(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x1f;
            val as u8
        }
        #[doc = "H.264 Chroma qp index offset \\[-12..12\\]"]
        #[inline(always)]
        pub const fn set_chroma_qp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 13usize)) | (((val as u32) & 0x1f) << 13usize);
        }
        #[doc = "H.264 Slice filter beta offset div2 \\[-6..6\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn slice_beta(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0x0f;
            val as u8
        }
        #[doc = "H.264 Slice filter beta offset div2 \\[-6..6\\]"]
        #[inline(always)]
        pub const fn set_slice_beta(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 18usize)) | (((val as u32) & 0x0f) << 18usize);
        }
        #[doc = "H.264 Slice filter alpha c0 offset div2 \\[-6..6\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn slice_alpha(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "H.264 Slice filter alpha c0 offset div2 \\[-6..6\\]"]
        #[inline(always)]
        pub const fn set_slice_alpha(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "H.264 Pic init qp in PPS \\[0..51\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn pic_init_qp(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x3f;
            val as u8
        }
        #[doc = "H.264 Pic init qp in PPS \\[0..51\\]"]
        #[inline(always)]
        pub const fn set_pic_init_qp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 26usize)) | (((val as u32) & 0x3f) << 26usize);
        }
    }
    impl Default for Swreg16 {
        #[inline(always)]
        fn default() -> Swreg16 {
            Swreg16(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg16 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg16")
                .field("constr_ip", &self.constr_ip())
                .field("idr_pic_id", &self.idr_pic_id())
                .field("chroma_qp", &self.chroma_qp())
                .field("slice_beta", &self.slice_beta())
                .field("slice_alpha", &self.slice_alpha())
                .field("pic_init_qp", &self.pic_init_qp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg16 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg16 {{ constr_ip: {=bool:?}, idr_pic_id: {=u8:?}, chroma_qp: {=u8:?}, slice_beta: {=u8:?}, slice_alpha: {=u8:?}, pic_init_qp: {=u8:?} }}",
                self.constr_ip(),
                self.idr_pic_id(),
                self.chroma_qp(),
                self.slice_beta(),
                self.slice_alpha(),
                self.pic_init_qp()
            )
        }
    }
    #[doc = "VENC encoder control register 3"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg17(pub u32);
    impl Swreg17 {
        #[doc = "H.264 Frame num"]
        #[must_use]
        #[inline(always)]
        pub const fn frame_num(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "H.264 Frame num"]
        #[inline(always)]
        pub const fn set_frame_num(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "H.264 Intra prediction previous 4x4 mode favor"]
        #[must_use]
        #[inline(always)]
        pub const fn ip_prev_mode_favor(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "H.264 Intra prediction previous 4x4 mode favor"]
        #[inline(always)]
        pub const fn set_ip_prev_mode_favor(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "H.264 pic_parameter_set_id"]
        #[must_use]
        #[inline(always)]
        pub const fn ppsid(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "H.264 pic_parameter_set_id"]
        #[inline(always)]
        pub const fn set_ppsid(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Swreg17 {
        #[inline(always)]
        fn default() -> Swreg17 {
            Swreg17(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg17 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg17")
                .field("frame_num", &self.frame_num())
                .field("ip_prev_mode_favor", &self.ip_prev_mode_favor())
                .field("ppsid", &self.ppsid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg17 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg17 {{ frame_num: {=u16:?}, ip_prev_mode_favor: {=u8:?}, ppsid: {=u8:?} }}",
                self.frame_num(),
                self.ip_prev_mode_favor(),
                self.ppsid()
            )
        }
    }
    #[doc = "VENC encoder control register 4"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg18(pub u32);
    impl Swreg18 {
        #[doc = "Intra prediction intra 16x16 mode favor"]
        #[must_use]
        #[inline(always)]
        pub const fn ip_intra16_favor(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Intra prediction intra 16x16 mode favor"]
        #[inline(always)]
        pub const fn set_ip_intra16_favor(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "H.264 Stream mode. byteStream. 0=NAL unit stream. 1=Byte stream"]
        #[must_use]
        #[inline(always)]
        pub const fn stream_mode(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "H.264 Stream mode. byteStream. 0=NAL unit stream. 1=Byte stream"]
        #[inline(always)]
        pub const fn set_stream_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "H.264 Inter 4x4 mode restriction. restricted4x4Mode"]
        #[must_use]
        #[inline(always)]
        pub const fn inter4_restrict(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "H.264 Inter 4x4 mode restriction. restricted4x4Mode"]
        #[inline(always)]
        pub const fn set_inter4_restrict(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "H.264 CABAC / VP8 boolenc enable. entropyCodingMode. 0=CAVLC (Baseline Profile H.264). 1=CABAC (Main Profile H.264)"]
        #[must_use]
        #[inline(always)]
        pub const fn cabac_enable(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "H.264 CABAC / VP8 boolenc enable. entropyCodingMode. 0=CAVLC (Baseline Profile H.264). 1=CABAC (Main Profile H.264)"]
        #[inline(always)]
        pub const fn set_cabac_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "H.264 CABAC initial IDC. \\[0..2\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn cabac_init_idc(&self) -> u8 {
            let val = (self.0 >> 19usize) & 0x03;
            val as u8
        }
        #[doc = "H.264 CABAC initial IDC. \\[0..2\\]"]
        #[inline(always)]
        pub const fn set_cabac_init_idc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 19usize)) | (((val as u32) & 0x03) << 19usize);
        }
        #[doc = "H.264 Transform 8x8 enable. High Profile H.264. transform8x8Mode"]
        #[must_use]
        #[inline(always)]
        pub const fn transform8x8(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "H.264 Transform 8x8 enable. High Profile H.264. transform8x8Mode"]
        #[inline(always)]
        pub const fn set_transform8x8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "H.264 Disable quarter pixel MVs. disableQuarterPixelMv"]
        #[must_use]
        #[inline(always)]
        pub const fn disable_qpmv(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "H.264 Disable quarter pixel MVs. disableQuarterPixelMv"]
        #[inline(always)]
        pub const fn set_disable_qpmv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "H.264 Slice size. mbRowPerSlice (mb rows) \\[0..127\\]
0=one slice per picture"]
        #[must_use]
        #[inline(always)]
        pub const fn slice_size(&self) -> u8 {
            let val = (self.0 >> 23usize) & 0x7f;
            val as u8
        }
        #[doc = "H.264 Slice size. mbRowPerSlice (mb rows) \\[0..127\\]
0=one slice per picture"]
        #[inline(always)]
        pub const fn set_slice_size(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 23usize)) | (((val as u32) & 0x7f) << 23usize);
        }
        #[doc = "Deblocking filter mode. 0=enabled. 1=disabled (vp8=simple). 2=disabled on slice borders"]
        #[must_use]
        #[inline(always)]
        pub const fn deblocking(&self) -> u8 {
            let val = (self.0 >> 30usize) & 0x03;
            val as u8
        }
        #[doc = "Deblocking filter mode. 0=enabled. 1=disabled (vp8=simple). 2=disabled on slice borders"]
        #[inline(always)]
        pub const fn set_deblocking(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val as u32) & 0x03) << 30usize);
        }
    }
    impl Default for Swreg18 {
        #[inline(always)]
        fn default() -> Swreg18 {
            Swreg18(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg18 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg18")
                .field("ip_intra16_favor", &self.ip_intra16_favor())
                .field("stream_mode", &self.stream_mode())
                .field("inter4_restrict", &self.inter4_restrict())
                .field("cabac_enable", &self.cabac_enable())
                .field("cabac_init_idc", &self.cabac_init_idc())
                .field("transform8x8", &self.transform8x8())
                .field("disable_qpmv", &self.disable_qpmv())
                .field("slice_size", &self.slice_size())
                .field("deblocking", &self.deblocking())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg18 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg18 {{ ip_intra16_favor: {=u16:?}, stream_mode: {=bool:?}, inter4_restrict: {=bool:?}, cabac_enable: {=bool:?}, cabac_init_idc: {=u8:?}, transform8x8: {=bool:?}, disable_qpmv: {=bool:?}, slice_size: {=u8:?}, deblocking: {=u8:?} }}",
                self.ip_intra16_favor(),
                self.stream_mode(),
                self.inter4_restrict(),
                self.cabac_enable(),
                self.cabac_init_idc(),
                self.transform8x8(),
                self.disable_qpmv(),
                self.slice_size(),
                self.deblocking()
            )
        }
    }
    #[doc = "VENC encoder control register 5"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg19(pub u32);
    impl Swreg19 {
        #[doc = "Differential MV penalty for 1p ME. DMVPenalty1p"]
        #[must_use]
        #[inline(always)]
        pub const fn dmv_penalty1p(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Differential MV penalty for 1p ME. DMVPenalty1p"]
        #[inline(always)]
        pub const fn set_dmv_penalty1p(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Differential MV penalty for 4p ME. DMVPenalty4p"]
        #[must_use]
        #[inline(always)]
        pub const fn dmv_penalty4p(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Differential MV penalty for 4p ME. DMVPenalty4p"]
        #[inline(always)]
        pub const fn set_dmv_penalty4p(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "Differential MV penalty for 1/4p ME. DMVPenaltyQp"]
        #[must_use]
        #[inline(always)]
        pub const fn dmv_penalty_qp(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x03ff;
            val as u16
        }
        #[doc = "Differential MV penalty for 1/4p ME. DMVPenaltyQp"]
        #[inline(always)]
        pub const fn set_dmv_penalty_qp(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 20usize)) | (((val as u32) & 0x03ff) << 20usize);
        }
        #[doc = "Enable using more than 1 MV per macroblock."]
        #[must_use]
        #[inline(always)]
        pub const fn split_mv(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Enable using more than 1 MV per macroblock."]
        #[inline(always)]
        pub const fn set_split_mv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Swap order of chroma bytes in semiplanar input format."]
        #[must_use]
        #[inline(always)]
        pub const fn chroma_swap(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Swap order of chroma bytes in semiplanar input format."]
        #[inline(always)]
        pub const fn set_chroma_swap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Swreg19 {
        #[inline(always)]
        fn default() -> Swreg19 {
            Swreg19(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg19 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg19")
                .field("dmv_penalty1p", &self.dmv_penalty1p())
                .field("dmv_penalty4p", &self.dmv_penalty4p())
                .field("dmv_penalty_qp", &self.dmv_penalty_qp())
                .field("split_mv", &self.split_mv())
                .field("chroma_swap", &self.chroma_swap())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg19 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg19 {{ dmv_penalty1p: {=u16:?}, dmv_penalty4p: {=u16:?}, dmv_penalty_qp: {=u16:?}, split_mv: {=bool:?}, chroma_swap: {=bool:?} }}",
                self.dmv_penalty1p(),
                self.dmv_penalty4p(),
                self.dmv_penalty_qp(),
                self.split_mv(),
                self.chroma_swap()
            )
        }
    }
    #[doc = "VENC bus interface configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg2(pub u32);
    impl Swreg2 {
        #[doc = "Enable input swap 8-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn input_swap8(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable input swap 8-bits"]
        #[inline(always)]
        pub const fn set_input_swap8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Enable output stream swap 8-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn output_swap8(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Enable output stream swap 8-bits"]
        #[inline(always)]
        pub const fn set_output_swap8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Enable input swap 32-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn input_swap32(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Enable input swap 32-bits"]
        #[inline(always)]
        pub const fn set_input_swap32(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enable output stream swap 32-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn output_swap32(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Enable output stream swap 32-bits"]
        #[inline(always)]
        pub const fn set_output_swap32(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Enable clock gating"]
        #[must_use]
        #[inline(always)]
        pub const fn clock_gating(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Enable clock gating"]
        #[inline(always)]
        pub const fn set_clock_gating(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Enable burst data discard. 2 or 3 long reads are using BURST4"]
        #[must_use]
        #[inline(always)]
        pub const fn data_discard(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Enable burst data discard. 2 or 3 long reads are using BURST4"]
        #[inline(always)]
        pub const fn set_data_discard(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Burst incremental. 1=INCR burst allowed. 0=use SINGLE burst"]
        #[must_use]
        #[inline(always)]
        pub const fn burst_incr(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Burst incremental. 1=INCR burst allowed. 0=use SINGLE burst"]
        #[inline(always)]
        pub const fn set_burst_incr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Disable burst mode for AXI"]
        #[must_use]
        #[inline(always)]
        pub const fn burst_disable(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Disable burst mode for AXI"]
        #[inline(always)]
        pub const fn set_burst_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Burst length. 0=incremental. 4=max BURST4.8=max BURST8. 16=max BURST16"]
        #[must_use]
        #[inline(always)]
        pub const fn burst_length(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Burst length. 0=incremental. 4=max BURST4.8=max BURST8. 16=max BURST16"]
        #[inline(always)]
        pub const fn set_burst_length(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Enable input swap 16-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn input_swap16(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Enable input swap 16-bits"]
        #[inline(always)]
        pub const fn set_input_swap16(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Enable output stream swap 16-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn output_swap16(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Enable output stream swap 16-bits"]
        #[inline(always)]
        pub const fn set_output_swap16(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "AXI Read ID"]
        #[must_use]
        #[inline(always)]
        pub const fn axi_read_id(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "AXI Read ID"]
        #[inline(always)]
        pub const fn set_axi_read_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "AXI Write ID"]
        #[must_use]
        #[inline(always)]
        pub const fn axi_write_id(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "AXI Write ID"]
        #[inline(always)]
        pub const fn set_axi_write_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Swreg2 {
        #[inline(always)]
        fn default() -> Swreg2 {
            Swreg2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg2")
                .field("input_swap8", &self.input_swap8())
                .field("output_swap8", &self.output_swap8())
                .field("input_swap32", &self.input_swap32())
                .field("output_swap32", &self.output_swap32())
                .field("clock_gating", &self.clock_gating())
                .field("data_discard", &self.data_discard())
                .field("burst_incr", &self.burst_incr())
                .field("burst_disable", &self.burst_disable())
                .field("burst_length", &self.burst_length())
                .field("input_swap16", &self.input_swap16())
                .field("output_swap16", &self.output_swap16())
                .field("axi_read_id", &self.axi_read_id())
                .field("axi_write_id", &self.axi_write_id())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg2 {{ input_swap8: {=bool:?}, output_swap8: {=bool:?}, input_swap32: {=bool:?}, output_swap32: {=bool:?}, clock_gating: {=bool:?}, data_discard: {=bool:?}, burst_incr: {=bool:?}, burst_disable: {=bool:?}, burst_length: {=u8:?}, input_swap16: {=bool:?}, output_swap16: {=bool:?}, axi_read_id: {=u8:?}, axi_write_id: {=u8:?} }}",
                self.input_swap8(),
                self.output_swap8(),
                self.input_swap32(),
                self.output_swap32(),
                self.clock_gating(),
                self.data_discard(),
                self.burst_incr(),
                self.burst_disable(),
                self.burst_length(),
                self.input_swap16(),
                self.output_swap16(),
                self.axi_read_id(),
                self.axi_write_id()
            )
        }
    }
    #[doc = "VENC encoder control register 6"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg20(pub u32);
    impl Swreg20 {
        #[doc = "JPEG restart marker for first RST. incremented by HW for next RST"]
        #[must_use]
        #[inline(always)]
        pub const fn jpeg_rst(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "JPEG restart marker for first RST. incremented by HW for next RST"]
        #[inline(always)]
        pub const fn set_jpeg_rst(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Penalty for using 8x4 or 4x8 MV."]
        #[must_use]
        #[inline(always)]
        pub const fn split_penalty8x4(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Penalty for using 8x4 or 4x8 MV."]
        #[inline(always)]
        pub const fn set_split_penalty8x4(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Penalty for using 8x8 MV."]
        #[must_use]
        #[inline(always)]
        pub const fn split_penalty8x8(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x03ff;
            val as u16
        }
        #[doc = "Penalty for using 8x8 MV."]
        #[inline(always)]
        pub const fn set_split_penalty8x8(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 10usize)) | (((val as u32) & 0x03ff) << 10usize);
        }
        #[doc = "JPEG restart marker interval when slices are disabled (mb rows) \\[0..255\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn jpeg_rst_int(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "JPEG restart marker interval when slices are disabled (mb rows) \\[0..255\\]"]
        #[inline(always)]
        pub const fn set_jpeg_rst_int(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Penalty for using 16x8 or 8x16 MV."]
        #[must_use]
        #[inline(always)]
        pub const fn split_penalty16x8(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x03ff;
            val as u16
        }
        #[doc = "Penalty for using 16x8 or 8x16 MV."]
        #[inline(always)]
        pub const fn set_split_penalty16x8(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 20usize)) | (((val as u32) & 0x03ff) << 20usize);
        }
        #[doc = "JPEG slice enable. 0=picture ends with EOI. 1=slice ends with RST"]
        #[must_use]
        #[inline(always)]
        pub const fn jpeg_slice(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "JPEG slice enable. 0=picture ends with EOI. 1=slice ends with RST"]
        #[inline(always)]
        pub const fn set_jpeg_slice(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "JPEG mode. 0=4:2:0 (4lum+2chr blocks/MCU). 1=4:2:2 (2lum+2chr blocks/MCU)"]
        #[must_use]
        #[inline(always)]
        pub const fn jpeg_mode(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "JPEG mode. 0=4:2:0 (4lum+2chr blocks/MCU). 1=4:2:2 (2lum+2chr blocks/MCU)"]
        #[inline(always)]
        pub const fn set_jpeg_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
    }
    impl Default for Swreg20 {
        #[inline(always)]
        fn default() -> Swreg20 {
            Swreg20(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg20 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg20")
                .field("jpeg_rst", &self.jpeg_rst())
                .field("split_penalty8x4", &self.split_penalty8x4())
                .field("split_penalty8x8", &self.split_penalty8x8())
                .field("jpeg_rst_int", &self.jpeg_rst_int())
                .field("split_penalty16x8", &self.split_penalty16x8())
                .field("jpeg_slice", &self.jpeg_slice())
                .field("jpeg_mode", &self.jpeg_mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg20 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg20 {{ jpeg_rst: {=u16:?}, split_penalty8x4: {=u16:?}, split_penalty8x8: {=u16:?}, jpeg_rst_int: {=u8:?}, split_penalty16x8: {=u16:?}, jpeg_slice: {=bool:?}, jpeg_mode: {=bool:?} }}",
                self.jpeg_rst(),
                self.split_penalty8x4(),
                self.split_penalty8x8(),
                self.jpeg_rst_int(),
                self.split_penalty16x8(),
                self.jpeg_slice(),
                self.jpeg_mode()
            )
        }
    }
    #[doc = "VENC encoder control register 7"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg21(pub u32);
    impl Swreg21 {
        #[doc = "Inter MB mode favor in intra/inter selection"]
        #[must_use]
        #[inline(always)]
        pub const fn inter_favor(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Inter MB mode favor in intra/inter selection"]
        #[inline(always)]
        pub const fn set_inter_favor(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "H.264 amount of completed slices."]
        #[must_use]
        #[inline(always)]
        pub const fn num_slices_ready(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "H.264 amount of completed slices."]
        #[inline(always)]
        pub const fn set_num_slices_ready(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "H.264 SKIP macroblock mode / VP8 zero/nearest/near mode penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn skip_penalty(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "H.264 SKIP macroblock mode / VP8 zero/nearest/near mode penalty"]
        #[inline(always)]
        pub const fn set_skip_penalty(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Swreg21 {
        #[inline(always)]
        fn default() -> Swreg21 {
            Swreg21(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg21 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg21")
                .field("inter_favor", &self.inter_favor())
                .field("num_slices_ready", &self.num_slices_ready())
                .field("skip_penalty", &self.skip_penalty())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg21 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg21 {{ inter_favor: {=u16:?}, num_slices_ready: {=u8:?}, skip_penalty: {=u8:?} }}",
                self.inter_favor(),
                self.num_slices_ready(),
                self.skip_penalty()
            )
        }
    }
    #[doc = "VENC scaling control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg232(pub u32);
    impl Swreg232 {
        #[doc = "Scaling ratio for width of down-scaled image. Fixed point integer 1.16."]
        #[must_use]
        #[inline(always)]
        pub const fn scaled_out_width_ratio(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0001_ffff;
            val as u32
        }
        #[doc = "Scaling ratio for width of down-scaled image. Fixed point integer 1.16."]
        #[inline(always)]
        pub const fn set_scaled_out_width_ratio(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0001_ffff << 0usize)) | (((val as u32) & 0x0001_ffff) << 0usize);
        }
        #[doc = "Scaling width of down-scaled image. ScaledWidth. \\[96..4076\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn scaled_out_width(&self) -> u16 {
            let val = (self.0 >> 17usize) & 0x0fff;
            val as u16
        }
        #[doc = "Scaling width of down-scaled image. ScaledWidth. \\[96..4076\\]"]
        #[inline(always)]
        pub const fn set_scaled_out_width(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 17usize)) | (((val as u32) & 0x0fff) << 17usize);
        }
        #[doc = "Scaling mode. ScalingMode. 0=disabled. 1=scaling only. 2=scale+encode"]
        #[must_use]
        #[inline(always)]
        pub const fn scale_mode(&self) -> u8 {
            let val = (self.0 >> 30usize) & 0x03;
            val as u8
        }
        #[doc = "Scaling mode. ScalingMode. 0=disabled. 1=scaling only. 2=scale+encode"]
        #[inline(always)]
        pub const fn set_scale_mode(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val as u32) & 0x03) << 30usize);
        }
    }
    impl Default for Swreg232 {
        #[inline(always)]
        fn default() -> Swreg232 {
            Swreg232(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg232 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg232")
                .field("scaled_out_width_ratio", &self.scaled_out_width_ratio())
                .field("scaled_out_width", &self.scaled_out_width())
                .field("scale_mode", &self.scale_mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg232 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg232 {{ scaled_out_width_ratio: {=u32:?}, scaled_out_width: {=u16:?}, scale_mode: {=u8:?} }}",
                self.scaled_out_width_ratio(),
                self.scaled_out_width(),
                self.scale_mode()
            )
        }
    }
    #[doc = "VENC scaling control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg233(pub u32);
    impl Swreg233 {
        #[doc = "Scaling ratio for height of down-scaled image. Fixed point integer 1.16."]
        #[must_use]
        #[inline(always)]
        pub const fn scaled_out_height_ratio(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0001_ffff;
            val as u32
        }
        #[doc = "Scaling ratio for height of down-scaled image. Fixed point integer 1.16."]
        #[inline(always)]
        pub const fn set_scaled_out_height_ratio(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0001_ffff << 0usize)) | (((val as u32) & 0x0001_ffff) << 0usize);
        }
        #[doc = "Scaling width of down-scaled image. ScaledHeight. \\[2..4078\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn scaled_out_height(&self) -> u16 {
            let val = (self.0 >> 17usize) & 0x0fff;
            val as u16
        }
        #[doc = "Scaling width of down-scaled image. ScaledHeight. \\[2..4078\\]"]
        #[inline(always)]
        pub const fn set_scaled_out_height(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 17usize)) | (((val as u32) & 0x0fff) << 17usize);
        }
    }
    impl Default for Swreg233 {
        #[inline(always)]
        fn default() -> Swreg233 {
            Swreg233(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg233 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg233")
                .field("scaled_out_height_ratio", &self.scaled_out_height_ratio())
                .field("scaled_out_height", &self.scaled_out_height())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg233 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg233 {{ scaled_out_height_ratio: {=u32:?}, scaled_out_height: {=u16:?} }}",
                self.scaled_out_height_ratio(),
                self.scaled_out_height()
            )
        }
    }
    #[doc = "VENC MAD 2 control and output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg237(pub u32);
    impl Swreg237 {
        #[doc = "Macroblock count with MAD value under threshold output"]
        #[must_use]
        #[inline(always)]
        pub const fn mad_count2(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Macroblock count with MAD value under threshold output"]
        #[inline(always)]
        pub const fn set_mad_count2(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "MAD based QP adjustment. madQpChange \\[-127..127\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn mad_qp_delta2(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "MAD based QP adjustment. madQpChange \\[-127..127\\]"]
        #[inline(always)]
        pub const fn set_mad_qp_delta2(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "MAD threshold div256. MadThreshold2 < MadThreshold"]
        #[must_use]
        #[inline(always)]
        pub const fn mad_threshold2(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x3f;
            val as u8
        }
        #[doc = "MAD threshold div256. MadThreshold2 < MadThreshold"]
        #[inline(always)]
        pub const fn set_mad_threshold2(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 24usize)) | (((val as u32) & 0x3f) << 24usize);
        }
    }
    impl Default for Swreg237 {
        #[inline(always)]
        fn default() -> Swreg237 {
            Swreg237(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg237 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg237")
                .field("mad_count2", &self.mad_count2())
                .field("mad_qp_delta2", &self.mad_qp_delta2())
                .field("mad_threshold2", &self.mad_threshold2())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg237 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg237 {{ mad_count2: {=u16:?}, mad_qp_delta2: {=u8:?}, mad_threshold2: {=u8:?} }}",
                self.mad_count2(),
                self.mad_qp_delta2(),
                self.mad_threshold2()
            )
        }
    }
    #[doc = "VENC MAD 3 control and output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg238(pub u32);
    impl Swreg238 {
        #[doc = "Macroblock count with MAD value under threshold output"]
        #[must_use]
        #[inline(always)]
        pub const fn mad_count3(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Macroblock count with MAD value under threshold output"]
        #[inline(always)]
        pub const fn set_mad_count3(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "MAD based QP adjustment. madQpChange \\[-127..127\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn mad_qp_delta3(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "MAD based QP adjustment. madQpChange \\[-127..127\\]"]
        #[inline(always)]
        pub const fn set_mad_qp_delta3(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "MAD threshold div256. MadThreshold3 < MadThreshold2"]
        #[must_use]
        #[inline(always)]
        pub const fn mad_threshold3(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x3f;
            val as u8
        }
        #[doc = "MAD threshold div256. MadThreshold3 < MadThreshold2"]
        #[inline(always)]
        pub const fn set_mad_threshold3(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 24usize)) | (((val as u32) & 0x3f) << 24usize);
        }
    }
    impl Default for Swreg238 {
        #[inline(always)]
        fn default() -> Swreg238 {
            Swreg238(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg238 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg238")
                .field("mad_count3", &self.mad_count3())
                .field("mad_qp_delta3", &self.mad_qp_delta3())
                .field("mad_threshold3", &self.mad_threshold3())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg238 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg238 {{ mad_count3: {=u16:?}, mad_qp_delta3: {=u8:?}, mad_threshold3: {=u8:?} }}",
                self.mad_count3(),
                self.mad_qp_delta3(),
                self.mad_threshold3()
            )
        }
    }
    #[doc = "VENC encoder control register 8"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg25(pub u32);
    impl Swreg25 {
        #[doc = "QP Sum div2 output"]
        #[must_use]
        #[inline(always)]
        pub const fn qp_sum(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x003f_ffff;
            val as u32
        }
        #[doc = "QP Sum div2 output"]
        #[inline(always)]
        pub const fn set_qp_sum(&mut self, val: u32) {
            self.0 = (self.0 & !(0x003f_ffff << 0usize)) | (((val as u32) & 0x003f_ffff) << 0usize);
        }
        #[doc = "MAD threshold div256"]
        #[must_use]
        #[inline(always)]
        pub const fn mad_threshold(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x3f;
            val as u8
        }
        #[doc = "MAD threshold div256"]
        #[inline(always)]
        pub const fn set_mad_threshold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 22usize)) | (((val as u32) & 0x3f) << 22usize);
        }
        #[doc = "MAD based QP adjustment. madQpChange \\[-8..7\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn mad_qp_delta(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x0f;
            val as u8
        }
        #[doc = "MAD based QP adjustment. madQpChange \\[-8..7\\]"]
        #[inline(always)]
        pub const fn set_mad_qp_delta(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 28usize)) | (((val as u32) & 0x0f) << 28usize);
        }
    }
    impl Default for Swreg25 {
        #[inline(always)]
        fn default() -> Swreg25 {
            Swreg25(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg25 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg25")
                .field("qp_sum", &self.qp_sum())
                .field("mad_threshold", &self.mad_threshold())
                .field("mad_qp_delta", &self.mad_qp_delta())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg25 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg25 {{ qp_sum: {=u32:?}, mad_threshold: {=u8:?}, mad_qp_delta: {=u8:?} }}",
                self.qp_sum(),
                self.mad_threshold(),
                self.mad_qp_delta()
            )
        }
    }
    #[doc = "VENC encoder control register 9"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg27(pub u32);
    impl Swreg27 {
        #[doc = "H.264 Checkpoint distance (mb) 0=disabled \\[0..8191\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn cp_dist(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x1fff;
            val as u16
        }
        #[doc = "H.264 Checkpoint distance (mb) 0=disabled \\[0..8191\\]"]
        #[inline(always)]
        pub const fn set_cp_dist(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 0usize)) | (((val as u32) & 0x1fff) << 0usize);
        }
        #[doc = "H.264 Minimum QP. qpMin \\[0..51\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn min_qp(&self) -> u8 {
            let val = (self.0 >> 14usize) & 0x3f;
            val as u8
        }
        #[doc = "H.264 Minimum QP. qpMin \\[0..51\\]"]
        #[inline(always)]
        pub const fn set_min_qp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 14usize)) | (((val as u32) & 0x3f) << 14usize);
        }
        #[doc = "H.264 Maximum QP. qpMax \\[0..51\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn max_qp(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x3f;
            val as u8
        }
        #[doc = "H.264 Maximum QP. qpMax \\[0..51\\]"]
        #[inline(always)]
        pub const fn set_max_qp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 20usize)) | (((val as u32) & 0x3f) << 20usize);
        }
        #[doc = "H.264 Initial QP. qpLum \\[0..51\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn qp(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x3f;
            val as u8
        }
        #[doc = "H.264 Initial QP. qpLum \\[0..51\\]"]
        #[inline(always)]
        pub const fn set_qp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 26usize)) | (((val as u32) & 0x3f) << 26usize);
        }
    }
    impl Default for Swreg27 {
        #[inline(always)]
        fn default() -> Swreg27 {
            Swreg27(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg27 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg27")
                .field("cp_dist", &self.cp_dist())
                .field("min_qp", &self.min_qp())
                .field("max_qp", &self.max_qp())
                .field("qp", &self.qp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg27 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg27 {{ cp_dist: {=u16:?}, min_qp: {=u8:?}, max_qp: {=u8:?}, qp: {=u8:?} }}",
                self.cp_dist(),
                self.min_qp(),
                self.max_qp(),
                self.qp()
            )
        }
    }
    #[doc = "VENC Mb boost register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg294(pub u32);
    impl Swreg294 {
        #[doc = "Mb boost qp"]
        #[must_use]
        #[inline(always)]
        pub const fn boost_qp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Mb boost qp"]
        #[inline(always)]
        pub const fn set_boost_qp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Mb boost variance1"]
        #[must_use]
        #[inline(always)]
        pub const fn boost_var1(&self) -> u16 {
            let val = (self.0 >> 6usize) & 0x1fff;
            val as u16
        }
        #[doc = "Mb boost variance1"]
        #[inline(always)]
        pub const fn set_boost_var1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 6usize)) | (((val as u32) & 0x1fff) << 6usize);
        }
        #[doc = "Mb boost variance2"]
        #[must_use]
        #[inline(always)]
        pub const fn boost_var2(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x1fff;
            val as u16
        }
        #[doc = "Mb boost variance2"]
        #[inline(always)]
        pub const fn set_boost_var2(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 19usize)) | (((val as u32) & 0x1fff) << 19usize);
        }
    }
    impl Default for Swreg294 {
        #[inline(always)]
        fn default() -> Swreg294 {
            Swreg294(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg294 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg294")
                .field("boost_qp", &self.boost_qp())
                .field("boost_var1", &self.boost_var1())
                .field("boost_var2", &self.boost_var2())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg294 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg294 {{ boost_qp: {=u8:?}, boost_var1: {=u16:?}, boost_var2: {=u16:?} }}",
                self.boost_qp(),
                self.boost_var1(),
                self.boost_var2()
            )
        }
    }
    #[doc = "VENC variance control, Pskop conding mode register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg295(pub u32);
    impl Swreg295 {
        #[doc = "Variance limit"]
        #[must_use]
        #[inline(always)]
        pub const fn var_limit(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Variance limit"]
        #[inline(always)]
        pub const fn set_var_limit(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Variance interFavor"]
        #[must_use]
        #[inline(always)]
        pub const fn var_inter_favor(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Variance interFavor"]
        #[inline(always)]
        pub const fn set_var_inter_favor(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Variance multiplier"]
        #[must_use]
        #[inline(always)]
        pub const fn var_multiplier(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x1f;
            val as u8
        }
        #[doc = "Variance multiplier"]
        #[inline(always)]
        pub const fn set_var_multiplier(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
        }
        #[doc = "Variance add"]
        #[must_use]
        #[inline(always)]
        pub const fn var_add(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x07;
            val as u8
        }
        #[doc = "Variance add"]
        #[inline(always)]
        pub const fn set_var_add(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 13usize)) | (((val as u32) & 0x07) << 13usize);
        }
        #[doc = "Pskip coding mode"]
        #[must_use]
        #[inline(always)]
        pub const fn pskip_mode(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Pskip coding mode"]
        #[inline(always)]
        pub const fn set_pskip_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Swreg295 {
        #[inline(always)]
        fn default() -> Swreg295 {
            Swreg295(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg295 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg295")
                .field("var_limit", &self.var_limit())
                .field("var_inter_favor", &self.var_inter_favor())
                .field("var_multiplier", &self.var_multiplier())
                .field("var_add", &self.var_add())
                .field("pskip_mode", &self.pskip_mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg295 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg295 {{ var_limit: {=u8:?}, var_inter_favor: {=u8:?}, var_multiplier: {=u8:?}, var_add: {=u8:?}, pskip_mode: {=bool:?} }}",
                self.var_limit(),
                self.var_inter_favor(),
                self.var_multiplier(),
                self.var_add(),
                self.pskip_mode()
            )
        }
    }
    #[doc = "VENC synthesis configuration register encoder 1 read only register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg296(pub u32);
    impl Swreg296 {
        #[doc = "HW Input Loopback Support. not support now"]
        #[must_use]
        #[inline(always)]
        pub const fn hw_input_loopback_support(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "HW Input Loopback Support. not support now"]
        #[inline(always)]
        pub const fn set_hw_input_loopback_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "HW IRQ is clear in write-one way."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_write_one_clr_irq_support(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "HW IRQ is clear in write-one way."]
        #[inline(always)]
        pub const fn set_hw_write_one_clr_irq_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "HW AXI Read ID for Input Support."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_axi_id_in_support(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "HW AXI Read ID for Input Support."]
        #[inline(always)]
        pub const fn set_hw_axi_id_in_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "HW SVCT Support."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_svct_support(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "HW SVCT Support."]
        #[inline(always)]
        pub const fn set_hw_svct_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "HW Low Latency Control."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_instant_support(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "HW Low Latency Control."]
        #[inline(always)]
        pub const fn set_hw_instant_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "HW Enhancement for Quality."]
        #[must_use]
        #[inline(always)]
        pub const fn hwq_enhance_support(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "HW Enhancement for Quality."]
        #[inline(always)]
        pub const fn set_hwq_enhance_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "HW Reference Compression Support for Luma and Chroma."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_rfc_support(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x03;
            val as u8
        }
        #[doc = "HW Reference Compression Support for Luma and Chroma."]
        #[inline(always)]
        pub const fn set_hw_rfc_support(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val as u32) & 0x03) << 28usize);
        }
        #[doc = "HW Denoise Support."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_dnf_support(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "HW Denoise Support."]
        #[inline(always)]
        pub const fn set_hw_dnf_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "HW Address bit width. 0=32 bits. 1=64 bits."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_address64_bits(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "HW Address bit width. 0=32 bits. 1=64 bits."]
        #[inline(always)]
        pub const fn set_hw_address64_bits(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Swreg296 {
        #[inline(always)]
        fn default() -> Swreg296 {
            Swreg296(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg296 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg296")
                .field("hw_input_loopback_support", &self.hw_input_loopback_support())
                .field("hw_write_one_clr_irq_support", &self.hw_write_one_clr_irq_support())
                .field("hw_axi_id_in_support", &self.hw_axi_id_in_support())
                .field("hw_svct_support", &self.hw_svct_support())
                .field("hw_instant_support", &self.hw_instant_support())
                .field("hwq_enhance_support", &self.hwq_enhance_support())
                .field("hw_rfc_support", &self.hw_rfc_support())
                .field("hw_dnf_support", &self.hw_dnf_support())
                .field("hw_address64_bits", &self.hw_address64_bits())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg296 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg296 {{ hw_input_loopback_support: {=bool:?}, hw_write_one_clr_irq_support: {=bool:?}, hw_axi_id_in_support: {=bool:?}, hw_svct_support: {=bool:?}, hw_instant_support: {=bool:?}, hwq_enhance_support: {=bool:?}, hw_rfc_support: {=u8:?}, hw_dnf_support: {=bool:?}, hw_address64_bits: {=bool:?} }}",
                self.hw_input_loopback_support(),
                self.hw_write_one_clr_irq_support(),
                self.hw_axi_id_in_support(),
                self.hw_svct_support(),
                self.hw_instant_support(),
                self.hwq_enhance_support(),
                self.hw_rfc_support(),
                self.hw_dnf_support(),
                self.hw_address64_bits()
            )
        }
    }
    #[doc = "VENC MBRC control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg297(pub u32);
    impl Swreg297 {
        #[doc = "Segment 4: Intra 16x16 mode 1 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn mb_rc_slice_qp_offset(&self) -> u8 {
            let val = (self.0 >> 17usize) & 0x3f;
            val as u8
        }
        #[doc = "Segment 4: Intra 16x16 mode 1 penalty"]
        #[inline(always)]
        pub const fn set_mb_rc_slice_qp_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 17usize)) | (((val as u32) & 0x3f) << 17usize);
        }
        #[doc = "Segment 4: Intra 16x16 mode 2 penalty"]
        #[must_use]
        #[inline(always)]
        pub const fn mbrc_qp_delta_range(&self) -> u8 {
            let val = (self.0 >> 23usize) & 0x0f;
            val as u8
        }
        #[doc = "Segment 4: Intra 16x16 mode 2 penalty"]
        #[inline(always)]
        pub const fn set_mbrc_qp_delta_range(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 23usize)) | (((val as u32) & 0x0f) << 23usize);
        }
    }
    impl Default for Swreg297 {
        #[inline(always)]
        fn default() -> Swreg297 {
            Swreg297(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg297 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg297")
                .field("mb_rc_slice_qp_offset", &self.mb_rc_slice_qp_offset())
                .field("mbrc_qp_delta_range", &self.mbrc_qp_delta_range())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg297 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg297 {{ mb_rc_slice_qp_offset: {=u8:?}, mbrc_qp_delta_range: {=u8:?} }}",
                self.mb_rc_slice_qp_offset(),
                self.mbrc_qp_delta_range()
            )
        }
    }
    #[doc = "VENC device configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg3(pub u32);
    impl Swreg3 {
        #[doc = "Enable MB bus timing info output."]
        #[must_use]
        #[inline(always)]
        pub const fn test_irq(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable MB bus timing info output."]
        #[inline(always)]
        pub const fn set_test_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Disable dual channel AXI. 0=use two channels. 1=use single channel."]
        #[must_use]
        #[inline(always)]
        pub const fn axi_dual_ch(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Disable dual channel AXI. 0=use two channels. 1=use single channel."]
        #[inline(always)]
        pub const fn set_axi_dual_ch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Chunk size for input picture read 0=4 MBs. 1=1 MB"]
        #[must_use]
        #[inline(always)]
        pub const fn input_read_chunk(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Chunk size for input picture read 0=4 MBs. 1=1 MB"]
        #[inline(always)]
        pub const fn set_input_read_chunk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Enable output MV (MB info) swap for 32-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn mv_output_swap32(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Enable output MV (MB info) swap for 32-bits"]
        #[inline(always)]
        pub const fn set_mv_output_swap32(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Enable output MV (MB info) swap for 16-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn mv_output_swap16(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Enable output MV (MB info) swap for 16-bits"]
        #[inline(always)]
        pub const fn set_mv_output_swap16(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Enable output MV (MB info) swap for 8-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn mv_output_swap8(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Enable output MV (MB info) swap for 8-bits"]
        #[inline(always)]
        pub const fn set_mv_output_swap8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Enable output scaled image swap for 32-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn scale_output_swap32(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Enable output scaled image swap for 32-bits"]
        #[inline(always)]
        pub const fn set_scale_output_swap32(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Enable output scaled image swap for 16-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn scale_output_swap16(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Enable output scaled image swap for 16-bits"]
        #[inline(always)]
        pub const fn set_scale_output_swap16(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Enable output scaled image swap for 8-bits"]
        #[must_use]
        #[inline(always)]
        pub const fn scale_output_swap8(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Enable output scaled image swap for 8-bits"]
        #[inline(always)]
        pub const fn set_scale_output_swap8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
    }
    impl Default for Swreg3 {
        #[inline(always)]
        fn default() -> Swreg3 {
            Swreg3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg3")
                .field("test_irq", &self.test_irq())
                .field("axi_dual_ch", &self.axi_dual_ch())
                .field("input_read_chunk", &self.input_read_chunk())
                .field("mv_output_swap32", &self.mv_output_swap32())
                .field("mv_output_swap16", &self.mv_output_swap16())
                .field("mv_output_swap8", &self.mv_output_swap8())
                .field("scale_output_swap32", &self.scale_output_swap32())
                .field("scale_output_swap16", &self.scale_output_swap16())
                .field("scale_output_swap8", &self.scale_output_swap8())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg3 {{ test_irq: {=bool:?}, axi_dual_ch: {=bool:?}, input_read_chunk: {=bool:?}, mv_output_swap32: {=bool:?}, mv_output_swap16: {=bool:?}, mv_output_swap8: {=bool:?}, scale_output_swap32: {=bool:?}, scale_output_swap16: {=bool:?}, scale_output_swap8: {=bool:?} }}",
                self.test_irq(),
                self.axi_dual_ch(),
                self.input_read_chunk(),
                self.mv_output_swap32(),
                self.mv_output_swap16(),
                self.mv_output_swap8(),
                self.scale_output_swap32(),
                self.scale_output_swap16(),
                self.scale_output_swap8()
            )
        }
    }
    #[doc = "VENC encoder control register 15"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg33(pub u32);
    impl Swreg33 {
        #[doc = "H264 mvRefIdx for first reference frame. 0=ipf. 1=ltr."]
        #[must_use]
        #[inline(always)]
        pub const fn h264_mv_ref_idx(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x03;
            val as u8
        }
        #[doc = "H264 mvRefIdx for first reference frame. 0=ipf. 1=ltr."]
        #[inline(always)]
        pub const fn set_h264_mv_ref_idx(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 26usize)) | (((val as u32) & 0x03) << 26usize);
        }
    }
    impl Default for Swreg33 {
        #[inline(always)]
        fn default() -> Swreg33 {
            Swreg33(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg33 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg33")
                .field("h264_mv_ref_idx", &self.h264_mv_ref_idx())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg33 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Swreg33 {{ h264_mv_ref_idx: {=u8:?} }}", self.h264_mv_ref_idx())
        }
    }
    #[doc = "VENC encoder control register 16"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg34(pub u32);
    impl Swreg34 {
        #[doc = "H264 flag to mark current pic as long term ref"]
        #[must_use]
        #[inline(always)]
        pub const fn h264_mark_current_long_term(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "H264 flag to mark current pic as long term ref"]
        #[inline(always)]
        pub const fn set_h264_mark_current_long_term(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "H264 enable for second reference frame."]
        #[must_use]
        #[inline(always)]
        pub const fn h264_ref2_enable(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "H264 enable for second reference frame."]
        #[inline(always)]
        pub const fn set_h264_ref2_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Enable for segmentation, the segment map is at BASE_VP8_SEGMENT_MAP. Used for H.264 too."]
        #[must_use]
        #[inline(always)]
        pub const fn vp8_segment_enable(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Enable for segmentation, the segment map is at BASE_VP8_SEGMENT_MAP. Used for H.264 too."]
        #[inline(always)]
        pub const fn set_vp8_segment_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Enable for segment map update. Map is different from previous frame and is written in stream. Used for H.264 too."]
        #[must_use]
        #[inline(always)]
        pub const fn vp8_segment_map_update(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Enable for segment map update. Map is different from previous frame and is written in stream. Used for H.264 too."]
        #[inline(always)]
        pub const fn set_vp8_segment_map_update(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Swreg34 {
        #[inline(always)]
        fn default() -> Swreg34 {
            Swreg34(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg34 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg34")
                .field("h264_mark_current_long_term", &self.h264_mark_current_long_term())
                .field("h264_ref2_enable", &self.h264_ref2_enable())
                .field("vp8_segment_enable", &self.vp8_segment_enable())
                .field("vp8_segment_map_update", &self.vp8_segment_map_update())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg34 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg34 {{ h264_mark_current_long_term: {=bool:?}, h264_ref2_enable: {=bool:?}, vp8_segment_enable: {=bool:?}, vp8_segment_map_update: {=bool:?} }}",
                self.h264_mark_current_long_term(),
                self.h264_ref2_enable(),
                self.vp8_segment_enable(),
                self.vp8_segment_map_update()
            )
        }
    }
    #[doc = "VENC H.264 checkpoint delta QP 1-8/encoder control register 18"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg36(pub u32);
    impl Swreg36 {
        #[doc = "H264 Penalty value for second reference frame zero-mv \\[0..255\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn h264_long_term_penalty(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "H264 Penalty value for second reference frame zero-mv \\[0..255\\]"]
        #[inline(always)]
        pub const fn set_h264_long_term_penalty(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Swreg36 {
        #[inline(always)]
        fn default() -> Swreg36 {
            Swreg36(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg36 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg36")
                .field("h264_long_term_penalty", &self.h264_long_term_penalty())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg36 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg36 {{ h264_long_term_penalty: {=u8:?} }}",
                self.h264_long_term_penalty()
            )
        }
    }
    #[doc = "VENC encoder control register 19, stream start offset"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg37(pub u32);
    impl Swreg37 {
        #[doc = "RLC codeword count div4 output. max 255*255*384/4"]
        #[must_use]
        #[inline(always)]
        pub const fn rlc_sum(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x007f_ffff;
            val as u32
        }
        #[doc = "RLC codeword count div4 output. max 255*255*384/4"]
        #[inline(always)]
        pub const fn set_rlc_sum(&mut self, val: u32) {
            self.0 = (self.0 & !(0x007f_ffff << 0usize)) | (((val as u32) & 0x007f_ffff) << 0usize);
        }
        #[doc = "Stream start offset = amount of StrmHdrRem (bits) \\[0..63\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn start_offset(&self) -> u8 {
            let val = (self.0 >> 23usize) & 0x3f;
            val as u8
        }
        #[doc = "Stream start offset = amount of StrmHdrRem (bits) \\[0..63\\]"]
        #[inline(always)]
        pub const fn set_start_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 23usize)) | (((val as u32) & 0x3f) << 23usize);
        }
        #[doc = "Mode for VP8 interpolation filter. 0=bicubic. 1=bilinear."]
        #[must_use]
        #[inline(always)]
        pub const fn ipol_filter_mode(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Mode for VP8 interpolation filter. 0=bicubic. 1=bilinear."]
        #[inline(always)]
        pub const fn set_ipol_filter_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Swreg37 {
        #[inline(always)]
        fn default() -> Swreg37 {
            Swreg37(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg37 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg37")
                .field("rlc_sum", &self.rlc_sum())
                .field("start_offset", &self.start_offset())
                .field("ipol_filter_mode", &self.ipol_filter_mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg37 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg37 {{ rlc_sum: {=u32:?}, start_offset: {=u8:?}, ipol_filter_mode: {=bool:?} }}",
                self.rlc_sum(),
                self.start_offset(),
                self.ipol_filter_mode()
            )
        }
    }
    #[doc = "VENC macroblock count output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg38(pub u32);
    impl Swreg38 {
        #[doc = "MB count output. max 255*255"]
        #[must_use]
        #[inline(always)]
        pub const fn mb_count(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "MB count output. max 255*255"]
        #[inline(always)]
        pub const fn set_mb_count(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Macroblock count with MAD value under threshold output"]
        #[must_use]
        #[inline(always)]
        pub const fn mad_count(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Macroblock count with MAD value under threshold output"]
        #[inline(always)]
        pub const fn set_mad_count(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Swreg38 {
        #[inline(always)]
        fn default() -> Swreg38 {
            Swreg38(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg38 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg38")
                .field("mb_count", &self.mb_count())
                .field("mad_count", &self.mad_count())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg38 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg38 {{ mb_count: {=u16:?}, mad_count: {=u16:?} }}",
                self.mb_count(),
                self.mad_count()
            )
        }
    }
    #[doc = "VENC stabilization mode control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg40(pub u32);
    impl Swreg40 {
        #[doc = "Stabilization minimum value output. max 253*253*255"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_minimum(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization minimum value output. max 253*253*255"]
        #[inline(always)]
        pub const fn set_stab_minimum(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
        #[doc = "Stabilization mode. 0=disabled. 1=stab only. 2=stab+encode"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_mode(&self) -> u8 {
            let val = (self.0 >> 30usize) & 0x03;
            val as u8
        }
        #[doc = "Stabilization mode. 0=disabled. 1=stab only. 2=stab+encode"]
        #[inline(always)]
        pub const fn set_stab_mode(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val as u32) & 0x03) << 30usize);
        }
    }
    impl Default for Swreg40 {
        #[inline(always)]
        fn default() -> Swreg40 {
            Swreg40(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg40 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg40")
                .field("stab_minimum", &self.stab_minimum())
                .field("stab_mode", &self.stab_mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg40 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg40 {{ stab_minimum: {=u32:?}, stab_mode: {=u8:?} }}",
                self.stab_minimum(),
                self.stab_mode()
            )
        }
    }
    #[doc = "VENC MBRC control, QP, offset, enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg410(pub u32);
    impl Swreg410 {
        #[doc = "MB RC Enable 0 = disable 1 = enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mbrc_enable(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "MB RC Enable 0 = disable 1 = enable"]
        #[inline(always)]
        pub const fn set_mbrc_enable(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "offset of MB complexity"]
        #[must_use]
        #[inline(always)]
        pub const fn mb_complexity_offset(&self) -> u8 {
            let val = (self.0 >> 7usize) & 0x1f;
            val as u8
        }
        #[doc = "offset of MB complexity"]
        #[inline(always)]
        pub const fn set_mb_complexity_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 7usize)) | (((val as u32) & 0x1f) << 7usize);
        }
        #[doc = "fractional part of frame qp. .16 format"]
        #[must_use]
        #[inline(always)]
        pub const fn mbrc_qp_frac(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "fractional part of frame qp. .16 format"]
        #[inline(always)]
        pub const fn set_mbrc_qp_frac(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Swreg410 {
        #[inline(always)]
        fn default() -> Swreg410 {
            Swreg410(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg410 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg410")
                .field("mbrc_enable", &self.mbrc_enable())
                .field("mb_complexity_offset", &self.mb_complexity_offset())
                .field("mbrc_qp_frac", &self.mbrc_qp_frac())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg410 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg410 {{ mbrc_enable: {=u8:?}, mb_complexity_offset: {=u8:?}, mbrc_qp_frac: {=u16:?} }}",
                self.mbrc_enable(),
                self.mb_complexity_offset(),
                self.mbrc_qp_frac()
            )
        }
    }
    #[doc = "VENC gain of MB QP delta. 8.8 format register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg411(pub u32);
    impl Swreg411 {
        #[doc = "gain of MB qp delta. 8.8 format"]
        #[must_use]
        #[inline(always)]
        pub const fn mb_qp_delta_gain(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "gain of MB qp delta. 8.8 format"]
        #[inline(always)]
        pub const fn set_mb_qp_delta_gain(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Swreg411 {
        #[inline(always)]
        fn default() -> Swreg411 {
            Swreg411(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg411 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg411")
                .field("mb_qp_delta_gain", &self.mb_qp_delta_gain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg411 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Swreg411 {{ mb_qp_delta_gain: {=u16:?} }}", self.mb_qp_delta_gain())
        }
    }
    #[doc = "VENC reference compression control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg413(pub u32);
    impl Swreg413 {
        #[doc = "Reference Frame Luma Compression. 0=OFF. 1=ON"]
        #[must_use]
        #[inline(always)]
        pub const fn ref_lum_compress(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Reference Frame Luma Compression. 0=OFF. 1=ON"]
        #[inline(always)]
        pub const fn set_ref_lum_compress(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Reference Frame Chroma Compression. 0=OFF. 1=ON"]
        #[must_use]
        #[inline(always)]
        pub const fn ref_chr_compress(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Reference Frame Chroma Compression. 0=OFF. 1=ON"]
        #[inline(always)]
        pub const fn set_ref_chr_compress(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Reference Compression in discrete storage mode. 0=OFF. 1=ON"]
        #[must_use]
        #[inline(always)]
        pub const fn rfc_lum_discrete_mode(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Reference Compression in discrete storage mode. 0=OFF. 1=ON"]
        #[inline(always)]
        pub const fn set_rfc_lum_discrete_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "RFC overflow IRQ Enable. 0=Disable. 1=Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rfc_int_en(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "RFC overflow IRQ Enable. 0=Disable. 1=Enable"]
        #[inline(always)]
        pub const fn set_rfc_int_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Limit of luma RFC buffer in unit of 64-bit. 0 indicating no limit. Send an IRQ if overflow."]
        #[must_use]
        #[inline(always)]
        pub const fn rfc_lum_buf_limit(&self) -> u32 {
            let val = (self.0 >> 11usize) & 0x001f_ffff;
            val as u32
        }
        #[doc = "Limit of luma RFC buffer in unit of 64-bit. 0 indicating no limit. Send an IRQ if overflow."]
        #[inline(always)]
        pub const fn set_rfc_lum_buf_limit(&mut self, val: u32) {
            self.0 = (self.0 & !(0x001f_ffff << 11usize)) | (((val as u32) & 0x001f_ffff) << 11usize);
        }
    }
    impl Default for Swreg413 {
        #[inline(always)]
        fn default() -> Swreg413 {
            Swreg413(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg413 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg413")
                .field("ref_lum_compress", &self.ref_lum_compress())
                .field("ref_chr_compress", &self.ref_chr_compress())
                .field("rfc_lum_discrete_mode", &self.rfc_lum_discrete_mode())
                .field("rfc_int_en", &self.rfc_int_en())
                .field("rfc_lum_buf_limit", &self.rfc_lum_buf_limit())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg413 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg413 {{ ref_lum_compress: {=bool:?}, ref_chr_compress: {=bool:?}, rfc_lum_discrete_mode: {=bool:?}, rfc_int_en: {=bool:?}, rfc_lum_buf_limit: {=u32:?} }}",
                self.ref_lum_compress(),
                self.ref_chr_compress(),
                self.rfc_lum_discrete_mode(),
                self.rfc_int_en(),
                self.rfc_lum_buf_limit()
            )
        }
    }
    #[doc = "VENC stabilization GMV output, matrix 1, up-left position output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg42(pub u32);
    impl Swreg42 {
        #[doc = "Stabilization matrix 1 (up-left position) output"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_matrix1(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization matrix 1 (up-left position) output"]
        #[inline(always)]
        pub const fn set_stab_matrix1(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
        #[doc = "Stabilization GMV horizontal output \\[-16..16\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_gmv_x(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x3f;
            val as u8
        }
        #[doc = "Stabilization GMV horizontal output \\[-16..16\\]"]
        #[inline(always)]
        pub const fn set_stab_gmv_x(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 26usize)) | (((val as u32) & 0x3f) << 26usize);
        }
    }
    impl Default for Swreg42 {
        #[inline(always)]
        fn default() -> Swreg42 {
            Swreg42(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg42 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg42")
                .field("stab_matrix1", &self.stab_matrix1())
                .field("stab_gmv_x", &self.stab_gmv_x())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg42 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg42 {{ stab_matrix1: {=u32:?}, stab_gmv_x: {=u8:?} }}",
                self.stab_matrix1(),
                self.stab_gmv_x()
            )
        }
    }
    #[doc = "VENC limit of chroma RFC buffer register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg420(pub u32);
    impl Swreg420 {
        #[doc = "Limit of chroma RFC buffer in unit of 64-bit. 0 indicating no limit. Send an IRQ if overflow."]
        #[must_use]
        #[inline(always)]
        pub const fn rfc_chr_buf_limit(&self) -> u32 {
            let val = (self.0 >> 12usize) & 0x000f_ffff;
            val as u32
        }
        #[doc = "Limit of chroma RFC buffer in unit of 64-bit. 0 indicating no limit. Send an IRQ if overflow."]
        #[inline(always)]
        pub const fn set_rfc_chr_buf_limit(&mut self, val: u32) {
            self.0 = (self.0 & !(0x000f_ffff << 12usize)) | (((val as u32) & 0x000f_ffff) << 12usize);
        }
    }
    impl Default for Swreg420 {
        #[inline(always)]
        fn default() -> Swreg420 {
            Swreg420(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg420 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg420")
                .field("rfc_chr_buf_limit", &self.rfc_chr_buf_limit())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg420 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg420 {{ rfc_chr_buf_limit: {=u32:?} }}",
                self.rfc_chr_buf_limit()
            )
        }
    }
    #[doc = "VENC reorder control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg421(pub u32);
    impl Swreg421 {
        #[doc = "Modification Absolute Diff Pic Nums."]
        #[must_use]
        #[inline(always)]
        pub const fn ref_reorder_diff_pic_num(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x1f;
            val as u8
        }
        #[doc = "Modification Absolute Diff Pic Nums."]
        #[inline(always)]
        pub const fn set_ref_reorder_diff_pic_num(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 26usize)) | (((val as u32) & 0x1f) << 26usize);
        }
        #[doc = "Modification Flag of Pic Nums."]
        #[must_use]
        #[inline(always)]
        pub const fn ref_reorder_flag(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Modification Flag of Pic Nums."]
        #[inline(always)]
        pub const fn set_ref_reorder_flag(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Swreg421 {
        #[inline(always)]
        fn default() -> Swreg421 {
            Swreg421(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg421 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg421")
                .field("ref_reorder_diff_pic_num", &self.ref_reorder_diff_pic_num())
                .field("ref_reorder_flag", &self.ref_reorder_flag())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg421 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg421 {{ ref_reorder_diff_pic_num: {=u8:?}, ref_reorder_flag: {=bool:?} }}",
                self.ref_reorder_diff_pic_num(),
                self.ref_reorder_flag()
            )
        }
    }
    #[doc = "VENC AXI read ID register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg422(pub u32);
    impl Swreg422 {
        #[doc = "Enable AXI Read ID and different burst."]
        #[must_use]
        #[inline(always)]
        pub const fn axi_read_id_enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable AXI Read ID and different burst."]
        #[inline(always)]
        pub const fn set_axi_read_id_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "AXI Read ID for Input Channel 2."]
        #[must_use]
        #[inline(always)]
        pub const fn axi_read_id_in_c2(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "AXI Read ID for Input Channel 2."]
        #[inline(always)]
        pub const fn set_axi_read_id_in_c2(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "AXI Read ID for Input Channel 1."]
        #[must_use]
        #[inline(always)]
        pub const fn axi_read_id_in_c1(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "AXI Read ID for Input Channel 1."]
        #[inline(always)]
        pub const fn set_axi_read_id_in_c1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "AXI Read ID for Input Channel 0."]
        #[must_use]
        #[inline(always)]
        pub const fn axi_read_id_in_c0(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "AXI Read ID for Input Channel 0."]
        #[inline(always)]
        pub const fn set_axi_read_id_in_c0(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Swreg422 {
        #[inline(always)]
        fn default() -> Swreg422 {
            Swreg422(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg422 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg422")
                .field("axi_read_id_enable", &self.axi_read_id_enable())
                .field("axi_read_id_in_c2", &self.axi_read_id_in_c2())
                .field("axi_read_id_in_c1", &self.axi_read_id_in_c1())
                .field("axi_read_id_in_c0", &self.axi_read_id_in_c0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg422 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg422 {{ axi_read_id_enable: {=bool:?}, axi_read_id_in_c2: {=u8:?}, axi_read_id_in_c1: {=u8:?}, axi_read_id_in_c0: {=u8:?} }}",
                self.axi_read_id_enable(),
                self.axi_read_id_in_c2(),
                self.axi_read_id_in_c1(),
                self.axi_read_id_in_c0()
            )
        }
    }
    #[doc = "VENC stabilization GMV output, matrix 2, up position output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg43(pub u32);
    impl Swreg43 {
        #[doc = "Stabilization matrix 2 (up position) output"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_matrix2(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization matrix 2 (up position) output"]
        #[inline(always)]
        pub const fn set_stab_matrix2(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
        #[doc = "Stabilization GMV vertical output \\[-16..16\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_gmv_y(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x3f;
            val as u8
        }
        #[doc = "Stabilization GMV vertical output \\[-16..16\\]"]
        #[inline(always)]
        pub const fn set_stab_gmv_y(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 26usize)) | (((val as u32) & 0x3f) << 26usize);
        }
    }
    impl Default for Swreg43 {
        #[inline(always)]
        fn default() -> Swreg43 {
            Swreg43(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg43 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg43")
                .field("stab_matrix2", &self.stab_matrix2())
                .field("stab_gmv_y", &self.stab_gmv_y())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg43 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg43 {{ stab_matrix2: {=u32:?}, stab_gmv_y: {=u8:?} }}",
                self.stab_matrix2(),
                self.stab_gmv_y()
            )
        }
    }
    #[doc = "VENC stabilization matrix 3, up-right position output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg44(pub u32);
    impl Swreg44 {
        #[doc = "Stabilization matrix 3 (up-right position) output"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_matrix3(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization matrix 3 (up-right position) output"]
        #[inline(always)]
        pub const fn set_stab_matrix3(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Swreg44 {
        #[inline(always)]
        fn default() -> Swreg44 {
            Swreg44(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg44 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg44")
                .field("stab_matrix3", &self.stab_matrix3())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg44 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Swreg44 {{ stab_matrix3: {=u32:?} }}", self.stab_matrix3())
        }
    }
    #[doc = "VENC stabilization matrix 4, left position output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg45(pub u32);
    impl Swreg45 {
        #[doc = "Stabilization matrix 4 (left position) output"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_matrix4(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization matrix 4 (left position) output"]
        #[inline(always)]
        pub const fn set_stab_matrix4(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Swreg45 {
        #[inline(always)]
        fn default() -> Swreg45 {
            Swreg45(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg45 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg45")
                .field("stab_matrix4", &self.stab_matrix4())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg45 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Swreg45 {{ stab_matrix4: {=u32:?} }}", self.stab_matrix4())
        }
    }
    #[doc = "VENC stabilization matrix 5, GMV position output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg46(pub u32);
    impl Swreg46 {
        #[doc = "Stabilization matrix 5 (GMV position) output"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_matrix5(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization matrix 5 (GMV position) output"]
        #[inline(always)]
        pub const fn set_stab_matrix5(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Swreg46 {
        #[inline(always)]
        fn default() -> Swreg46 {
            Swreg46(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg46 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg46")
                .field("stab_matrix5", &self.stab_matrix5())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg46 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Swreg46 {{ stab_matrix5: {=u32:?} }}", self.stab_matrix5())
        }
    }
    #[doc = "VENC stabilization matrix 6, right position output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg47(pub u32);
    impl Swreg47 {
        #[doc = "Stabilization matrix 6 (right position) output"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_matrix6(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization matrix 6 (right position) output"]
        #[inline(always)]
        pub const fn set_stab_matrix6(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Swreg47 {
        #[inline(always)]
        fn default() -> Swreg47 {
            Swreg47(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg47 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg47")
                .field("stab_matrix6", &self.stab_matrix6())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg47 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Swreg47 {{ stab_matrix6: {=u32:?} }}", self.stab_matrix6())
        }
    }
    #[doc = "VENC stabilization matrix 7, down-left position output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg48(pub u32);
    impl Swreg48 {
        #[doc = "Stabilization matrix 7 (down-left position) output"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_matrix7(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization matrix 7 (down-left position) output"]
        #[inline(always)]
        pub const fn set_stab_matrix7(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Swreg48 {
        #[inline(always)]
        fn default() -> Swreg48 {
            Swreg48(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg48 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg48")
                .field("stab_matrix7", &self.stab_matrix7())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg48 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Swreg48 {{ stab_matrix7: {=u32:?} }}", self.stab_matrix7())
        }
    }
    #[doc = "VENC stabilization matrix 8, down position output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg49(pub u32);
    impl Swreg49 {
        #[doc = "Stabilization matrix 8 (down position) output"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_matrix8(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization matrix 8 (down position) output"]
        #[inline(always)]
        pub const fn set_stab_matrix8(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Swreg49 {
        #[inline(always)]
        fn default() -> Swreg49 {
            Swreg49(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg49 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg49")
                .field("stab_matrix8", &self.stab_matrix8())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg49 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Swreg49 {{ stab_matrix8: {=u32:?} }}", self.stab_matrix8())
        }
    }
    #[doc = "VENC low-latency control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg497(pub u32);
    impl Swreg497 {
        #[doc = "The number of MB rows that is already filled in the input buffer"]
        #[must_use]
        #[inline(always)]
        pub const fn mb_wr_ptr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "The number of MB rows that is already filled in the input buffer"]
        #[inline(always)]
        pub const fn set_mb_wr_ptr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "The number of MB rows that is already read out from the input buffer"]
        #[must_use]
        #[inline(always)]
        pub const fn mb_rd_ptr(&self) -> u16 {
            let val = (self.0 >> 9usize) & 0x01ff;
            val as u16
        }
        #[doc = "The number of MB rows that is already read out from the input buffer"]
        #[inline(always)]
        pub const fn set_mb_rd_ptr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 9usize)) | (((val as u32) & 0x01ff) << 9usize);
        }
        #[doc = "The number of MB rows featched by encoder which will introduce HW shakehand happens."]
        #[must_use]
        #[inline(always)]
        pub const fn low_latency_hw_sync_mb_rows(&self) -> u16 {
            let val = (self.0 >> 18usize) & 0x01ff;
            val as u16
        }
        #[doc = "The number of MB rows featched by encoder which will introduce HW shakehand happens."]
        #[inline(always)]
        pub const fn set_low_latency_hw_sync_mb_rows(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 18usize)) | (((val as u32) & 0x01ff) << 18usize);
        }
        #[doc = "Line Buffer Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn low_latency_en(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Line Buffer Enable"]
        #[inline(always)]
        pub const fn set_low_latency_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Input Buffer Loop Back Enable. valid only when sw_num_mb_rows_per_sync is smaller than frame size."]
        #[must_use]
        #[inline(always)]
        pub const fn input_buffer_loop_back_en(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Input Buffer Loop Back Enable. valid only when sw_num_mb_rows_per_sync is smaller than frame size."]
        #[inline(always)]
        pub const fn set_input_buffer_loop_back_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Low Latency Hardware Interface Enable. Use hardware handshaking."]
        #[must_use]
        #[inline(always)]
        pub const fn low_latency_hw_intf_en(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Low Latency Hardware Interface Enable. Use hardware handshaking."]
        #[inline(always)]
        pub const fn set_low_latency_hw_intf_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Enable input Buffer underflow interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn low_latency_irq_en(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Enable input Buffer underflow interrupt."]
        #[inline(always)]
        pub const fn set_low_latency_irq_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Swreg497 {
        #[inline(always)]
        fn default() -> Swreg497 {
            Swreg497(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg497 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg497")
                .field("mb_wr_ptr", &self.mb_wr_ptr())
                .field("mb_rd_ptr", &self.mb_rd_ptr())
                .field("low_latency_hw_sync_mb_rows", &self.low_latency_hw_sync_mb_rows())
                .field("low_latency_en", &self.low_latency_en())
                .field("input_buffer_loop_back_en", &self.input_buffer_loop_back_en())
                .field("low_latency_hw_intf_en", &self.low_latency_hw_intf_en())
                .field("low_latency_irq_en", &self.low_latency_irq_en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg497 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg497 {{ mb_wr_ptr: {=u16:?}, mb_rd_ptr: {=u16:?}, low_latency_hw_sync_mb_rows: {=u16:?}, low_latency_en: {=bool:?}, input_buffer_loop_back_en: {=bool:?}, low_latency_hw_intf_en: {=bool:?}, low_latency_irq_en: {=bool:?} }}",
                self.mb_wr_ptr(),
                self.mb_rd_ptr(),
                self.low_latency_hw_sync_mb_rows(),
                self.low_latency_en(),
                self.input_buffer_loop_back_en(),
                self.low_latency_hw_intf_en(),
                self.low_latency_irq_en()
            )
        }
    }
    #[doc = "VENC stabilization matrix 9, down-right position output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg50(pub u32);
    impl Swreg50 {
        #[doc = "Stabilization matrix 9 (down-right position) output"]
        #[must_use]
        #[inline(always)]
        pub const fn stab_matrix9(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Stabilization matrix 9 (down-right position) output"]
        #[inline(always)]
        pub const fn set_stab_matrix9(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Swreg50 {
        #[inline(always)]
        fn default() -> Swreg50 {
            Swreg50(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg50 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg50")
                .field("stab_matrix9", &self.stab_matrix9())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg50 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Swreg50 {{ stab_matrix9: {=u32:?} }}", self.stab_matrix9())
        }
    }
    #[doc = "VENC RGB to YUV conversion coefficient A - B register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg53(pub u32);
    impl Swreg53 {
        #[doc = "RGB to YUV conversion coefficient A"]
        #[must_use]
        #[inline(always)]
        pub const fn rgb_coeff_a(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "RGB to YUV conversion coefficient A"]
        #[inline(always)]
        pub const fn set_rgb_coeff_a(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "RGB to YUV conversion coefficient B"]
        #[must_use]
        #[inline(always)]
        pub const fn rgb_coeff_b(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "RGB to YUV conversion coefficient B"]
        #[inline(always)]
        pub const fn set_rgb_coeff_b(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Swreg53 {
        #[inline(always)]
        fn default() -> Swreg53 {
            Swreg53(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg53 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg53")
                .field("rgb_coeff_a", &self.rgb_coeff_a())
                .field("rgb_coeff_b", &self.rgb_coeff_b())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg53 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg53 {{ rgb_coeff_a: {=u16:?}, rgb_coeff_b: {=u16:?} }}",
                self.rgb_coeff_a(),
                self.rgb_coeff_b()
            )
        }
    }
    #[doc = "VENC RGB to YUV conversion coefficient C - E register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg54(pub u32);
    impl Swreg54 {
        #[doc = "RGB to YUV conversion coefficient C"]
        #[must_use]
        #[inline(always)]
        pub const fn rgb_coeff_c(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "RGB to YUV conversion coefficient C"]
        #[inline(always)]
        pub const fn set_rgb_coeff_c(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "RGB to YUV conversion coefficient E"]
        #[must_use]
        #[inline(always)]
        pub const fn rgb_coeff_e(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "RGB to YUV conversion coefficient E"]
        #[inline(always)]
        pub const fn set_rgb_coeff_e(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Swreg54 {
        #[inline(always)]
        fn default() -> Swreg54 {
            Swreg54(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg54 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg54")
                .field("rgb_coeff_c", &self.rgb_coeff_c())
                .field("rgb_coeff_e", &self.rgb_coeff_e())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg54 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg54 {{ rgb_coeff_c: {=u16:?}, rgb_coeff_e: {=u16:?} }}",
                self.rgb_coeff_c(),
                self.rgb_coeff_e()
            )
        }
    }
    #[doc = "VENC RGB to YUV conversion coefficient F, RGB mask MSB bit position register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg55(pub u32);
    impl Swreg55 {
        #[doc = "RGB to YUV conversion coefficient F"]
        #[must_use]
        #[inline(always)]
        pub const fn rgb_coeff_f(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "RGB to YUV conversion coefficient F"]
        #[inline(always)]
        pub const fn set_rgb_coeff_f(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "RGB R-component mask MSB bit position \\[0..31\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn r_mask_msb(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x1f;
            val as u8
        }
        #[doc = "RGB R-component mask MSB bit position \\[0..31\\]"]
        #[inline(always)]
        pub const fn set_r_mask_msb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
        }
        #[doc = "RGB G-component mask MSB bit position \\[0..31\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn g_mask_msb(&self) -> u8 {
            let val = (self.0 >> 21usize) & 0x1f;
            val as u8
        }
        #[doc = "RGB G-component mask MSB bit position \\[0..31\\]"]
        #[inline(always)]
        pub const fn set_g_mask_msb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 21usize)) | (((val as u32) & 0x1f) << 21usize);
        }
        #[doc = "RGB B-component mask MSB bit position \\[0..31\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn b_mask_msb(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x1f;
            val as u8
        }
        #[doc = "RGB B-component mask MSB bit position \\[0..31\\]"]
        #[inline(always)]
        pub const fn set_b_mask_msb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 26usize)) | (((val as u32) & 0x1f) << 26usize);
        }
    }
    impl Default for Swreg55 {
        #[inline(always)]
        fn default() -> Swreg55 {
            Swreg55(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg55 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg55")
                .field("rgb_coeff_f", &self.rgb_coeff_f())
                .field("r_mask_msb", &self.r_mask_msb())
                .field("g_mask_msb", &self.g_mask_msb())
                .field("b_mask_msb", &self.b_mask_msb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg55 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg55 {{ rgb_coeff_f: {=u16:?}, r_mask_msb: {=u8:?}, g_mask_msb: {=u8:?}, b_mask_msb: {=u8:?} }}",
                self.rgb_coeff_f(),
                self.r_mask_msb(),
                self.g_mask_msb(),
                self.b_mask_msb()
            )
        }
    }
    #[doc = "VENC intra area register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg56(pub u32);
    impl Swreg56 {
        #[doc = "Intra area bottom mb row (outside area) \\[0..255\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn intra_area_bottom(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Intra area bottom mb row (outside area) \\[0..255\\]"]
        #[inline(always)]
        pub const fn set_intra_area_bottom(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Intra area top mb row (inside area) \\[0..255\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn intra_area_top(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Intra area top mb row (inside area) \\[0..255\\]"]
        #[inline(always)]
        pub const fn set_intra_area_top(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Intra area right mb column (outside area) \\[0..255\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn intra_area_right(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Intra area right mb column (outside area) \\[0..255\\]"]
        #[inline(always)]
        pub const fn set_intra_area_right(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Intra area left mb column (inside area) \\[0..255\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn intra_area_left(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Intra area left mb column (inside area) \\[0..255\\]"]
        #[inline(always)]
        pub const fn set_intra_area_left(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Swreg56 {
        #[inline(always)]
        fn default() -> Swreg56 {
            Swreg56(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg56 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg56")
                .field("intra_area_bottom", &self.intra_area_bottom())
                .field("intra_area_top", &self.intra_area_top())
                .field("intra_area_right", &self.intra_area_right())
                .field("intra_area_left", &self.intra_area_left())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg56 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg56 {{ intra_area_bottom: {=u8:?}, intra_area_top: {=u8:?}, intra_area_right: {=u8:?}, intra_area_left: {=u8:?} }}",
                self.intra_area_bottom(),
                self.intra_area_top(),
                self.intra_area_right(),
                self.intra_area_left()
            )
        }
    }
    #[doc = "VENC CIR intra mb position register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg57(pub u32);
    impl Swreg57 {
        #[doc = "CIR intra mb interval. 0=disabled \\[0..65535\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn cir_interval(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CIR intra mb interval. 0=disabled \\[0..65535\\]"]
        #[inline(always)]
        pub const fn set_cir_interval(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "CIR first intra mb. 0=disabled \\[0..65535\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn cir_start(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "CIR first intra mb. 0=disabled \\[0..65535\\]"]
        #[inline(always)]
        pub const fn set_cir_start(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Swreg57 {
        #[inline(always)]
        fn default() -> Swreg57 {
            Swreg57(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg57 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg57")
                .field("cir_interval", &self.cir_interval())
                .field("cir_start", &self.cir_start())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg57 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg57 {{ cir_interval: {=u16:?}, cir_start: {=u16:?} }}",
                self.cir_interval(),
                self.cir_start()
            )
        }
    }
    #[doc = "VENC ROI area delta QP, MV register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg62(pub u32);
    impl Swreg62 {
        #[doc = "2nd ROI area delta QP. qp = Qp - Roi2DeltaQp \\[0..15\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn roi2_delta_qp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "2nd ROI area delta QP. qp = Qp - Roi2DeltaQp \\[0..15\\]"]
        #[inline(always)]
        pub const fn set_roi2_delta_qp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "1st ROI area delta QP. qp = Qp - Roi1DeltaQp \\[0..15\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn roi1_delta_qp(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "1st ROI area delta QP. qp = Qp - Roi1DeltaQp \\[0..15\\]"]
        #[inline(always)]
        pub const fn set_roi1_delta_qp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "MVC inter_view_flag. Specifies that the picture is used for inter-view prediction."]
        #[must_use]
        #[inline(always)]
        pub const fn mvc_inter_view_flag(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "MVC inter_view_flag. Specifies that the picture is used for inter-view prediction."]
        #[inline(always)]
        pub const fn set_mvc_inter_view_flag(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "MVC anchor_pic_flag. Specifies that the picture is part of an anchor access unit."]
        #[must_use]
        #[inline(always)]
        pub const fn mvc_anchor_pic_flag(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "MVC anchor_pic_flag. Specifies that the picture is part of an anchor access unit."]
        #[inline(always)]
        pub const fn set_mvc_anchor_pic_flag(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "MVC temporal_id \\[0..7\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn mvc_temporal_id(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x07;
            val as u8
        }
        #[doc = "MVC temporal_id \\[0..7\\]"]
        #[inline(always)]
        pub const fn set_mvc_temporal_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 10usize)) | (((val as u32) & 0x07) << 10usize);
        }
        #[doc = "MVC view_id \\[0..7\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn mvc_view_id(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x07;
            val as u8
        }
        #[doc = "MVC view_id \\[0..7\\]"]
        #[inline(always)]
        pub const fn set_mvc_view_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 13usize)) | (((val as u32) & 0x07) << 13usize);
        }
        #[doc = "MVC priority_id \\[0..7\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn mvc_priority_id(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x07;
            val as u8
        }
        #[doc = "MVC priority_id \\[0..7\\]"]
        #[inline(always)]
        pub const fn set_mvc_priority_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
        }
        #[doc = "Penalty for using 4x4 MV."]
        #[must_use]
        #[inline(always)]
        pub const fn split_penalty4x4(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x01ff;
            val as u16
        }
        #[doc = "Penalty for using 4x4 MV."]
        #[inline(always)]
        pub const fn set_split_penalty4x4(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 19usize)) | (((val as u32) & 0x01ff) << 19usize);
        }
        #[doc = "Zero 16x16 MV favor div2."]
        #[must_use]
        #[inline(always)]
        pub const fn zero_mv_favor(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x0f;
            val as u8
        }
        #[doc = "Zero 16x16 MV favor div2."]
        #[inline(always)]
        pub const fn set_zero_mv_favor(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 28usize)) | (((val as u32) & 0x0f) << 28usize);
        }
    }
    impl Default for Swreg62 {
        #[inline(always)]
        fn default() -> Swreg62 {
            Swreg62(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg62 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg62")
                .field("roi2_delta_qp", &self.roi2_delta_qp())
                .field("roi1_delta_qp", &self.roi1_delta_qp())
                .field("mvc_inter_view_flag", &self.mvc_inter_view_flag())
                .field("mvc_anchor_pic_flag", &self.mvc_anchor_pic_flag())
                .field("mvc_temporal_id", &self.mvc_temporal_id())
                .field("mvc_view_id", &self.mvc_view_id())
                .field("mvc_priority_id", &self.mvc_priority_id())
                .field("split_penalty4x4", &self.split_penalty4x4())
                .field("zero_mv_favor", &self.zero_mv_favor())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg62 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg62 {{ roi2_delta_qp: {=u8:?}, roi1_delta_qp: {=u8:?}, mvc_inter_view_flag: {=bool:?}, mvc_anchor_pic_flag: {=bool:?}, mvc_temporal_id: {=u8:?}, mvc_view_id: {=u8:?}, mvc_priority_id: {=u8:?}, split_penalty4x4: {=u16:?}, zero_mv_favor: {=u8:?} }}",
                self.roi2_delta_qp(),
                self.roi1_delta_qp(),
                self.mvc_inter_view_flag(),
                self.mvc_anchor_pic_flag(),
                self.mvc_temporal_id(),
                self.mvc_view_id(),
                self.mvc_priority_id(),
                self.split_penalty4x4(),
                self.zero_mv_favor()
            )
        }
    }
    #[doc = "VENC synthesis configuration register encoder 0 register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swreg63(pub u32);
    impl Swreg63 {
        #[doc = "Maximum video width supported by HW (pixels)"]
        #[must_use]
        #[inline(always)]
        pub const fn hw_max_video_width(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Maximum video width supported by HW (pixels)"]
        #[inline(always)]
        pub const fn set_hw_max_video_width(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Bus width of HW. 0=32b. 1=64b. 2=128b"]
        #[must_use]
        #[inline(always)]
        pub const fn hw_bus_width(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x0f;
            val as u8
        }
        #[doc = "Bus width of HW. 0=32b. 1=64b. 2=128b"]
        #[inline(always)]
        pub const fn set_hw_bus_width(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
        }
        #[doc = "Synthesis language. 1=vhdl. 2=verilog"]
        #[must_use]
        #[inline(always)]
        pub const fn hw_synthesis_lan(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Synthesis language. 1=vhdl. 2=verilog"]
        #[inline(always)]
        pub const fn set_hw_synthesis_lan(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Bus connection of HW. 1=AHB. 2=OCP. 3=AXI. 4=PCI. 5=AXIAHB. 6=AXIAPB."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_bus(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x0f;
            val as u8
        }
        #[doc = "Bus connection of HW. 1=AHB. 2=OCP. 3=AXI. 4=PCI. 5=AXIAHB. 6=AXIAPB."]
        #[inline(always)]
        pub const fn set_hw_bus(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
        }
        #[doc = "Stabilization supported by HW. 0=not supported. 1=supported"]
        #[must_use]
        #[inline(always)]
        pub const fn hw_stab_support(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Stabilization supported by HW. 0=not supported. 1=supported"]
        #[inline(always)]
        pub const fn set_hw_stab_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "JPEG encoding supported by HW. 0=not supported. 1=supported"]
        #[must_use]
        #[inline(always)]
        pub const fn hw_jpeg_support(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "JPEG encoding supported by HW. 0=not supported. 1=supported"]
        #[inline(always)]
        pub const fn set_hw_jpeg_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "H.264 encoding supported by HW. 0=not supported. 1=supported"]
        #[must_use]
        #[inline(always)]
        pub const fn hwh264_support(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "H.264 encoding supported by HW. 0=not supported. 1=supported"]
        #[inline(always)]
        pub const fn set_hwh264_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "RGB to YUV conversion supported by HW. 0=not supported. 1=supported"]
        #[must_use]
        #[inline(always)]
        pub const fn hw_rgb_support(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "RGB to YUV conversion supported by HW. 0=not supported. 1=supported"]
        #[inline(always)]
        pub const fn set_hw_rgb_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "HW search area height. 0=5 MB rows. 1=3 MB rows"]
        #[must_use]
        #[inline(always)]
        pub const fn hw_search_area(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "HW search area height. 0=5 MB rows. 1=3 MB rows"]
        #[inline(always)]
        pub const fn set_hw_search_area(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Down-scaling supported by HW. 0=not supported. 1=supported"]
        #[must_use]
        #[inline(always)]
        pub const fn hw_scaling_support(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Down-scaling supported by HW. 0=not supported. 1=supported"]
        #[inline(always)]
        pub const fn set_hw_scaling_support(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "HW Chrominance search area internal buffer. 0=not supported. 1=supported."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_ch_search_area(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "HW Chrominance search area internal buffer. 0=not supported. 1=supported."]
        #[inline(always)]
        pub const fn set_hw_ch_search_area(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Swreg63 {
        #[inline(always)]
        fn default() -> Swreg63 {
            Swreg63(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Swreg63 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swreg63")
                .field("hw_max_video_width", &self.hw_max_video_width())
                .field("hw_bus_width", &self.hw_bus_width())
                .field("hw_synthesis_lan", &self.hw_synthesis_lan())
                .field("hw_bus", &self.hw_bus())
                .field("hw_stab_support", &self.hw_stab_support())
                .field("hw_jpeg_support", &self.hw_jpeg_support())
                .field("hwh264_support", &self.hwh264_support())
                .field("hw_rgb_support", &self.hw_rgb_support())
                .field("hw_search_area", &self.hw_search_area())
                .field("hw_scaling_support", &self.hw_scaling_support())
                .field("hw_ch_search_area", &self.hw_ch_search_area())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swreg63 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swreg63 {{ hw_max_video_width: {=u16:?}, hw_bus_width: {=u8:?}, hw_synthesis_lan: {=u8:?}, hw_bus: {=u8:?}, hw_stab_support: {=bool:?}, hw_jpeg_support: {=bool:?}, hwh264_support: {=bool:?}, hw_rgb_support: {=bool:?}, hw_search_area: {=bool:?}, hw_scaling_support: {=bool:?}, hw_ch_search_area: {=bool:?} }}",
                self.hw_max_video_width(),
                self.hw_bus_width(),
                self.hw_synthesis_lan(),
                self.hw_bus(),
                self.hw_stab_support(),
                self.hw_jpeg_support(),
                self.hwh264_support(),
                self.hw_rgb_support(),
                self.hw_search_area(),
                self.hw_scaling_support(),
                self.hw_ch_search_area()
            )
        }
    }
}
