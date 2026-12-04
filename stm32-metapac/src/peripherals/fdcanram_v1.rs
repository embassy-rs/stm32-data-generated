#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Extended message ID filter element"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Extfilter {
    ptr: *mut u8,
}
unsafe impl Send for Extfilter {}
unsafe impl Sync for Extfilter {}
impl Extfilter {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Extended filter element word 0"]
    #[inline(always)]
    pub const fn f0(self) -> crate::common::Reg<regs::F0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Extended filter element word 1"]
    #[inline(always)]
    pub const fn f1(self) -> crate::common::Reg<regs::F1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
#[doc = "FDCAN Message RAM"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fdcanram {
    ptr: *mut u8,
}
unsafe impl Send for Fdcanram {}
unsafe impl Sync for Fdcanram {}
impl Fdcanram {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Standard (11-bit) message ID filter elements"]
    #[inline(always)]
    pub const fn flssa(self, n: usize) -> crate::common::Reg<regs::S0, crate::common::RW> {
        assert!(n < 28usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "Extended (29-bit) message ID filter elements"]
    #[inline(always)]
    pub const fn flesa(self, n: usize) -> Extfilter {
        assert!(n < 8usize);
        unsafe { Extfilter::from_ptr(self.ptr.wrapping_add(0x70usize + n * 8usize) as _) }
    }
    #[doc = "Rx FIFO 0 elements"]
    #[inline(always)]
    pub const fn rxfifo0(self, n: usize) -> Rxelement {
        assert!(n < 3usize);
        unsafe { Rxelement::from_ptr(self.ptr.wrapping_add(0xb0usize + n * 72usize) as _) }
    }
    #[doc = "Rx FIFO 1 elements"]
    #[inline(always)]
    pub const fn rxfifo1(self, n: usize) -> Rxelement {
        assert!(n < 3usize);
        unsafe { Rxelement::from_ptr(self.ptr.wrapping_add(0x0188usize + n * 72usize) as _) }
    }
    #[doc = "Tx event FIFO elements"]
    #[inline(always)]
    pub const fn txefifo(self, n: usize) -> Txevent {
        assert!(n < 3usize);
        unsafe { Txevent::from_ptr(self.ptr.wrapping_add(0x0260usize + n * 8usize) as _) }
    }
    #[doc = "Tx buffer (Tx FIFO or Tx queue) elements"]
    #[inline(always)]
    pub const fn txbuf(self, n: usize) -> Txelement {
        assert!(n < 3usize);
        unsafe { Txelement::from_ptr(self.ptr.wrapping_add(0x0278usize + n * 72usize) as _) }
    }
}
#[doc = "Rx FIFO element"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rxelement {
    ptr: *mut u8,
}
unsafe impl Send for Rxelement {}
unsafe impl Sync for Rxelement {}
impl Rxelement {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Rx FIFO element word 0"]
    #[inline(always)]
    pub const fn r0(self) -> crate::common::Reg<regs::Id, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Rx FIFO element word 1"]
    #[inline(always)]
    pub const fn r1(self) -> crate::common::Reg<regs::R1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Data bytes 4*x to 4*x+3"]
    #[inline(always)]
    pub const fn data(self, n: usize) -> crate::common::Reg<regs::Data, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 4usize) as _) }
    }
}
#[doc = "Tx buffer element"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Txelement {
    ptr: *mut u8,
}
unsafe impl Send for Txelement {}
unsafe impl Sync for Txelement {}
impl Txelement {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Tx buffer element word 0"]
    #[inline(always)]
    pub const fn t0(self) -> crate::common::Reg<regs::Id, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Tx buffer element word 1"]
    #[inline(always)]
    pub const fn t1(self) -> crate::common::Reg<regs::T1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Data bytes 4*x to 4*x+3"]
    #[inline(always)]
    pub const fn data(self, n: usize) -> crate::common::Reg<regs::Data, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 4usize) as _) }
    }
}
#[doc = "Tx event FIFO element"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Txevent {
    ptr: *mut u8,
}
unsafe impl Send for Txevent {}
unsafe impl Sync for Txevent {}
impl Txevent {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Tx event FIFO element word 0"]
    #[inline(always)]
    pub const fn e0(self) -> crate::common::Reg<regs::Id, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Tx event FIFO element word 1"]
    #[inline(always)]
    pub const fn e1(self) -> crate::common::Reg<regs::E1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
pub mod regs {
    #[doc = "Element data word"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Data(pub u32);
    impl Data {
        #[doc = "Data byte 4*n+x"]
        #[must_use]
        #[inline(always)]
        pub const fn db(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            let val = (self.0 >> offs) & 0xff;
            val as u8
        }
        #[doc = "Data byte 4*n+x"]
        #[inline(always)]
        pub const fn set_db(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 0usize + n * 8usize;
            self.0 = (self.0 & !(0xff << offs)) | (((val as u32) & 0xff) << offs);
        }
    }
    impl Default for Data {
        #[inline(always)]
        fn default() -> Data {
            Data(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Data")
                .field("db[0]", &self.db(0usize))
                .field("db[1]", &self.db(1usize))
                .field("db[2]", &self.db(2usize))
                .field("db[3]", &self.db(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Data {{ db[0]: {=u8:?}, db[1]: {=u8:?}, db[2]: {=u8:?}, db[3]: {=u8:?} }}",
                self.db(0usize),
                self.db(1usize),
                self.db(2usize),
                self.db(3usize)
            )
        }
    }
    #[doc = "Tx event FIFO element word 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct E1(pub u32);
    impl E1 {
        #[doc = "Tx timestamp, timestamp counter value captured on start of frame transmission"]
        #[must_use]
        #[inline(always)]
        pub const fn txts(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Tx timestamp, timestamp counter value captured on start of frame transmission"]
        #[inline(always)]
        pub const fn set_txts(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Data length code"]
        #[must_use]
        #[inline(always)]
        pub const fn dlc(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Data length code"]
        #[inline(always)]
        pub const fn set_dlc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Bit rate switching (frame transmitted with bit rate switching)"]
        #[must_use]
        #[inline(always)]
        pub const fn brs(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Bit rate switching (frame transmitted with bit rate switching)"]
        #[inline(always)]
        pub const fn set_brs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Extended data length (frame transmitted in FDCAN frame format)"]
        #[must_use]
        #[inline(always)]
        pub const fn edl(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Extended data length (frame transmitted in FDCAN frame format)"]
        #[inline(always)]
        pub const fn set_edl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Event type"]
        #[must_use]
        #[inline(always)]
        pub const fn et(&self) -> super::vals::Et {
            let val = (self.0 >> 22usize) & 0x03;
            super::vals::Et::from_bits(val as u8)
        }
        #[doc = "Event type"]
        #[inline(always)]
        pub const fn set_et(&mut self, val: super::vals::Et) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
        }
        #[doc = "Message marker, copied from the Tx buffer element"]
        #[must_use]
        #[inline(always)]
        pub const fn mm(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Message marker, copied from the Tx buffer element"]
        #[inline(always)]
        pub const fn set_mm(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for E1 {
        #[inline(always)]
        fn default() -> E1 {
            E1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for E1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("E1")
                .field("txts", &self.txts())
                .field("dlc", &self.dlc())
                .field("brs", &self.brs())
                .field("edl", &self.edl())
                .field("et", &self.et())
                .field("mm", &self.mm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for E1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "E1 {{ txts: {=u16:?}, dlc: {=u8:?}, brs: {=bool:?}, edl: {=bool:?}, et: {:?}, mm: {=u8:?} }}",
                self.txts(),
                self.dlc(),
                self.brs(),
                self.edl(),
                self.et(),
                self.mm()
            )
        }
    }
    #[doc = "Extended filter element word 0"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct F0(pub u32);
    impl F0 {
        #[doc = "Extended filter ID 1"]
        #[must_use]
        #[inline(always)]
        pub const fn efid1(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x1fff_ffff;
            val as u32
        }
        #[doc = "Extended filter ID 1"]
        #[inline(always)]
        pub const fn set_efid1(&mut self, val: u32) {
            self.0 = (self.0 & !(0x1fff_ffff << 0usize)) | (((val as u32) & 0x1fff_ffff) << 0usize);
        }
        #[doc = "Extended filter element configuration"]
        #[must_use]
        #[inline(always)]
        pub const fn efec(&self) -> super::vals::Fec {
            let val = (self.0 >> 29usize) & 0x07;
            super::vals::Fec::from_bits(val as u8)
        }
        #[doc = "Extended filter element configuration"]
        #[inline(always)]
        pub const fn set_efec(&mut self, val: super::vals::Fec) {
            self.0 = (self.0 & !(0x07 << 29usize)) | (((val.to_bits() as u32) & 0x07) << 29usize);
        }
    }
    impl Default for F0 {
        #[inline(always)]
        fn default() -> F0 {
            F0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for F0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("F0")
                .field("efid1", &self.efid1())
                .field("efec", &self.efec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for F0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "F0 {{ efid1: {=u32:?}, efec: {:?} }}", self.efid1(), self.efec())
        }
    }
    #[doc = "Extended filter element word 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct F1(pub u32);
    impl F1 {
        #[doc = "Extended filter ID 2"]
        #[must_use]
        #[inline(always)]
        pub const fn efid2(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x1fff_ffff;
            val as u32
        }
        #[doc = "Extended filter ID 2"]
        #[inline(always)]
        pub const fn set_efid2(&mut self, val: u32) {
            self.0 = (self.0 & !(0x1fff_ffff << 0usize)) | (((val as u32) & 0x1fff_ffff) << 0usize);
        }
        #[doc = "Extended filter type"]
        #[must_use]
        #[inline(always)]
        pub const fn eft(&self) -> super::vals::Eft {
            let val = (self.0 >> 30usize) & 0x03;
            super::vals::Eft::from_bits(val as u8)
        }
        #[doc = "Extended filter type"]
        #[inline(always)]
        pub const fn set_eft(&mut self, val: super::vals::Eft) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val.to_bits() as u32) & 0x03) << 30usize);
        }
    }
    impl Default for F1 {
        #[inline(always)]
        fn default() -> F1 {
            F1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for F1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("F1")
                .field("efid2", &self.efid2())
                .field("eft", &self.eft())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for F1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "F1 {{ efid2: {=u32:?}, eft: {:?} }}", self.efid2(), self.eft())
        }
    }
    #[doc = "Element word 0 (R0, T0, E0)"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Id(pub u32);
    impl Id {
        #[doc = "Identifier, standard or extended depending on XTD. A standard identifier is stored in ID\\[28:18\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn id(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x1fff_ffff;
            val as u32
        }
        #[doc = "Identifier, standard or extended depending on XTD. A standard identifier is stored in ID\\[28:18\\]."]
        #[inline(always)]
        pub const fn set_id(&mut self, val: u32) {
            self.0 = (self.0 & !(0x1fff_ffff << 0usize)) | (((val as u32) & 0x1fff_ffff) << 0usize);
        }
        #[doc = "Remote transmission request (remote frame)"]
        #[must_use]
        #[inline(always)]
        pub const fn rtr(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Remote transmission request (remote frame)"]
        #[inline(always)]
        pub const fn set_rtr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Extended identifier (29-bit identifier)"]
        #[must_use]
        #[inline(always)]
        pub const fn xtd(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Extended identifier (29-bit identifier)"]
        #[inline(always)]
        pub const fn set_xtd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Error state indicator (Rx/Tx event - transmitting node is error passive; Tx - ESI transmitted recessive)"]
        #[must_use]
        #[inline(always)]
        pub const fn esi(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Error state indicator (Rx/Tx event - transmitting node is error passive; Tx - ESI transmitted recessive)"]
        #[inline(always)]
        pub const fn set_esi(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Id {
        #[inline(always)]
        fn default() -> Id {
            Id(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Id {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Id")
                .field("id", &self.id())
                .field("rtr", &self.rtr())
                .field("xtd", &self.xtd())
                .field("esi", &self.esi())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Id {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Id {{ id: {=u32:?}, rtr: {=bool:?}, xtd: {=bool:?}, esi: {=bool:?} }}",
                self.id(),
                self.rtr(),
                self.xtd(),
                self.esi()
            )
        }
    }
    #[doc = "Rx FIFO element word 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct R1(pub u32);
    impl R1 {
        #[doc = "Rx timestamp, timestamp counter value captured on start of frame reception"]
        #[must_use]
        #[inline(always)]
        pub const fn rxts(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Rx timestamp, timestamp counter value captured on start of frame reception"]
        #[inline(always)]
        pub const fn set_rxts(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Data length code"]
        #[must_use]
        #[inline(always)]
        pub const fn dlc(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Data length code"]
        #[inline(always)]
        pub const fn set_dlc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Bit rate switch (frame received with bit rate switching)"]
        #[must_use]
        #[inline(always)]
        pub const fn brs(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Bit rate switch (frame received with bit rate switching)"]
        #[inline(always)]
        pub const fn set_brs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "FD format (FDCAN frame format)"]
        #[must_use]
        #[inline(always)]
        pub const fn fdf(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "FD format (FDCAN frame format)"]
        #[inline(always)]
        pub const fn set_fdf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Filter index of the matching Rx acceptance filter element (invalid if ANMF = 1)"]
        #[must_use]
        #[inline(always)]
        pub const fn fidx(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x7f;
            val as u8
        }
        #[doc = "Filter index of the matching Rx acceptance filter element (invalid if ANMF = 1)"]
        #[inline(always)]
        pub const fn set_fidx(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 24usize)) | (((val as u32) & 0x7f) << 24usize);
        }
        #[doc = "Accepted non-matching frame (frame did not match any Rx filter element)"]
        #[must_use]
        #[inline(always)]
        pub const fn anmf(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Accepted non-matching frame (frame did not match any Rx filter element)"]
        #[inline(always)]
        pub const fn set_anmf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for R1 {
        #[inline(always)]
        fn default() -> R1 {
            R1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for R1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("R1")
                .field("rxts", &self.rxts())
                .field("dlc", &self.dlc())
                .field("brs", &self.brs())
                .field("fdf", &self.fdf())
                .field("fidx", &self.fidx())
                .field("anmf", &self.anmf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for R1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "R1 {{ rxts: {=u16:?}, dlc: {=u8:?}, brs: {=bool:?}, fdf: {=bool:?}, fidx: {=u8:?}, anmf: {=bool:?} }}",
                self.rxts(),
                self.dlc(),
                self.brs(),
                self.fdf(),
                self.fidx(),
                self.anmf()
            )
        }
    }
    #[doc = "Standard message ID filter element"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct S0(pub u32);
    impl S0 {
        #[doc = "Standard filter ID 2"]
        #[must_use]
        #[inline(always)]
        pub const fn sfid2(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Standard filter ID 2"]
        #[inline(always)]
        pub const fn set_sfid2(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Standard filter ID 1"]
        #[must_use]
        #[inline(always)]
        pub const fn sfid1(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x07ff;
            val as u16
        }
        #[doc = "Standard filter ID 1"]
        #[inline(always)]
        pub const fn set_sfid1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 16usize)) | (((val as u32) & 0x07ff) << 16usize);
        }
        #[doc = "Standard filter element configuration"]
        #[must_use]
        #[inline(always)]
        pub const fn sfec(&self) -> super::vals::Fec {
            let val = (self.0 >> 27usize) & 0x07;
            super::vals::Fec::from_bits(val as u8)
        }
        #[doc = "Standard filter element configuration"]
        #[inline(always)]
        pub const fn set_sfec(&mut self, val: super::vals::Fec) {
            self.0 = (self.0 & !(0x07 << 27usize)) | (((val.to_bits() as u32) & 0x07) << 27usize);
        }
        #[doc = "Standard filter type"]
        #[must_use]
        #[inline(always)]
        pub const fn sft(&self) -> super::vals::Sft {
            let val = (self.0 >> 30usize) & 0x03;
            super::vals::Sft::from_bits(val as u8)
        }
        #[doc = "Standard filter type"]
        #[inline(always)]
        pub const fn set_sft(&mut self, val: super::vals::Sft) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val.to_bits() as u32) & 0x03) << 30usize);
        }
    }
    impl Default for S0 {
        #[inline(always)]
        fn default() -> S0 {
            S0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for S0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("S0")
                .field("sfid2", &self.sfid2())
                .field("sfid1", &self.sfid1())
                .field("sfec", &self.sfec())
                .field("sft", &self.sft())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for S0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "S0 {{ sfid2: {=u16:?}, sfid1: {=u16:?}, sfec: {:?}, sft: {:?} }}",
                self.sfid2(),
                self.sfid1(),
                self.sfec(),
                self.sft()
            )
        }
    }
    #[doc = "Tx buffer element word 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct T1(pub u32);
    impl T1 {
        #[doc = "Data length code"]
        #[must_use]
        #[inline(always)]
        pub const fn dlc(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Data length code"]
        #[inline(always)]
        pub const fn set_dlc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Bit rate switching (CAN FD frame transmitted with bit rate switching)"]
        #[must_use]
        #[inline(always)]
        pub const fn brs(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Bit rate switching (CAN FD frame transmitted with bit rate switching)"]
        #[inline(always)]
        pub const fn set_brs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "FD format (frame transmitted in CAN FD format)"]
        #[must_use]
        #[inline(always)]
        pub const fn fdf(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "FD format (frame transmitted in CAN FD format)"]
        #[inline(always)]
        pub const fn set_fdf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Event FIFO control (store Tx events)"]
        #[must_use]
        #[inline(always)]
        pub const fn efc(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Event FIFO control (store Tx events)"]
        #[inline(always)]
        pub const fn set_efc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Message marker, copied into the Tx event FIFO element"]
        #[must_use]
        #[inline(always)]
        pub const fn mm(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Message marker, copied into the Tx event FIFO element"]
        #[inline(always)]
        pub const fn set_mm(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for T1 {
        #[inline(always)]
        fn default() -> T1 {
            T1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for T1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("T1")
                .field("dlc", &self.dlc())
                .field("brs", &self.brs())
                .field("fdf", &self.fdf())
                .field("efc", &self.efc())
                .field("mm", &self.mm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for T1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "T1 {{ dlc: {=u8:?}, brs: {=bool:?}, fdf: {=bool:?}, efc: {=bool:?}, mm: {=u8:?} }}",
                self.dlc(),
                self.brs(),
                self.fdf(),
                self.efc(),
                self.mm()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Eft {
        #[doc = "Range filter from EFID1 to EFID2 (EFID2 >= EFID1)"]
        Range = 0x0,
        #[doc = "Dual ID filter for EFID1 or EFID2"]
        DualId = 0x01,
        #[doc = "Classic filter: EFID1 = filter, EFID2 = mask"]
        Classic = 0x02,
        #[doc = "Range filter from EFID1 to EFID2 (EFID2 >= EFID1), XIDAM mask not applied"]
        RangeNoXidam = 0x03,
    }
    impl Eft {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Eft {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Eft {
        #[inline(always)]
        fn from(val: u8) -> Eft {
            Eft::from_bits(val)
        }
    }
    impl From<Eft> for u8 {
        #[inline(always)]
        fn from(val: Eft) -> u8 {
            Eft::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Et {
        _RESERVED_0 = 0x0,
        #[doc = "Tx event"]
        TxEvent = 0x01,
        #[doc = "Transmission in spite of cancellation (always set for transmissions in DAR mode)"]
        TxInSpiteOfCancellation = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Et {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Et {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Et {
        #[inline(always)]
        fn from(val: u8) -> Et {
            Et::from_bits(val)
        }
    }
    impl From<Et> for u8 {
        #[inline(always)]
        fn from(val: Et) -> u8 {
            Et::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Fec {
        #[doc = "Disable filter element"]
        Disable = 0x0,
        #[doc = "Store in Rx FIFO 0 if filter matches"]
        StoreRxFifo0 = 0x01,
        #[doc = "Store in Rx FIFO 1 if filter matches"]
        StoreRxFifo1 = 0x02,
        #[doc = "Reject ID if filter matches"]
        Reject = 0x03,
        #[doc = "Set priority if filter matches"]
        SetPriority = 0x04,
        #[doc = "Set priority and store in Rx FIFO 0 if filter matches"]
        SetPriorityStoreRxFifo0 = 0x05,
        #[doc = "Set priority and store in Rx FIFO 1 if filter matches"]
        SetPriorityStoreRxFifo1 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Fec {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Fec {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Fec {
        #[inline(always)]
        fn from(val: u8) -> Fec {
            Fec::from_bits(val)
        }
    }
    impl From<Fec> for u8 {
        #[inline(always)]
        fn from(val: Fec) -> u8 {
            Fec::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sft {
        #[doc = "Range filter from SFID1 to SFID2"]
        Range = 0x0,
        #[doc = "Dual ID filter for SFID1 or SFID2"]
        DualId = 0x01,
        #[doc = "Classic filter: SFID1 = filter, SFID2 = mask"]
        Classic = 0x02,
        #[doc = "Filter element disabled"]
        Disabled = 0x03,
    }
    impl Sft {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sft {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sft {
        #[inline(always)]
        fn from(val: u8) -> Sft {
            Sft::from_bits(val)
        }
    }
    impl From<Sft> for u8 {
        #[inline(always)]
        fn from(val: Sft) -> u8 {
            Sft::to_bits(val)
        }
    }
}
