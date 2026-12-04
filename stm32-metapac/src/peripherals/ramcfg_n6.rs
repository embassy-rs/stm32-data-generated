#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "RAMs configuration controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ramcfg {
    ptr: *mut u8,
}
unsafe impl Send for Ramcfg {}
unsafe impl Sync for Ramcfg {}
impl Ramcfg {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "RAMCFG AXISRAMx control register (index 0 = AXISRAM1)."]
    #[inline(always)]
    pub const fn axisramcr(self, n: usize) -> crate::common::Reg<regs::Axisramcr, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 128usize) as _) }
    }
    #[doc = "RAMCFG AXISRAMx interrupt status register (index 0 = AXISRAM1)."]
    #[inline(always)]
    pub const fn axisramisr(self, n: usize) -> crate::common::Reg<regs::IsrNoecc, crate::common::R> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 128usize) as _) }
    }
    #[doc = "RAMCFG AXISRAMx erase key register (index 0 = AXISRAM1)."]
    #[inline(always)]
    pub const fn axisramerkeyr(self, n: usize) -> crate::common::Reg<regs::Erkeyr, crate::common::W> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize + n * 128usize) as _) }
    }
    #[doc = "RAMCFG AHBSRAMx control register (index 0 = AHBSRAM1)."]
    #[inline(always)]
    pub const fn ahbsramcr(self, n: usize) -> crate::common::Reg<regs::CrNoecc, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0300usize + n * 128usize) as _) }
    }
    #[doc = "RAMCFG AHBSRAMx interrupt status register (index 0 = AHBSRAM1)."]
    #[inline(always)]
    pub const fn ahbsramisr(self, n: usize) -> crate::common::Reg<regs::IsrNoecc, crate::common::R> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0308usize + n * 128usize) as _) }
    }
    #[doc = "RAMCFG AHBSRAMx erase key register (index 0 = AHBSRAM1)."]
    #[inline(always)]
    pub const fn ahbsramerkeyr(self, n: usize) -> crate::common::Reg<regs::Erkeyr, crate::common::W> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0328usize + n * 128usize) as _) }
    }
    #[doc = "RAMCFG VENCRAM control register."]
    #[inline(always)]
    pub const fn vencramcr(self) -> crate::common::Reg<regs::CrNoecc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0400usize) as _) }
    }
    #[doc = "RAMCFG VENCRAM interrupt status register."]
    #[inline(always)]
    pub const fn vencramisr(self) -> crate::common::Reg<regs::IsrNoecc, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0408usize) as _) }
    }
    #[doc = "RAMCFG VENCRAM erase key register."]
    #[inline(always)]
    pub const fn vencramerkeyr(self) -> crate::common::Reg<regs::Erkeyr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0428usize) as _) }
    }
    #[doc = "RAMCFG BKPSRAM control register."]
    #[inline(always)]
    pub const fn bkpsramcr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0480usize) as _) }
    }
    #[doc = "RAMCFG BKPSRAM interrupt enable register."]
    #[inline(always)]
    pub const fn bkpsramier(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0484usize) as _) }
    }
    #[doc = "RAMCFG BKPSRAM interrupt status register."]
    #[inline(always)]
    pub const fn bkpsramisr(self) -> crate::common::Reg<regs::Isr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0488usize) as _) }
    }
    #[doc = "RAMCFG BKPSRAM ECC single error address register (RAMCFG_BKPSRAMESEAR in the RM)."]
    #[inline(always)]
    pub const fn bkpsramsear(self) -> crate::common::Reg<regs::Sear, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x048cusize) as _) }
    }
    #[doc = "RAMCFG BKPSRAM ECC double error address register (RAMCFG_BKPSRAMEDEAR in the RM)."]
    #[inline(always)]
    pub const fn bkpsramdear(self) -> crate::common::Reg<regs::Dear, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0490usize) as _) }
    }
    #[doc = "RAMCFG BKPSRAM interrupt clear register."]
    #[inline(always)]
    pub const fn bkpsramicr(self) -> crate::common::Reg<regs::Icr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0494usize) as _) }
    }
    #[doc = "RAMCFG BKPSRAM ECC key register."]
    #[inline(always)]
    pub const fn bkpsramecckeyr(self) -> crate::common::Reg<regs::Ecckeyr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04a4usize) as _) }
    }
    #[doc = "RAMCFG BKPSRAM erase key register."]
    #[inline(always)]
    pub const fn bkpsramerkeyr(self) -> crate::common::Reg<regs::Erkeyr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04a8usize) as _) }
    }
    #[doc = "RAMCFG FLEXRAM control register."]
    #[inline(always)]
    pub const fn flexramcr(self) -> crate::common::Reg<regs::CrNoecc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0500usize) as _) }
    }
    #[doc = "RAMCFG FLEXRAM interrupt status register."]
    #[inline(always)]
    pub const fn flexramisr(self) -> crate::common::Reg<regs::IsrNoecc, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0508usize) as _) }
    }
    #[doc = "RAMCFG FLEXRAM erase key register."]
    #[inline(always)]
    pub const fn flexramerkeyr(self) -> crate::common::Reg<regs::Erkeyr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0528usize) as _) }
    }
}
pub mod regs {
    #[doc = "RAMCFG AXISRAM control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Axisramcr(pub u32);
    impl Axisramcr {
        #[doc = "SRAM erase."]
        #[must_use]
        #[inline(always)]
        pub const fn sramer(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SRAM erase."]
        #[inline(always)]
        pub const fn set_sramer(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Shutdown AXISRAM (memory not powered, content lost). Not on AXISRAM1."]
        #[must_use]
        #[inline(always)]
        pub const fn sramsd(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Shutdown AXISRAM (memory not powered, content lost). Not on AXISRAM1."]
        #[inline(always)]
        pub const fn set_sramsd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
    }
    impl Default for Axisramcr {
        #[inline(always)]
        fn default() -> Axisramcr {
            Axisramcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Axisramcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Axisramcr")
                .field("sramer", &self.sramer())
                .field("sramsd", &self.sramsd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Axisramcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Axisramcr {{ sramer: {=bool:?}, sramsd: {=bool:?} }}",
                self.sramer(),
                self.sramsd()
            )
        }
    }
    #[doc = "RAMCFG memory control register (memories with ECC)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "ECC enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ecce(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "ECC enable."]
        #[inline(always)]
        pub const fn set_ecce(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Address latch enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ale(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Address latch enable."]
        #[inline(always)]
        pub const fn set_ale(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "SRAM erase."]
        #[must_use]
        #[inline(always)]
        pub const fn sramer(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SRAM erase."]
        #[inline(always)]
        pub const fn set_sramer(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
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
                .field("ecce", &self.ecce())
                .field("ale", &self.ale())
                .field("sramer", &self.sramer())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ ecce: {=bool:?}, ale: {=bool:?}, sramer: {=bool:?} }}",
                self.ecce(),
                self.ale(),
                self.sramer()
            )
        }
    }
    #[doc = "RAMCFG memory control register (memories without ECC)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CrNoecc(pub u32);
    impl CrNoecc {
        #[doc = "SRAM erase."]
        #[must_use]
        #[inline(always)]
        pub const fn sramer(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SRAM erase."]
        #[inline(always)]
        pub const fn set_sramer(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for CrNoecc {
        #[inline(always)]
        fn default() -> CrNoecc {
            CrNoecc(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for CrNoecc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("CrNoecc").field("sramer", &self.sramer()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for CrNoecc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "CrNoecc {{ sramer: {=bool:?} }}", self.sramer())
        }
    }
    #[doc = "RAMCFG memory ECC double error address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dear(pub u32);
    impl Dear {
        #[doc = "ECC double error address."]
        #[must_use]
        #[inline(always)]
        pub const fn edea(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "ECC double error address."]
        #[inline(always)]
        pub const fn set_edea(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
    }
    impl Default for Dear {
        #[inline(always)]
        fn default() -> Dear {
            Dear(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dear {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dear").field("edea", &self.edea()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dear {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dear {{ edea: {=u16:?} }}", self.edea())
        }
    }
    #[doc = "RAMCFG memory ECC key register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ecckeyr(pub u32);
    impl Ecckeyr {
        #[doc = "ECC write protection key."]
        #[must_use]
        #[inline(always)]
        pub const fn ecckey(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "ECC write protection key."]
        #[inline(always)]
        pub const fn set_ecckey(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Ecckeyr {
        #[inline(always)]
        fn default() -> Ecckeyr {
            Ecckeyr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ecckeyr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ecckeyr").field("ecckey", &self.ecckey()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ecckeyr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ecckeyr {{ ecckey: {=u8:?} }}", self.ecckey())
        }
    }
    #[doc = "RAMCFG memory erase key register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Erkeyr(pub u32);
    impl Erkeyr {
        #[doc = "Erase write protection key."]
        #[must_use]
        #[inline(always)]
        pub const fn erasekey(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Erase write protection key."]
        #[inline(always)]
        pub const fn set_erasekey(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Erkeyr {
        #[inline(always)]
        fn default() -> Erkeyr {
            Erkeyr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Erkeyr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Erkeyr").field("erasekey", &self.erasekey()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Erkeyr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Erkeyr {{ erasekey: {=u8:?} }}", self.erasekey())
        }
    }
    #[doc = "RAMCFG memory interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icr(pub u32);
    impl Icr {
        #[doc = "Clear ECC single error detected and corrected."]
        #[must_use]
        #[inline(always)]
        pub const fn csedc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Clear ECC single error detected and corrected."]
        #[inline(always)]
        pub const fn set_csedc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear ECC double error detected."]
        #[must_use]
        #[inline(always)]
        pub const fn cded(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clear ECC double error detected."]
        #[inline(always)]
        pub const fn set_cded(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("csedc", &self.csedc())
                .field("cded", &self.cded())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icr {{ csedc: {=bool:?}, cded: {=bool:?} }}",
                self.csedc(),
                self.cded()
            )
        }
    }
    #[doc = "RAMCFG memory interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "ECC single error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn seie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "ECC single error interrupt enable."]
        #[inline(always)]
        pub const fn set_seie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "ECC double error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn deie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "ECC double error interrupt enable."]
        #[inline(always)]
        pub const fn set_deie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("seie", &self.seie())
                .field("deie", &self.deie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier {{ seie: {=bool:?}, deie: {=bool:?} }}",
                self.seie(),
                self.deie()
            )
        }
    }
    #[doc = "RAMCFG memory interrupt status register (memories with ECC)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Isr(pub u32);
    impl Isr {
        #[doc = "ECC single error detected and corrected."]
        #[must_use]
        #[inline(always)]
        pub const fn sedc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "ECC single error detected and corrected."]
        #[inline(always)]
        pub const fn set_sedc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "ECC double error detected."]
        #[must_use]
        #[inline(always)]
        pub const fn ded(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "ECC double error detected."]
        #[inline(always)]
        pub const fn set_ded(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "SRAM busy with erase operation."]
        #[must_use]
        #[inline(always)]
        pub const fn srambusy(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SRAM busy with erase operation."]
        #[inline(always)]
        pub const fn set_srambusy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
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
                .field("sedc", &self.sedc())
                .field("ded", &self.ded())
                .field("srambusy", &self.srambusy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Isr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Isr {{ sedc: {=bool:?}, ded: {=bool:?}, srambusy: {=bool:?} }}",
                self.sedc(),
                self.ded(),
                self.srambusy()
            )
        }
    }
    #[doc = "RAMCFG memory interrupt status register (memories without ECC)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IsrNoecc(pub u32);
    impl IsrNoecc {
        #[doc = "SRAM busy with erase operation."]
        #[must_use]
        #[inline(always)]
        pub const fn srambusy(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SRAM busy with erase operation."]
        #[inline(always)]
        pub const fn set_srambusy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for IsrNoecc {
        #[inline(always)]
        fn default() -> IsrNoecc {
            IsrNoecc(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IsrNoecc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IsrNoecc").field("srambusy", &self.srambusy()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IsrNoecc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "IsrNoecc {{ srambusy: {=bool:?} }}", self.srambusy())
        }
    }
    #[doc = "RAMCFG memory ECC single error address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sear(pub u32);
    impl Sear {
        #[doc = "ECC single error address."]
        #[must_use]
        #[inline(always)]
        pub const fn esea(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "ECC single error address."]
        #[inline(always)]
        pub const fn set_esea(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
    }
    impl Default for Sear {
        #[inline(always)]
        fn default() -> Sear {
            Sear(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sear {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sear").field("esea", &self.esea()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sear {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Sear {{ esea: {=u16:?} }}", self.esea())
        }
    }
}
