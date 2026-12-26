#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "STM32WL30/WL31/WL33/WL3R flash controller. Same layout as WB0 except CONFIG adds SLEEP_SM, SIZE narrows FLASH_SIZE and adds PKG_SIZE, ADDRESS narrows XADDR by one bit, and PAGEPROT uses 7-bit SIZE/OFFSET fields (max 128 pages)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flash {
    ptr: *mut u8,
}
unsafe impl Send for Flash {}
unsafe impl Sync for Flash {}
impl Flash {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Command register."]
    #[inline(always)]
    pub const fn command(self) -> crate::common::Reg<regs::Command, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Configuration register."]
    #[inline(always)]
    pub const fn config(self) -> crate::common::Reg<regs::Config, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Interrupt status register (masked)."]
    #[inline(always)]
    pub const fn irqstat(self) -> crate::common::Reg<regs::Irqstat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Interrupt mask register."]
    #[inline(always)]
    pub const fn irqmask(self) -> crate::common::Reg<regs::Irqmask, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Raw interrupt status register."]
    #[inline(always)]
    pub const fn irqraw(self) -> crate::common::Reg<regs::Irqraw, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Flash and RAM size register."]
    #[inline(always)]
    pub const fn size(self) -> crate::common::Reg<regs::Size, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Address register."]
    #[inline(always)]
    pub const fn address(self) -> crate::common::Reg<regs::Address, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Mass-read LFSR signature register."]
    #[inline(always)]
    pub const fn lfsrval(self) -> crate::common::Reg<regs::Lfsrval, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Main flash page write protection register."]
    #[inline(always)]
    pub const fn pageprot(self, n: usize) -> crate::common::Reg<regs::Pageprot, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize + n * 4usize) as _) }
    }
    #[doc = "Program data register."]
    #[inline(always)]
    pub const fn data(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "STM32WL3 address register — XADDR is 10 bits (page 7-bit + row 3-bit) covering up to 128 pages, versus 11 bits on STM32WB09 (RM0511 §9.3.7)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Address(pub u32);
    impl Address {
        #[doc = "Flash column address offset, matching the row word count (RM0511 §9.3.7)."]
        #[must_use]
        #[inline(always)]
        pub const fn yaddr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Flash column address offset, matching the row word count (RM0511 §9.3.7)."]
        #[inline(always)]
        pub const fn set_yaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Flash row address — XADDR\\[9:3\\]
= page number (0..127), XADDR\\[2:0\\]
= row number (0..7)."]
        #[must_use]
        #[inline(always)]
        pub const fn xaddr(&self) -> u16 {
            let val = (self.0 >> 6usize) & 0x03ff;
            val as u16
        }
        #[doc = "Flash row address — XADDR\\[9:3\\]
= page number (0..127), XADDR\\[2:0\\]
= row number (0..7)."]
        #[inline(always)]
        pub const fn set_xaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 6usize)) | (((val as u32) & 0x03ff) << 6usize);
        }
    }
    impl Default for Address {
        #[inline(always)]
        fn default() -> Address {
            Address(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Address {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Address")
                .field("yaddr", &self.yaddr())
                .field("xaddr", &self.xaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Address {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Address {{ yaddr: {=u8:?}, xaddr: {=u16:?} }}",
                self.yaddr(),
                self.xaddr()
            )
        }
    }
    #[doc = "Command register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Command(pub u32);
    impl Command {
        #[doc = "Command opcode to launch an operation on the flash memory (may require ADDRESS and DATA to be set)."]
        #[must_use]
        #[inline(always)]
        pub const fn command(&self) -> super::vals::Command {
            let val = (self.0 >> 0usize) & 0xff;
            super::vals::Command::from_bits(val as u8)
        }
        #[doc = "Command opcode to launch an operation on the flash memory (may require ADDRESS and DATA to be set)."]
        #[inline(always)]
        pub const fn set_command(&mut self, val: super::vals::Command) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Command {
        #[inline(always)]
        fn default() -> Command {
            Command(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Command {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Command").field("command", &self.command()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Command {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Command {{ command: {:?} }}", self.command())
        }
    }
    #[doc = "STM32WL3 configuration register — WB0 CONFIG plus SLEEP_SM to let the flash enter a reduced-power sleep."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config(pub u32);
    impl Config {
        #[doc = "Bit to redirect boot area on SRAM0."]
        #[must_use]
        #[inline(always)]
        pub const fn remap(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Bit to redirect boot area on SRAM0."]
        #[inline(always)]
        pub const fn set_remap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Burst write control: 0 = allowed, 1 = forbidden."]
        #[must_use]
        #[inline(always)]
        pub const fn dis_group_write(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Burst write control: 0 = allowed, 1 = forbidden."]
        #[inline(always)]
        pub const fn set_dis_group_write(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Number of wait states to be inserted on flash read (AHB accesses)."]
        #[must_use]
        #[inline(always)]
        pub const fn wait_states(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x03;
            val as u8
        }
        #[doc = "Number of wait states to be inserted on flash read (AHB accesses)."]
        #[inline(always)]
        pub const fn set_wait_states(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val as u32) & 0x03) << 4usize);
        }
        #[doc = "Flash Sleep mode enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sleep_sm(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Flash Sleep mode enable."]
        #[inline(always)]
        pub const fn set_sleep_sm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for Config {
        #[inline(always)]
        fn default() -> Config {
            Config(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Config {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Config")
                .field("remap", &self.remap())
                .field("dis_group_write", &self.dis_group_write())
                .field("wait_states", &self.wait_states())
                .field("sleep_sm", &self.sleep_sm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Config {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Config {{ remap: {=bool:?}, dis_group_write: {=bool:?}, wait_states: {=u8:?}, sleep_sm: {=bool:?} }}",
                self.remap(),
                self.dis_group_write(),
                self.wait_states(),
                self.sleep_sm()
            )
        }
    }
    #[doc = "Interrupt mask register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Irqmask(pub u32);
    impl Irqmask {
        #[doc = "Command done mask."]
        #[must_use]
        #[inline(always)]
        pub const fn cmddonem(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Command done mask."]
        #[inline(always)]
        pub const fn set_cmddonem(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Command started mask."]
        #[must_use]
        #[inline(always)]
        pub const fn cmdstartm(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Command started mask."]
        #[inline(always)]
        pub const fn set_cmdstartm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Command error mask."]
        #[must_use]
        #[inline(always)]
        pub const fn cmderrm(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Command error mask."]
        #[inline(always)]
        pub const fn set_cmderrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Illegal command mask."]
        #[must_use]
        #[inline(always)]
        pub const fn illcmdm(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Illegal command mask."]
        #[inline(always)]
        pub const fn set_illcmdm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Mass read OK mask."]
        #[must_use]
        #[inline(always)]
        pub const fn readokm(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Mass read OK mask."]
        #[inline(always)]
        pub const fn set_readokm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Irqmask {
        #[inline(always)]
        fn default() -> Irqmask {
            Irqmask(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Irqmask {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Irqmask")
                .field("cmddonem", &self.cmddonem())
                .field("cmdstartm", &self.cmdstartm())
                .field("cmderrm", &self.cmderrm())
                .field("illcmdm", &self.illcmdm())
                .field("readokm", &self.readokm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Irqmask {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Irqmask {{ cmddonem: {=bool:?}, cmdstartm: {=bool:?}, cmderrm: {=bool:?}, illcmdm: {=bool:?}, readokm: {=bool:?} }}",
                self.cmddonem(),
                self.cmdstartm(),
                self.cmderrm(),
                self.illcmdm(),
                self.readokm()
            )
        }
    }
    #[doc = "Raw interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Irqraw(pub u32);
    impl Irqraw {
        #[doc = "Command done raw/unmasked interrupt status. This it is set once the requested command execution is completed. Cleared by writing 1."]
        #[must_use]
        #[inline(always)]
        pub const fn cmddone_ris(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Command done raw/unmasked interrupt status. This it is set once the requested command execution is completed. Cleared by writing 1."]
        #[inline(always)]
        pub const fn set_cmddone_ris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Command started raw/unmasked interrupt status. This bit is set once the requested command execution has started."]
        #[must_use]
        #[inline(always)]
        pub const fn cmdstart_ris(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Command started raw/unmasked interrupt status. This bit is set once the requested command execution has started."]
        #[inline(always)]
        pub const fn set_cmdstart_ris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Command error raw/unmasked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn cmderr_ris(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Command error raw/unmasked interrupt status."]
        #[inline(always)]
        pub const fn set_cmderr_ris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Illegal command raw/unmasked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn illcmd_ris(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Illegal command raw/unmasked interrupt status."]
        #[inline(always)]
        pub const fn set_illcmd_ris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Mass read OK raw/unmasked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn readok_ris(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Mass read OK raw/unmasked interrupt status."]
        #[inline(always)]
        pub const fn set_readok_ris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Irqraw {
        #[inline(always)]
        fn default() -> Irqraw {
            Irqraw(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Irqraw {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Irqraw")
                .field("cmddone_ris", &self.cmddone_ris())
                .field("cmdstart_ris", &self.cmdstart_ris())
                .field("cmderr_ris", &self.cmderr_ris())
                .field("illcmd_ris", &self.illcmd_ris())
                .field("readok_ris", &self.readok_ris())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Irqraw {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Irqraw {{ cmddone_ris: {=bool:?}, cmdstart_ris: {=bool:?}, cmderr_ris: {=bool:?}, illcmd_ris: {=bool:?}, readok_ris: {=bool:?} }}",
                self.cmddone_ris(),
                self.cmdstart_ris(),
                self.cmderr_ris(),
                self.illcmd_ris(),
                self.readok_ris()
            )
        }
    }
    #[doc = "Interrupt status register (masked)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Irqstat(pub u32);
    impl Irqstat {
        #[doc = "Command done masked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn cmddone_mis(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Command done masked interrupt status."]
        #[inline(always)]
        pub const fn set_cmddone_mis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Command started masked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn cmdstart_mis(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Command started masked interrupt status."]
        #[inline(always)]
        pub const fn set_cmdstart_mis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Command error masked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn cmderr_mis(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Command error masked interrupt status."]
        #[inline(always)]
        pub const fn set_cmderr_mis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Illegal command masked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn illcmd_mis(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Illegal command masked interrupt status."]
        #[inline(always)]
        pub const fn set_illcmd_mis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Mass read OK masked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn readok_mis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Mass read OK masked interrupt status."]
        #[inline(always)]
        pub const fn set_readok_mis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Irqstat {
        #[inline(always)]
        fn default() -> Irqstat {
            Irqstat(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Irqstat {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Irqstat")
                .field("cmddone_mis", &self.cmddone_mis())
                .field("cmdstart_mis", &self.cmdstart_mis())
                .field("cmderr_mis", &self.cmderr_mis())
                .field("illcmd_mis", &self.illcmd_mis())
                .field("readok_mis", &self.readok_mis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Irqstat {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Irqstat {{ cmddone_mis: {=bool:?}, cmdstart_mis: {=bool:?}, cmderr_mis: {=bool:?}, illcmd_mis: {=bool:?}, readok_mis: {=bool:?} }}",
                self.cmddone_mis(),
                self.cmdstart_mis(),
                self.cmderr_mis(),
                self.illcmd_mis(),
                self.readok_mis()
            )
        }
    }
    #[doc = "Mass-read LFSR signature register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lfsrval(pub u32);
    impl Lfsrval {
        #[doc = "Flash read data CRC signature."]
        #[must_use]
        #[inline(always)]
        pub const fn lfsrval(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Flash read data CRC signature."]
        #[inline(always)]
        pub const fn set_lfsrval(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Lfsrval {
        #[inline(always)]
        fn default() -> Lfsrval {
            Lfsrval(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lfsrval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lfsrval").field("lfsrval", &self.lfsrval()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lfsrval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lfsrval {{ lfsrval: {=u32:?} }}", self.lfsrval())
        }
    }
    #[doc = "STM32WL3 main flash page write protection register — two 16-bit segments per register, each with a 7-bit SIZE (page count) and a 7-bit OFFSET (first page), matching the 128-page maximum of STM32WL30/31/33 flash (RM0511 §9.4)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pageprot(pub u32);
    impl Pageprot {
        #[doc = "Segment size: number of 2-Kbyte pages to protect, including the starting page."]
        #[must_use]
        #[inline(always)]
        pub const fn size(&self, n: usize) -> u8 {
            assert!(n < 2usize);
            let offs = 0usize + n * 16usize;
            let val = (self.0 >> offs) & 0x7f;
            val as u8
        }
        #[doc = "Segment size: number of 2-Kbyte pages to protect, including the starting page."]
        #[inline(always)]
        pub const fn set_size(&mut self, n: usize, val: u8) {
            assert!(n < 2usize);
            let offs = 0usize + n * 16usize;
            self.0 = (self.0 & !(0x7f << offs)) | (((val as u32) & 0x7f) << offs);
        }
        #[doc = "Segment offset: first page included in the protection range. Value between 0 and 0x7F"]
        #[must_use]
        #[inline(always)]
        pub const fn offset(&self, n: usize) -> u8 {
            assert!(n < 2usize);
            let offs = 8usize + n * 16usize;
            let val = (self.0 >> offs) & 0x7f;
            val as u8
        }
        #[doc = "Segment offset: first page included in the protection range. Value between 0 and 0x7F"]
        #[inline(always)]
        pub const fn set_offset(&mut self, n: usize, val: u8) {
            assert!(n < 2usize);
            let offs = 8usize + n * 16usize;
            self.0 = (self.0 & !(0x7f << offs)) | (((val as u32) & 0x7f) << offs);
        }
    }
    impl Default for Pageprot {
        #[inline(always)]
        fn default() -> Pageprot {
            Pageprot(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pageprot {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pageprot")
                .field("size[0]", &self.size(0usize))
                .field("size[1]", &self.size(1usize))
                .field("offset[0]", &self.offset(0usize))
                .field("offset[1]", &self.offset(1usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pageprot {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pageprot {{ size[0]: {=u8:?}, size[1]: {=u8:?}, offset[0]: {=u8:?}, offset[1]: {=u8:?} }}",
                self.size(0usize),
                self.size(1usize),
                self.offset(0usize),
                self.offset(1usize)
            )
        }
    }
    #[doc = "STM32WL3 flash and RAM size register — narrower than the WB0 variant (FLASH_SIZE 16 bits, RAM_SIZE 1 bit) because WL3 ships up to 256 KB flash (WL33xC) and up to 32 KB SRAM (RM0511 §9.3.6)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Size(pub u32);
    impl Size {
        #[doc = "Last usable flash address in 32-bit-word format. 0x7FFF = 128 Kbytes."]
        #[must_use]
        #[inline(always)]
        pub const fn flash_size(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Last usable flash address in 32-bit-word format. 0x7FFF = 128 Kbytes."]
        #[inline(always)]
        pub const fn set_flash_size(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "RAM size selection: 0 = 16 KB (SRAM0 only), 1 = 32 KB (SRAM0 + SRAM1, STM32WL33xx only)."]
        #[must_use]
        #[inline(always)]
        pub const fn ram_size(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "RAM size selection: 0 = 16 KB (SRAM0 only), 1 = 32 KB (SRAM0 + SRAM1, STM32WL33xx only)."]
        #[inline(always)]
        pub const fn set_ram_size(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Flash memory protection: 0 = no key present, 1 = key present."]
        #[must_use]
        #[inline(always)]
        pub const fn flash_secure(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Flash memory protection: 0 = no key present, 1 = key present."]
        #[inline(always)]
        pub const fn set_flash_secure(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "SWD availability: 0 = SWD available, 1 = SWD disabled on the device."]
        #[must_use]
        #[inline(always)]
        pub const fn swd_disable(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "SWD availability: 0 = SWD available, 1 = SWD disabled on the device."]
        #[inline(always)]
        pub const fn set_swd_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Package size: 0b10 = 32-pin (QFN32), 0b11 = 48-pin (QFN48). WL3-only."]
        #[must_use]
        #[inline(always)]
        pub const fn pkg_size(&self) -> u8 {
            let val = (self.0 >> 21usize) & 0x03;
            val as u8
        }
        #[doc = "Package size: 0b10 = 32-pin (QFN32), 0b11 = 48-pin (QFN48). WL3-only."]
        #[inline(always)]
        pub const fn set_pkg_size(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 21usize)) | (((val as u32) & 0x03) << 21usize);
        }
    }
    impl Default for Size {
        #[inline(always)]
        fn default() -> Size {
            Size(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Size {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Size")
                .field("flash_size", &self.flash_size())
                .field("ram_size", &self.ram_size())
                .field("flash_secure", &self.flash_secure())
                .field("swd_disable", &self.swd_disable())
                .field("pkg_size", &self.pkg_size())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Size {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Size {{ flash_size: {=u16:?}, ram_size: {=bool:?}, flash_secure: {=bool:?}, swd_disable: {=bool:?}, pkg_size: {=u8:?} }}",
                self.flash_size(),
                self.ram_size(),
                self.flash_secure(),
                self.swd_disable(),
                self.pkg_size()
            )
        }
    }
}
pub mod vals {
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Command(u8);
    impl Command {
        #[doc = "Erase the page defined by ADDRESS."]
        pub const Erase: Self = Self(0x11);
        #[doc = "Mass erase of the main flash memory."]
        pub const Masserase: Self = Self(0x22);
        #[doc = "Program one location (defined by DATA0 and ADDRESS)."]
        pub const Write: Self = Self(0x33);
        #[doc = "Read all locations and compare with DATA0 or produce the LFSR signature."]
        pub const Massread: Self = Self(0x55);
        #[doc = "Put the flash in sleep mode."]
        pub const Sleep: Self = Self(0xaa);
        #[doc = "Get the flash out of sleep mode."]
        pub const Wakeup: Self = Self(0xbb);
        #[doc = "Program 4 locations (ADDRESS to ADDRESS+3) with DATA0 to DATA3."]
        pub const Burstwrite: Self = Self(0xcc);
        #[doc = "Program the user OTP area."]
        pub const Otpwrite: Self = Self(0xee);
        #[doc = "Write the customer key used to protect the main flash."]
        pub const Keywrite: Self = Self(0xff);
    }
    impl Command {
        pub const fn from_bits(val: u8) -> Command {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Command {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x11 => f.write_str("Erase"),
                0x22 => f.write_str("Masserase"),
                0x33 => f.write_str("Write"),
                0x55 => f.write_str("Massread"),
                0xaa => f.write_str("Sleep"),
                0xbb => f.write_str("Wakeup"),
                0xcc => f.write_str("Burstwrite"),
                0xee => f.write_str("Otpwrite"),
                0xff => f.write_str("Keywrite"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Command {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x11 => defmt::write!(f, "Erase"),
                0x22 => defmt::write!(f, "Masserase"),
                0x33 => defmt::write!(f, "Write"),
                0x55 => defmt::write!(f, "Massread"),
                0xaa => defmt::write!(f, "Sleep"),
                0xbb => defmt::write!(f, "Wakeup"),
                0xcc => defmt::write!(f, "Burstwrite"),
                0xee => defmt::write!(f, "Otpwrite"),
                0xff => defmt::write!(f, "Keywrite"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for Command {
        #[inline(always)]
        fn from(val: u8) -> Command {
            Command::from_bits(val)
        }
    }
    impl From<Command> for u8 {
        #[inline(always)]
        fn from(val: Command) -> u8 {
            Command::to_bits(val)
        }
    }
}
