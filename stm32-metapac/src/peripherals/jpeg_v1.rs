#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "JPEG codec"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Jpeg {
    ptr: *mut u8,
}
unsafe impl Send for Jpeg {}
unsafe impl Sync for Jpeg {}
impl Jpeg {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "JPEG codec control register"]
    #[inline(always)]
    pub const fn jpeg_confr0(self) -> crate::common::Reg<regs::JpegConfr0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "JPEG codec configuration register 1"]
    #[inline(always)]
    pub const fn jpeg_confr1(self) -> crate::common::Reg<regs::JpegConfr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "JPEG codec configuration register 2"]
    #[inline(always)]
    pub const fn jpeg_confr2(self) -> crate::common::Reg<regs::JpegConfr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "JPEG codec configuration register 3"]
    #[inline(always)]
    pub const fn jpeg_confr3(self) -> crate::common::Reg<regs::JpegConfr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "JPEG codec configuration register x (JPEG_CONFR4..JPEG_CONFR7), one per color component 0..3"]
    #[inline(always)]
    pub const fn jpeg_confrx(self, n: usize) -> crate::common::Reg<regs::JpegConfrx, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
    #[doc = "JPEG control register"]
    #[inline(always)]
    pub const fn jpeg_cr(self) -> crate::common::Reg<regs::JpegCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "JPEG status register"]
    #[inline(always)]
    pub const fn jpeg_sr(self) -> crate::common::Reg<regs::JpegSr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "JPEG clear flag register"]
    #[inline(always)]
    pub const fn jpeg_cfr(self) -> crate::common::Reg<regs::JpegCfr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "JPEG data input register"]
    #[inline(always)]
    pub const fn jpeg_dir(self) -> crate::common::Reg<regs::JpegDir, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "JPEG data output register"]
    #[inline(always)]
    pub const fn jpeg_dor(self) -> crate::common::Reg<regs::JpegDor, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "JPEG quantization memory (JPEG_QMEMx_y, index = 16*x + y, x = table 0..3)"]
    #[inline(always)]
    pub const fn qmem(self, n: usize) -> crate::common::Reg<regs::Qmem, crate::common::RW> {
        assert!(n < 64usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize + n * 4usize) as _) }
    }
    #[doc = "JPEG Huffman min memory (JPEG_HUFFMINx_y, index = 4*x + y). Written by hardware during header parsing."]
    #[inline(always)]
    pub const fn huffmin(self, n: usize) -> crate::common::Reg<regs::Huffmin, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0150usize + n * 4usize) as _) }
    }
    #[doc = "JPEG Huffman base memory. Written by hardware during header parsing."]
    #[inline(always)]
    pub const fn huffbase(self, n: usize) -> crate::common::Reg<regs::Huffbase, crate::common::RW> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0190usize + n * 4usize) as _) }
    }
    #[doc = "JPEG Huffman symbol memory. Written by hardware during header parsing."]
    #[inline(always)]
    pub const fn huffsymb(self, n: usize) -> crate::common::Reg<regs::Huffsymb, crate::common::RW> {
        assert!(n < 84usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0210usize + n * 4usize) as _) }
    }
    #[doc = "JPEG DHT memory"]
    #[inline(always)]
    pub const fn dhtmem(self, n: usize) -> crate::common::Reg<regs::Dhtmem, crate::common::RW> {
        assert!(n < 103usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0360usize + n * 4usize) as _) }
    }
    #[doc = "JPEG Huffman encoder AC memory (JPEG_HUFFENC_ACx_y, index = 88*x + y, x = table 0..1)"]
    #[inline(always)]
    pub const fn huffenc_ac(self, n: usize) -> crate::common::Reg<regs::Huffenc, crate::common::RW> {
        assert!(n < 176usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0500usize + n * 4usize) as _) }
    }
    #[doc = "JPEG Huffman encoder DC memory (JPEG_HUFFENC_DCx_y, index = 8*x + y, x = table 0..1)"]
    #[inline(always)]
    pub const fn huffenc_dc(self, n: usize) -> crate::common::Reg<regs::Huffenc, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x07c0usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "JPEG DHT memory"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dhtmem(pub u32);
    impl Dhtmem {
        #[doc = "Huffman table data {4*x+n} for DHT marker segment generation"]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            let val = (self.0 >> offs) & 0xff;
            val as u8
        }
        #[doc = "Huffman table data {4*x+n} for DHT marker segment generation"]
        #[inline(always)]
        pub const fn set_data(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            self.0 = (self.0 & !(0xff << offs)) | (((val as u32) & 0xff) << offs);
        }
    }
    impl Default for Dhtmem {
        #[inline(always)]
        fn default() -> Dhtmem {
            Dhtmem(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dhtmem {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dhtmem")
                .field("data[0]", &self.data(0usize))
                .field("data[1]", &self.data(1usize))
                .field("data[2]", &self.data(2usize))
                .field("data[3]", &self.data(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dhtmem {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dhtmem {{ data[0]: {=u8:?}, data[1]: {=u8:?}, data[2]: {=u8:?}, data[3]: {=u8:?} }}",
                self.data(0usize),
                self.data(1usize),
                self.data(2usize),
                self.data(3usize)
            )
        }
    }
    #[doc = "JPEG Huffman base memory"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Huffbase(pub u32);
    impl Huffbase {
        #[doc = "Base Huffman value {2*x+n}"]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self, n: usize) -> u16 {
            assert!(n < 2usize);
            let offs = 0usize + n * 16usize;
            let val = (self.0 >> offs) & 0x01ff;
            val as u16
        }
        #[doc = "Base Huffman value {2*x+n}"]
        #[inline(always)]
        pub const fn set_data(&mut self, n: usize, val: u16) {
            assert!(n < 2usize);
            let offs = 0usize + n * 16usize;
            self.0 = (self.0 & !(0x01ff << offs)) | (((val as u32) & 0x01ff) << offs);
        }
    }
    impl Default for Huffbase {
        #[inline(always)]
        fn default() -> Huffbase {
            Huffbase(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Huffbase {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Huffbase")
                .field("data[0]", &self.data(0usize))
                .field("data[1]", &self.data(1usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Huffbase {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Huffbase {{ data[0]: {=u16:?}, data[1]: {=u16:?} }}",
                self.data(0usize),
                self.data(1usize)
            )
        }
    }
    #[doc = "JPEG Huffman encoder memory"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Huffenc(pub u32);
    impl Huffenc {
        #[doc = "Huffman code {2*y+n}: 8 least significant bits of the Huffman code"]
        #[must_use]
        #[inline(always)]
        pub const fn hcode(&self, n: usize) -> u8 {
            assert!(n < 2usize);
            let offs = 0usize + n * 16usize;
            let val = (self.0 >> offs) & 0xff;
            val as u8
        }
        #[doc = "Huffman code {2*y+n}: 8 least significant bits of the Huffman code"]
        #[inline(always)]
        pub const fn set_hcode(&mut self, n: usize, val: u8) {
            assert!(n < 2usize);
            let offs = 0usize + n * 16usize;
            self.0 = (self.0 & !(0xff << offs)) | (((val as u32) & 0xff) << offs);
        }
        #[doc = "Huffman length {2*y+n}: number of bits in the Huffman code minus 1"]
        #[must_use]
        #[inline(always)]
        pub const fn hlen(&self, n: usize) -> u8 {
            assert!(n < 2usize);
            let offs = 8usize + n * 16usize;
            let val = (self.0 >> offs) & 0x0f;
            val as u8
        }
        #[doc = "Huffman length {2*y+n}: number of bits in the Huffman code minus 1"]
        #[inline(always)]
        pub const fn set_hlen(&mut self, n: usize, val: u8) {
            assert!(n < 2usize);
            let offs = 8usize + n * 16usize;
            self.0 = (self.0 & !(0x0f << offs)) | (((val as u32) & 0x0f) << offs);
        }
    }
    impl Default for Huffenc {
        #[inline(always)]
        fn default() -> Huffenc {
            Huffenc(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Huffenc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Huffenc")
                .field("hcode[0]", &self.hcode(0usize))
                .field("hcode[1]", &self.hcode(1usize))
                .field("hlen[0]", &self.hlen(0usize))
                .field("hlen[1]", &self.hlen(1usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Huffenc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Huffenc {{ hcode[0]: {=u8:?}, hcode[1]: {=u8:?}, hlen[0]: {=u8:?}, hlen[1]: {=u8:?} }}",
                self.hcode(0usize),
                self.hcode(1usize),
                self.hlen(0usize),
                self.hlen(1usize)
            )
        }
    }
    #[doc = "JPEG Huffman min memory"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Huffmin(pub u32);
    impl Huffmin {
        #[doc = "Minimum Huffman value, bits 32*y+31:32*y of the 100-bit value of table x. For y = 3 only bits 3:0 are implemented."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Minimum Huffman value, bits 32*y+31:32*y of the 100-bit value of table x. For y = 3 only bits 3:0 are implemented."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Huffmin {
        #[inline(always)]
        fn default() -> Huffmin {
            Huffmin(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Huffmin {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Huffmin").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Huffmin {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Huffmin {{ data: {=u32:?} }}", self.data())
        }
    }
    #[doc = "JPEG Huffman symbol memory"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Huffsymb(pub u32);
    impl Huffsymb {
        #[doc = "Huffman symbol {4*x+n}"]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            let val = (self.0 >> offs) & 0xff;
            val as u8
        }
        #[doc = "Huffman symbol {4*x+n}"]
        #[inline(always)]
        pub const fn set_data(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            self.0 = (self.0 & !(0xff << offs)) | (((val as u32) & 0xff) << offs);
        }
    }
    impl Default for Huffsymb {
        #[inline(always)]
        fn default() -> Huffsymb {
            Huffsymb(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Huffsymb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Huffsymb")
                .field("data[0]", &self.data(0usize))
                .field("data[1]", &self.data(1usize))
                .field("data[2]", &self.data(2usize))
                .field("data[3]", &self.data(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Huffsymb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Huffsymb {{ data[0]: {=u8:?}, data[1]: {=u8:?}, data[2]: {=u8:?}, data[3]: {=u8:?} }}",
                self.data(0usize),
                self.data(1usize),
                self.data(2usize),
                self.data(3usize)
            )
        }
    }
    #[doc = "JPEG clear flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegCfr(pub u32);
    impl JpegCfr {
        #[doc = "Clear End of Conversion Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn ceocf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Clear End of Conversion Flag"]
        #[inline(always)]
        pub const fn set_ceocf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Clear Header Parsing Done Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn chpdf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Header Parsing Done Flag"]
        #[inline(always)]
        pub const fn set_chpdf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for JpegCfr {
        #[inline(always)]
        fn default() -> JpegCfr {
            JpegCfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegCfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegCfr")
                .field("ceocf", &self.ceocf())
                .field("chpdf", &self.chpdf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegCfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "JpegCfr {{ ceocf: {=bool:?}, chpdf: {=bool:?} }}",
                self.ceocf(),
                self.chpdf()
            )
        }
    }
    #[doc = "JPEG codec control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegConfr0(pub u32);
    impl JpegConfr0 {
        #[doc = "Start"]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Start"]
        #[inline(always)]
        pub const fn set_start(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for JpegConfr0 {
        #[inline(always)]
        fn default() -> JpegConfr0 {
            JpegConfr0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegConfr0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegConfr0").field("start", &self.start()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegConfr0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "JpegConfr0 {{ start: {=bool:?} }}", self.start())
        }
    }
    #[doc = "JPEG codec configuration register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegConfr1(pub u32);
    impl JpegConfr1 {
        #[doc = "Number of color components"]
        #[must_use]
        #[inline(always)]
        pub const fn nf(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Number of color components"]
        #[inline(always)]
        pub const fn set_nf(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Codec operation as coder or decoder. 0: Code, 1: Decode"]
        #[must_use]
        #[inline(always)]
        pub const fn de(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Codec operation as coder or decoder. 0: Code, 1: Decode"]
        #[inline(always)]
        pub const fn set_de(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Color space (RM name COLSPACE). Defines the number of quantization tables minus 1 to insert in the output stream."]
        #[must_use]
        #[inline(always)]
        pub const fn colorspace(&self) -> super::vals::Colorspace {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Colorspace::from_bits(val as u8)
        }
        #[doc = "Color space (RM name COLSPACE). Defines the number of quantization tables minus 1 to insert in the output stream."]
        #[inline(always)]
        pub const fn set_colorspace(&mut self, val: super::vals::Colorspace) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Number of components for Scan"]
        #[must_use]
        #[inline(always)]
        pub const fn ns(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x03;
            val as u8
        }
        #[doc = "Number of components for Scan"]
        #[inline(always)]
        pub const fn set_ns(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val as u32) & 0x03) << 6usize);
        }
        #[doc = "Header Processing"]
        #[must_use]
        #[inline(always)]
        pub const fn hdr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Header Processing"]
        #[inline(always)]
        pub const fn set_hdr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Y Size"]
        #[must_use]
        #[inline(always)]
        pub const fn ysize(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Y Size"]
        #[inline(always)]
        pub const fn set_ysize(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for JpegConfr1 {
        #[inline(always)]
        fn default() -> JpegConfr1 {
            JpegConfr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegConfr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegConfr1")
                .field("nf", &self.nf())
                .field("de", &self.de())
                .field("colorspace", &self.colorspace())
                .field("ns", &self.ns())
                .field("hdr", &self.hdr())
                .field("ysize", &self.ysize())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegConfr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "JpegConfr1 {{ nf: {=u8:?}, de: {=bool:?}, colorspace: {:?}, ns: {=u8:?}, hdr: {=bool:?}, ysize: {=u16:?} }}",
                self.nf(),
                self.de(),
                self.colorspace(),
                self.ns(),
                self.hdr(),
                self.ysize()
            )
        }
    }
    #[doc = "JPEG codec configuration register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegConfr2(pub u32);
    impl JpegConfr2 {
        #[doc = "Number of MCU"]
        #[must_use]
        #[inline(always)]
        pub const fn nmcu(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x03ff_ffff;
            val as u32
        }
        #[doc = "Number of MCU"]
        #[inline(always)]
        pub const fn set_nmcu(&mut self, val: u32) {
            self.0 = (self.0 & !(0x03ff_ffff << 0usize)) | (((val as u32) & 0x03ff_ffff) << 0usize);
        }
    }
    impl Default for JpegConfr2 {
        #[inline(always)]
        fn default() -> JpegConfr2 {
            JpegConfr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegConfr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegConfr2").field("nmcu", &self.nmcu()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegConfr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "JpegConfr2 {{ nmcu: {=u32:?} }}", self.nmcu())
        }
    }
    #[doc = "JPEG codec configuration register 3"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegConfr3(pub u32);
    impl JpegConfr3 {
        #[doc = "X size"]
        #[must_use]
        #[inline(always)]
        pub const fn xsize(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "X size"]
        #[inline(always)]
        pub const fn set_xsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for JpegConfr3 {
        #[inline(always)]
        fn default() -> JpegConfr3 {
            JpegConfr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegConfr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegConfr3").field("xsize", &self.xsize()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegConfr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "JpegConfr3 {{ xsize: {=u16:?} }}", self.xsize())
        }
    }
    #[doc = "JPEG codec configuration register x (per color component)"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegConfrx(pub u32);
    impl JpegConfrx {
        #[doc = "Huffman DC"]
        #[must_use]
        #[inline(always)]
        pub const fn hd(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Huffman DC"]
        #[inline(always)]
        pub const fn set_hd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Huffman AC"]
        #[must_use]
        #[inline(always)]
        pub const fn ha(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Huffman AC"]
        #[inline(always)]
        pub const fn set_ha(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Quantization Table"]
        #[must_use]
        #[inline(always)]
        pub const fn qt(&self) -> u8 {
            let val = (self.0 >> 2usize) & 0x03;
            val as u8
        }
        #[doc = "Quantization Table"]
        #[inline(always)]
        pub const fn set_qt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
        }
        #[doc = "Number of Block"]
        #[must_use]
        #[inline(always)]
        pub const fn nb(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Number of Block"]
        #[inline(always)]
        pub const fn set_nb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Vertical Sampling Factor"]
        #[must_use]
        #[inline(always)]
        pub const fn vsf(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Vertical Sampling Factor"]
        #[inline(always)]
        pub const fn set_vsf(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Horizontal Sampling Factor"]
        #[must_use]
        #[inline(always)]
        pub const fn hsf(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x0f;
            val as u8
        }
        #[doc = "Horizontal Sampling Factor"]
        #[inline(always)]
        pub const fn set_hsf(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
        }
    }
    impl Default for JpegConfrx {
        #[inline(always)]
        fn default() -> JpegConfrx {
            JpegConfrx(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegConfrx {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegConfrx")
                .field("hd", &self.hd())
                .field("ha", &self.ha())
                .field("qt", &self.qt())
                .field("nb", &self.nb())
                .field("vsf", &self.vsf())
                .field("hsf", &self.hsf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegConfrx {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "JpegConfrx {{ hd: {=bool:?}, ha: {=bool:?}, qt: {=u8:?}, nb: {=u8:?}, vsf: {=u8:?}, hsf: {=u8:?} }}",
                self.hd(),
                self.ha(),
                self.qt(),
                self.nb(),
                self.vsf(),
                self.hsf()
            )
        }
    }
    #[doc = "JPEG control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegCr(pub u32);
    impl JpegCr {
        #[doc = "JPEG Core Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn jcen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "JPEG Core Enable"]
        #[inline(always)]
        pub const fn set_jcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Input FIFO Threshold Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn iftie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO Threshold Interrupt Enable"]
        #[inline(always)]
        pub const fn set_iftie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Input FIFO Not Full Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ifnfie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO Not Full Interrupt Enable"]
        #[inline(always)]
        pub const fn set_ifnfie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Output FIFO Threshold Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn oftie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO Threshold Interrupt Enable"]
        #[inline(always)]
        pub const fn set_oftie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Output FIFO Not Empty Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ofneie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO Not Empty Interrupt Enable"]
        #[inline(always)]
        pub const fn set_ofneie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "End of Conversion Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn eocie(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "End of Conversion Interrupt Enable"]
        #[inline(always)]
        pub const fn set_eocie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Header Parsing Done Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn hpdie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Header Parsing Done Interrupt Enable"]
        #[inline(always)]
        pub const fn set_hpdie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Input DMA Enable. Not available on STM32H742/743/750/753/745/747/755/757/7A3/7B3/7B0 (reserved there; MDMA triggers are used instead)."]
        #[must_use]
        #[inline(always)]
        pub const fn idmaen(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Input DMA Enable. Not available on STM32H742/743/750/753/745/747/755/757/7A3/7B3/7B0 (reserved there; MDMA triggers are used instead)."]
        #[inline(always)]
        pub const fn set_idmaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Output DMA Enable. Not available on STM32H742/743/750/753/745/747/755/757/7A3/7B3/7B0 (reserved there; MDMA triggers are used instead)."]
        #[must_use]
        #[inline(always)]
        pub const fn odmaen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Output DMA Enable. Not available on STM32H742/743/750/753/745/747/755/757/7A3/7B3/7B0 (reserved there; MDMA triggers are used instead)."]
        #[inline(always)]
        pub const fn set_odmaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Input FIFO Flush"]
        #[must_use]
        #[inline(always)]
        pub const fn iff(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO Flush"]
        #[inline(always)]
        pub const fn set_iff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Output FIFO Flush"]
        #[must_use]
        #[inline(always)]
        pub const fn off(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO Flush"]
        #[inline(always)]
        pub const fn set_off(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for JpegCr {
        #[inline(always)]
        fn default() -> JpegCr {
            JpegCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegCr")
                .field("jcen", &self.jcen())
                .field("iftie", &self.iftie())
                .field("ifnfie", &self.ifnfie())
                .field("oftie", &self.oftie())
                .field("ofneie", &self.ofneie())
                .field("eocie", &self.eocie())
                .field("hpdie", &self.hpdie())
                .field("idmaen", &self.idmaen())
                .field("odmaen", &self.odmaen())
                .field("iff", &self.iff())
                .field("off", &self.off())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "JpegCr {{ jcen: {=bool:?}, iftie: {=bool:?}, ifnfie: {=bool:?}, oftie: {=bool:?}, ofneie: {=bool:?}, eocie: {=bool:?}, hpdie: {=bool:?}, idmaen: {=bool:?}, odmaen: {=bool:?}, iff: {=bool:?}, off: {=bool:?} }}",
                self.jcen(),
                self.iftie(),
                self.ifnfie(),
                self.oftie(),
                self.ofneie(),
                self.eocie(),
                self.hpdie(),
                self.idmaen(),
                self.odmaen(),
                self.iff(),
                self.off()
            )
        }
    }
    #[doc = "JPEG data input register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegDir(pub u32);
    impl JpegDir {
        #[doc = "Data Input FIFO"]
        #[must_use]
        #[inline(always)]
        pub const fn datain(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Data Input FIFO"]
        #[inline(always)]
        pub const fn set_datain(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for JpegDir {
        #[inline(always)]
        fn default() -> JpegDir {
            JpegDir(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegDir {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegDir").field("datain", &self.datain()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegDir {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "JpegDir {{ datain: {=u32:?} }}", self.datain())
        }
    }
    #[doc = "JPEG data output register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegDor(pub u32);
    impl JpegDor {
        #[doc = "Data Output FIFO"]
        #[must_use]
        #[inline(always)]
        pub const fn dataout(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Data Output FIFO"]
        #[inline(always)]
        pub const fn set_dataout(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for JpegDor {
        #[inline(always)]
        fn default() -> JpegDor {
            JpegDor(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegDor {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegDor").field("dataout", &self.dataout()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegDor {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "JpegDor {{ dataout: {=u32:?} }}", self.dataout())
        }
    }
    #[doc = "JPEG status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JpegSr(pub u32);
    impl JpegSr {
        #[doc = "Input FIFO Threshold Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn iftf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO Threshold Flag"]
        #[inline(always)]
        pub const fn set_iftf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Input FIFO Not Full Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn ifnff(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO Not Full Flag"]
        #[inline(always)]
        pub const fn set_ifnff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Output FIFO Threshold Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn oftf(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO Threshold Flag"]
        #[inline(always)]
        pub const fn set_oftf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Output FIFO Not Empty Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn ofnef(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO Not Empty Flag"]
        #[inline(always)]
        pub const fn set_ofnef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "End of Conversion Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn eocf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "End of Conversion Flag"]
        #[inline(always)]
        pub const fn set_eocf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Header Parsing Done Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn hpdf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Header Parsing Done Flag"]
        #[inline(always)]
        pub const fn set_hpdf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Codec Operation Flag"]
        #[must_use]
        #[inline(always)]
        pub const fn cof(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Codec Operation Flag"]
        #[inline(always)]
        pub const fn set_cof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for JpegSr {
        #[inline(always)]
        fn default() -> JpegSr {
            JpegSr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JpegSr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JpegSr")
                .field("iftf", &self.iftf())
                .field("ifnff", &self.ifnff())
                .field("oftf", &self.oftf())
                .field("ofnef", &self.ofnef())
                .field("eocf", &self.eocf())
                .field("hpdf", &self.hpdf())
                .field("cof", &self.cof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JpegSr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "JpegSr {{ iftf: {=bool:?}, ifnff: {=bool:?}, oftf: {=bool:?}, ofnef: {=bool:?}, eocf: {=bool:?}, hpdf: {=bool:?}, cof: {=bool:?} }}",
                self.iftf(),
                self.ifnff(),
                self.oftf(),
                self.ofnef(),
                self.eocf(),
                self.hpdf(),
                self.cof()
            )
        }
    }
    #[doc = "JPEG quantization memory"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Qmem(pub u32);
    impl Qmem {
        #[doc = "Quantization coefficient {4*y+n}"]
        #[must_use]
        #[inline(always)]
        pub const fn qcoef(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            let val = (self.0 >> offs) & 0xff;
            val as u8
        }
        #[doc = "Quantization coefficient {4*y+n}"]
        #[inline(always)]
        pub const fn set_qcoef(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            self.0 = (self.0 & !(0xff << offs)) | (((val as u32) & 0xff) << offs);
        }
    }
    impl Default for Qmem {
        #[inline(always)]
        fn default() -> Qmem {
            Qmem(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Qmem {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Qmem")
                .field("qcoef[0]", &self.qcoef(0usize))
                .field("qcoef[1]", &self.qcoef(1usize))
                .field("qcoef[2]", &self.qcoef(2usize))
                .field("qcoef[3]", &self.qcoef(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Qmem {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Qmem {{ qcoef[0]: {=u8:?}, qcoef[1]: {=u8:?}, qcoef[2]: {=u8:?}, qcoef[3]: {=u8:?} }}",
                self.qcoef(0usize),
                self.qcoef(1usize),
                self.qcoef(2usize),
                self.qcoef(3usize)
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Colorspace {
        #[doc = "Grayscale (1 quantization table)"]
        Grayscale = 0x0,
        #[doc = "YUV (2 quantization tables)"]
        Yuv = 0x01,
        #[doc = "RGB (3 quantization tables)"]
        Rgb = 0x02,
        #[doc = "CMYK (4 quantization tables)"]
        Cmyk = 0x03,
    }
    impl Colorspace {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Colorspace {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Colorspace {
        #[inline(always)]
        fn from(val: u8) -> Colorspace {
            Colorspace::from_bits(val)
        }
    }
    impl From<Colorspace> for u8 {
        #[inline(always)]
        fn from(val: Colorspace) -> u8 {
            Colorspace::to_bits(val)
        }
    }
}
