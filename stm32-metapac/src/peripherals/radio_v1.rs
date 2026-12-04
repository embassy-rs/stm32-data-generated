#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Radio {
    ptr: *mut u8,
}
unsafe impl Send for Radio {}
unsafe impl Sync for Radio {}
impl Radio {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Bluetooth LE Access Address byte n (AA0_DIG_USR..AA3_DIG_USR). Index 0 holds AA\\[7:0\\]
(least significant byte), index 3 holds AA\\[31:24\\]."]
    #[inline(always)]
    pub const fn aa_dig_usr(self, n: usize) -> crate::common::Reg<regs::AaDigUsr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "DEM_MOD_DIG_USR register."]
    #[inline(always)]
    pub const fn dem_mod_dig_usr(self) -> crate::common::Reg<regs::DemModDigUsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "RADIO_FSM_USR register."]
    #[inline(always)]
    pub const fn radio_fsm_usr(self) -> crate::common::Reg<regs::RadioFsmUsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "PHYCTRL_DIG_USR register."]
    #[inline(always)]
    pub const fn phyctrl_dig_usr(self) -> crate::common::Reg<regs::PhyctrlDigUsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "AFC0_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn afc0_dig_eng(self) -> crate::common::Reg<regs::Afc0DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "AFC1_DIG_ENG register."]
    #[inline(always)]
    pub const fn afc1_dig_eng(self) -> crate::common::Reg<regs::Afc1DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "AFC2_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn afc2_dig_eng(self) -> crate::common::Reg<regs::Afc2DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "AFC3_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn afc3_dig_eng(self) -> crate::common::Reg<regs::Afc3DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "CR0_DIG_ENG register."]
    #[inline(always)]
    pub const fn cr0_dig_eng(self) -> crate::common::Reg<regs::Cr0DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "CR0_LR register."]
    #[inline(always)]
    pub const fn cr0_lr(self) -> crate::common::Reg<regs::Cr0Lr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "VIT_CONF_DIG_ENG register."]
    #[inline(always)]
    pub const fn vit_conf_dig_eng(self) -> crate::common::Reg<regs::VitConfDigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "LR_PD_THR_DIG_ENG register."]
    #[inline(always)]
    pub const fn lr_pd_thr_dig_eng(self) -> crate::common::Reg<regs::LrPdThrDigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "LR_RSSI_THR_DIG_ENG register."]
    #[inline(always)]
    pub const fn lr_rssi_thr_dig_eng(self) -> crate::common::Reg<regs::LrRssiThrDigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "LR_AAC_THR_DIG_ENG register."]
    #[inline(always)]
    pub const fn lr_aac_thr_dig_eng(self) -> crate::common::Reg<regs::LrAacThrDigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x8cusize) as _) }
    }
    #[doc = "SYNTHCAL0_DIG_ENG register (not on STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn synthcal0_dig_eng(self) -> crate::common::Reg<regs::Synthcal0DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa8usize) as _) }
    }
    #[doc = "DTB0_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn dtb0_dig_eng(self) -> crate::common::Reg<regs::Dtb0DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xdcusize) as _) }
    }
    #[doc = "DTB5_DIG_ENG register."]
    #[inline(always)]
    pub const fn dtb5_dig_eng(self) -> crate::common::Reg<regs::Dtb5DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf0usize) as _) }
    }
    #[doc = "MOD0_DIG_TST register (test register, documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn mod0_dig_tst(self) -> crate::common::Reg<regs::Mod0DigTst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0134usize) as _) }
    }
    #[doc = "MOD1_DIG_TST register (test register, documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn mod1_dig_tst(self) -> crate::common::Reg<regs::Mod1DigTst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0138usize) as _) }
    }
    #[doc = "MOD2_DIG_TST register (test register, documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn mod2_dig_tst(self) -> crate::common::Reg<regs::Mod2DigTst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x013cusize) as _) }
    }
    #[doc = "MOD3_DIG_TST register (test register, documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn mod3_dig_tst(self) -> crate::common::Reg<regs::Mod3DigTst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0140usize) as _) }
    }
    #[doc = "RXADC_ANA_USR register."]
    #[inline(always)]
    pub const fn rxadc_ana_usr(self) -> crate::common::Reg<regs::RxadcAnaUsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0148usize) as _) }
    }
    #[doc = "LDO_ANA_ENG register."]
    #[inline(always)]
    pub const fn ldo_ana_eng(self) -> crate::common::Reg<regs::LdoAnaEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0154usize) as _) }
    }
    #[doc = "CBIAS0_ANA_ENG register."]
    #[inline(always)]
    pub const fn cbias0_ana_eng(self) -> crate::common::Reg<regs::Cbias0AnaEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0174usize) as _) }
    }
    #[doc = "CBIAS1_ANA_ENG register."]
    #[inline(always)]
    pub const fn cbias1_ana_eng(self) -> crate::common::Reg<regs::Cbias1AnaEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0178usize) as _) }
    }
    #[doc = "CBIAS_ANA_TEST register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn cbias_ana_test(self) -> crate::common::Reg<regs::CbiasAnaTest, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x017cusize) as _) }
    }
    #[doc = "SYNTHCAL0_DIG_OUT register."]
    #[inline(always)]
    pub const fn synthcal0_dig_out(self) -> crate::common::Reg<regs::Synthcal0DigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize) as _) }
    }
    #[doc = "SYNTHCAL1_DIG_OUT register."]
    #[inline(always)]
    pub const fn synthcal1_dig_out(self) -> crate::common::Reg<regs::Synthcal1DigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0184usize) as _) }
    }
    #[doc = "SYNTHCAL2_DIG_OUT register."]
    #[inline(always)]
    pub const fn synthcal2_dig_out(self) -> crate::common::Reg<regs::Synthcal2DigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0188usize) as _) }
    }
    #[doc = "SYNTHCAL3_DIG_OUT register."]
    #[inline(always)]
    pub const fn synthcal3_dig_out(self) -> crate::common::Reg<regs::Synthcal3DigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x018cusize) as _) }
    }
    #[doc = "SYNTHCAL4_DIG_OUT register."]
    #[inline(always)]
    pub const fn synthcal4_dig_out(self) -> crate::common::Reg<regs::Synthcal4DigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0190usize) as _) }
    }
    #[doc = "SYNTHCAL5_DIG_OUT register."]
    #[inline(always)]
    pub const fn synthcal5_dig_out(self) -> crate::common::Reg<regs::Synthcal5DigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0194usize) as _) }
    }
    #[doc = "FSM_STATUS_DIG_OUT register."]
    #[inline(always)]
    pub const fn fsm_status_dig_out(self) -> crate::common::Reg<regs::FsmStatusDigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0198usize) as _) }
    }
    #[doc = "RSSI0_DIG_OUT register."]
    #[inline(always)]
    pub const fn rssi0_dig_out(self) -> crate::common::Reg<regs::Rssi0DigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01a4usize) as _) }
    }
    #[doc = "RSSI1_DIG_OUT register."]
    #[inline(always)]
    pub const fn rssi1_dig_out(self) -> crate::common::Reg<regs::Rssi1DigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01a8usize) as _) }
    }
    #[doc = "AGC_DIG_OUT register."]
    #[inline(always)]
    pub const fn agc_dig_out(self) -> crate::common::Reg<regs::AgcDigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01acusize) as _) }
    }
    #[doc = "DEMOD_DIG_OUT register."]
    #[inline(always)]
    pub const fn demod_dig_out(self) -> crate::common::Reg<regs::DemodDigOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01b0usize) as _) }
    }
    #[doc = "AGC0_ANA_TST register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc0_ana_tst(self) -> crate::common::Reg<regs::Agc0AnaTst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01b4usize) as _) }
    }
    #[doc = "AGC1_ANA_TST register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc1_ana_tst(self) -> crate::common::Reg<regs::Agc1AnaTst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01b8usize) as _) }
    }
    #[doc = "AGC2_ANA_TST register."]
    #[inline(always)]
    pub const fn agc2_ana_tst(self) -> crate::common::Reg<regs::Agc2AnaTst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01bcusize) as _) }
    }
    #[doc = "AGC0_DIG_ENG register."]
    #[inline(always)]
    pub const fn agc0_dig_eng(self) -> crate::common::Reg<regs::Agc0DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01c0usize) as _) }
    }
    #[doc = "AGC1_DIG_ENG register."]
    #[inline(always)]
    pub const fn agc1_dig_eng(self) -> crate::common::Reg<regs::Agc1DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01c4usize) as _) }
    }
    #[doc = "AGC2_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc2_dig_eng(self) -> crate::common::Reg<regs::Agc2DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01c8usize) as _) }
    }
    #[doc = "AGC3_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc3_dig_eng(self) -> crate::common::Reg<regs::Agc3DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01ccusize) as _) }
    }
    #[doc = "AGC4_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc4_dig_eng(self) -> crate::common::Reg<regs::Agc4DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01d0usize) as _) }
    }
    #[doc = "AGC5_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc5_dig_eng(self) -> crate::common::Reg<regs::Agc5DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01d4usize) as _) }
    }
    #[doc = "AGC6_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc6_dig_eng(self) -> crate::common::Reg<regs::Agc6DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01d8usize) as _) }
    }
    #[doc = "AGC7_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc7_dig_eng(self) -> crate::common::Reg<regs::Agc7DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01dcusize) as _) }
    }
    #[doc = "AGC8_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc8_dig_eng(self) -> crate::common::Reg<regs::Agc8DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01e0usize) as _) }
    }
    #[doc = "AGC9_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc9_dig_eng(self) -> crate::common::Reg<regs::Agc9DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01e4usize) as _) }
    }
    #[doc = "Attenuation mapping for AGC step n (AGC10_DIG_ENG..AGC19_DIG_ENG)."]
    #[inline(always)]
    pub const fn agc_step_dig_eng(self, n: usize) -> crate::common::Reg<regs::AgcStepDigEng, crate::common::RW> {
        assert!(n < 10usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01e8usize + n * 4usize) as _) }
    }
    #[doc = "AGC20_DIG_ENG register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn agc20_dig_eng(self) -> crate::common::Reg<regs::Agc20DigEng, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0210usize) as _) }
    }
    #[doc = "RXADC_HW_TRIM_OUT register."]
    #[inline(always)]
    pub const fn rxadc_hw_trim_out(self) -> crate::common::Reg<regs::RxadcHwTrimOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0224usize) as _) }
    }
    #[doc = "CBIAS0_HW_TRIM_OUT register."]
    #[inline(always)]
    pub const fn cbias0_hw_trim_out(self) -> crate::common::Reg<regs::Cbias0HwTrimOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0228usize) as _) }
    }
    #[doc = "CBIAS1_HW_TRIM_OUT register (documented only for STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn cbias1_hw_trim_out(self) -> crate::common::Reg<regs::Cbias1HwTrimOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x022cusize) as _) }
    }
    #[doc = "AGC_HW_TRIM_OUT register."]
    #[inline(always)]
    pub const fn agc_hw_trim_out(self) -> crate::common::Reg<regs::AgcHwTrimOut, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0230usize) as _) }
    }
    #[doc = "ANTSW0_DIG_USR register (not on STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn antsw0_dig_usr(self) -> crate::common::Reg<regs::Antsw0DigUsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0240usize) as _) }
    }
    #[doc = "ANTSW1_DIG_USR register (not on STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn antsw1_dig_usr(self) -> crate::common::Reg<regs::Antsw1DigUsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0244usize) as _) }
    }
    #[doc = "ANTSW2_DIG_USR register (not on STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn antsw2_dig_usr(self) -> crate::common::Reg<regs::Antsw2DigUsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0248usize) as _) }
    }
    #[doc = "ANTSW3_DIG_USR register (not on STM32WB06/WB07)."]
    #[inline(always)]
    pub const fn antsw3_dig_usr(self) -> crate::common::Reg<regs::Antsw3DigUsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x024cusize) as _) }
    }
}
pub mod regs {
    #[doc = "AAn_DIG_USR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AaDigUsr(pub u32);
    impl AaDigUsr {
        #[doc = "Access Address byte n (AA\\[8n+7:8n\\])."]
        #[must_use]
        #[inline(always)]
        pub const fn aa(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Access Address byte n (AA\\[8n+7:8n\\])."]
        #[inline(always)]
        pub const fn set_aa(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for AaDigUsr {
        #[inline(always)]
        fn default() -> AaDigUsr {
            AaDigUsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for AaDigUsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("AaDigUsr").field("aa", &self.aa()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for AaDigUsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "AaDigUsr {{ aa: {=u8:?} }}", self.aa())
        }
    }
    #[doc = "AFC0_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Afc0DigEng(pub u32);
    impl Afc0DigEng {
        #[doc = "Gain of the AFC loop after AA detection, 2^-(AFC_GAIN_AFTER)."]
        #[must_use]
        #[inline(always)]
        pub const fn afc_gain_after(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Gain of the AFC loop after AA detection, 2^-(AFC_GAIN_AFTER)."]
        #[inline(always)]
        pub const fn set_afc_gain_after(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Gain of the AFC loop before AA detection, 2^-(AFC_GAIN_BEFORE)."]
        #[must_use]
        #[inline(always)]
        pub const fn afc_gain_before(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Gain of the AFC loop before AA detection, 2^-(AFC_GAIN_BEFORE)."]
        #[inline(always)]
        pub const fn set_afc_gain_before(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Afc0DigEng {
        #[inline(always)]
        fn default() -> Afc0DigEng {
            Afc0DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Afc0DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Afc0DigEng")
                .field("afc_gain_after", &self.afc_gain_after())
                .field("afc_gain_before", &self.afc_gain_before())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Afc0DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Afc0DigEng {{ afc_gain_after: {=u8:?}, afc_gain_before: {=u8:?} }}",
                self.afc_gain_after(),
                self.afc_gain_before()
            )
        }
    }
    #[doc = "AFC1_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Afc1DigEng(pub u32);
    impl Afc1DigEng {
        #[doc = "Set the decay factor of the AFC loop after Access Address detection."]
        #[must_use]
        #[inline(always)]
        pub const fn afc_delay_after(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Set the decay factor of the AFC loop after Access Address detection."]
        #[inline(always)]
        pub const fn set_afc_delay_after(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Set the decay factor of the AFC loop before Access Address detection."]
        #[must_use]
        #[inline(always)]
        pub const fn afc_delay_before(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Set the decay factor of the AFC loop before Access Address detection."]
        #[inline(always)]
        pub const fn set_afc_delay_before(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Afc1DigEng {
        #[inline(always)]
        fn default() -> Afc1DigEng {
            Afc1DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Afc1DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Afc1DigEng")
                .field("afc_delay_after", &self.afc_delay_after())
                .field("afc_delay_before", &self.afc_delay_before())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Afc1DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Afc1DigEng {{ afc_delay_after: {=u8:?}, afc_delay_before: {=u8:?} }}",
                self.afc_delay_after(),
                self.afc_delay_before()
            )
        }
    }
    #[doc = "AFC2_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Afc2DigEng(pub u32);
    impl Afc2DigEng {
        #[doc = "Max. (absolute value) of frequency correction."]
        #[must_use]
        #[inline(always)]
        pub const fn afc_freq_limit(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Max. (absolute value) of frequency correction."]
        #[inline(always)]
        pub const fn set_afc_freq_limit(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "AFC loop enable."]
        #[must_use]
        #[inline(always)]
        pub const fn afc_enable(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "AFC loop enable."]
        #[inline(always)]
        pub const fn set_afc_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Afc2DigEng {
        #[inline(always)]
        fn default() -> Afc2DigEng {
            Afc2DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Afc2DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Afc2DigEng")
                .field("afc_freq_limit", &self.afc_freq_limit())
                .field("afc_enable", &self.afc_enable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Afc2DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Afc2DigEng {{ afc_freq_limit: {=u8:?}, afc_enable: {=bool:?} }}",
                self.afc_freq_limit(),
                self.afc_enable()
            )
        }
    }
    #[doc = "AFC3_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Afc3DigEng(pub u32);
    impl Afc3DigEng {
        #[doc = "Max. difference allowed on the min./max. peak detectors. Values above this limit are interpreted as noise and the current min./max. trackers are reset."]
        #[must_use]
        #[inline(always)]
        pub const fn afc_minmax_limit(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Max. difference allowed on the min./max. peak detectors. Values above this limit are interpreted as noise and the current min./max. trackers are reset."]
        #[inline(always)]
        pub const fn set_afc_minmax_limit(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Afc3DigEng {
        #[inline(always)]
        fn default() -> Afc3DigEng {
            Afc3DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Afc3DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Afc3DigEng")
                .field("afc_minmax_limit", &self.afc_minmax_limit())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Afc3DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Afc3DigEng {{ afc_minmax_limit: {=u8:?} }}", self.afc_minmax_limit())
        }
    }
    #[doc = "AGC0_ANA_TST register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc0AnaTst(pub u32);
    impl Agc0AnaTst {
        #[doc = "Selection. 0: normal mode, 1: forced by this register (test mode)."]
        #[must_use]
        #[inline(always)]
        pub const fn agc0_ana_tst_sel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Selection. 0: normal mode, 1: forced by this register (test mode)."]
        #[inline(always)]
        pub const fn set_agc0_ana_tst_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "AGC on antenna."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_ant(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x07;
            val as u8
        }
        #[doc = "AGC on antenna."]
        #[inline(always)]
        pub const fn set_agc_ant(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
        }
        #[doc = "AGC on LNA."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_lna(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "AGC on LNA."]
        #[inline(always)]
        pub const fn set_agc_lna(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Agc0AnaTst {
        #[inline(always)]
        fn default() -> Agc0AnaTst {
            Agc0AnaTst(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc0AnaTst {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc0AnaTst")
                .field("agc0_ana_tst_sel", &self.agc0_ana_tst_sel())
                .field("agc_ant", &self.agc_ant())
                .field("agc_lna", &self.agc_lna())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc0AnaTst {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc0AnaTst {{ agc0_ana_tst_sel: {=bool:?}, agc_ant: {=u8:?}, agc_lna: {=bool:?} }}",
                self.agc0_ana_tst_sel(),
                self.agc_ant(),
                self.agc_lna()
            )
        }
    }
    #[doc = "AGC0_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc0DigEng(pub u32);
    impl Agc0DigEng {
        #[doc = "High AGC threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_thr_high(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "High AGC threshold."]
        #[inline(always)]
        pub const fn set_agc_thr_high(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Enable AGC."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_enable(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Enable AGC."]
        #[inline(always)]
        pub const fn set_agc_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for Agc0DigEng {
        #[inline(always)]
        fn default() -> Agc0DigEng {
            Agc0DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc0DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc0DigEng")
                .field("agc_thr_high", &self.agc_thr_high())
                .field("agc_enable", &self.agc_enable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc0DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc0DigEng {{ agc_thr_high: {=u8:?}, agc_enable: {=bool:?} }}",
                self.agc_thr_high(),
                self.agc_enable()
            )
        }
    }
    #[doc = "AGC1_ANA_TST register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc1AnaTst(pub u32);
    impl Agc1AnaTst {
        #[doc = "Selection. 0: normal mode, 1: forced by this register (test mode)."]
        #[must_use]
        #[inline(always)]
        pub const fn agc1_ana_tst_sel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Selection. 0: normal mode, 1: forced by this register (test mode)."]
        #[inline(always)]
        pub const fn set_agc1_ana_tst_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "AGC on IF ATT."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_ifatt(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x1f;
            val as u8
        }
        #[doc = "AGC on IF ATT."]
        #[inline(always)]
        pub const fn set_agc_ifatt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 1usize)) | (((val as u32) & 0x1f) << 1usize);
        }
    }
    impl Default for Agc1AnaTst {
        #[inline(always)]
        fn default() -> Agc1AnaTst {
            Agc1AnaTst(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc1AnaTst {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc1AnaTst")
                .field("agc1_ana_tst_sel", &self.agc1_ana_tst_sel())
                .field("agc_ifatt", &self.agc_ifatt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc1AnaTst {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc1AnaTst {{ agc1_ana_tst_sel: {=bool:?}, agc_ifatt: {=u8:?} }}",
                self.agc1_ana_tst_sel(),
                self.agc_ifatt()
            )
        }
    }
    #[doc = "AGC1_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc1DigEng(pub u32);
    impl Agc1DigEng {
        #[doc = "Low threshold for 6dB steps."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_thr_low_6(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Low threshold for 6dB steps."]
        #[inline(always)]
        pub const fn set_agc_thr_low_6(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "AGC locks when level is steady between high threshold and lock threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_autolock(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "AGC locks when level is steady between high threshold and lock threshold."]
        #[inline(always)]
        pub const fn set_agc_autolock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "AGC locks when Access Address is detected (recommended)."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_lock_sync(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "AGC locks when Access Address is detected (recommended)."]
        #[inline(always)]
        pub const fn set_agc_lock_sync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Agc1DigEng {
        #[inline(always)]
        fn default() -> Agc1DigEng {
            Agc1DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc1DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc1DigEng")
                .field("agc_thr_low_6", &self.agc_thr_low_6())
                .field("agc_autolock", &self.agc_autolock())
                .field("agc_lock_sync", &self.agc_lock_sync())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc1DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc1DigEng {{ agc_thr_low_6: {=u8:?}, agc_autolock: {=bool:?}, agc_lock_sync: {=bool:?} }}",
                self.agc_thr_low_6(),
                self.agc_autolock(),
                self.agc_lock_sync()
            )
        }
    }
    #[doc = "AGC20_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc20DigEng(pub u32);
    impl Agc20DigEng {
        #[doc = "Gain compensation for I branch."]
        #[must_use]
        #[inline(always)]
        pub const fn i_gain_comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Gain compensation for I branch."]
        #[inline(always)]
        pub const fn set_i_gain_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Agc20DigEng {
        #[inline(always)]
        fn default() -> Agc20DigEng {
            Agc20DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc20DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc20DigEng")
                .field("i_gain_comp", &self.i_gain_comp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc20DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Agc20DigEng {{ i_gain_comp: {=u8:?} }}", self.i_gain_comp())
        }
    }
    #[doc = "AGC2_ANA_TST register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc2AnaTst(pub u32);
    impl Agc2AnaTst {
        #[doc = "Selection. 0: normal mode, the AGC antenna trimming value comes from the SoC (HW trimming), 1: test mode, the AGC antenna trimming value comes from AGC_ANTENNAE_USR_TRIM."]
        #[must_use]
        #[inline(always)]
        pub const fn agc2_ana_tst_sel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Selection. 0: normal mode, the AGC antenna trimming value comes from the SoC (HW trimming), 1: test mode, the AGC antenna trimming value comes from AGC_ANTENNAE_USR_TRIM."]
        #[inline(always)]
        pub const fn set_agc2_ana_tst_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "the AGC antenna trimming value ( when AGC2_ANA_TST_SEL = 1)."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_antennae_usr_trim(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x07;
            val as u8
        }
        #[doc = "the AGC antenna trimming value ( when AGC2_ANA_TST_SEL = 1)."]
        #[inline(always)]
        pub const fn set_agc_antennae_usr_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
        }
    }
    impl Default for Agc2AnaTst {
        #[inline(always)]
        fn default() -> Agc2AnaTst {
            Agc2AnaTst(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc2AnaTst {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc2AnaTst")
                .field("agc2_ana_tst_sel", &self.agc2_ana_tst_sel())
                .field("agc_antennae_usr_trim", &self.agc_antennae_usr_trim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc2AnaTst {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc2AnaTst {{ agc2_ana_tst_sel: {=bool:?}, agc_antennae_usr_trim: {=u8:?} }}",
                self.agc2_ana_tst_sel(),
                self.agc_antennae_usr_trim()
            )
        }
    }
    #[doc = "AGC2_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc2DigEng(pub u32);
    impl Agc2DigEng {
        #[doc = "Low AGC threshold for 12 dB steps."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_thr_low_12(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Low AGC threshold for 12 dB steps."]
        #[inline(always)]
        pub const fn set_agc_thr_low_12(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
    }
    impl Default for Agc2DigEng {
        #[inline(always)]
        fn default() -> Agc2DigEng {
            Agc2DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc2DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc2DigEng")
                .field("agc_thr_low_12", &self.agc_thr_low_12())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc2DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Agc2DigEng {{ agc_thr_low_12: {=u8:?} }}", self.agc_thr_low_12())
        }
    }
    #[doc = "AGC3_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc3DigEng(pub u32);
    impl Agc3DigEng {
        #[doc = "Threshold for autolock."]
        #[must_use]
        #[inline(always)]
        pub const fn autolock_thr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Threshold for autolock."]
        #[inline(always)]
        pub const fn set_autolock_thr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
    }
    impl Default for Agc3DigEng {
        #[inline(always)]
        fn default() -> Agc3DigEng {
            Agc3DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc3DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc3DigEng")
                .field("autolock_thr", &self.autolock_thr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc3DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Agc3DigEng {{ autolock_thr: {=u8:?} }}", self.autolock_thr())
        }
    }
    #[doc = "AGC4_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc4DigEng(pub u32);
    impl Agc4DigEng {
        #[doc = "AGC hold time for fast transitions."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_hold_time_fast(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "AGC hold time for fast transitions."]
        #[inline(always)]
        pub const fn set_agc_hold_time_fast(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "AGC hold time for slow transitions."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_hold_time_slow(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "AGC hold time for slow transitions."]
        #[inline(always)]
        pub const fn set_agc_hold_time_slow(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Agc4DigEng {
        #[inline(always)]
        fn default() -> Agc4DigEng {
            Agc4DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc4DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc4DigEng")
                .field("agc_hold_time_fast", &self.agc_hold_time_fast())
                .field("agc_hold_time_slow", &self.agc_hold_time_slow())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc4DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc4DigEng {{ agc_hold_time_fast: {=u8:?}, agc_hold_time_slow: {=u8:?} }}",
                self.agc_hold_time_fast(),
                self.agc_hold_time_slow()
            )
        }
    }
    #[doc = "AGC5_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc5DigEng(pub u32);
    impl Agc5DigEng {
        #[doc = "Measurement time."]
        #[must_use]
        #[inline(always)]
        pub const fn t_meas(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Measurement time."]
        #[inline(always)]
        pub const fn set_t_meas(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Duration for AGC initial wait phase."]
        #[must_use]
        #[inline(always)]
        pub const fn t_int(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Duration for AGC initial wait phase."]
        #[inline(always)]
        pub const fn set_t_int(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Agc5DigEng {
        #[inline(always)]
        fn default() -> Agc5DigEng {
            Agc5DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc5DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc5DigEng")
                .field("t_meas", &self.t_meas())
                .field("t_int", &self.t_int())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc5DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc5DigEng {{ t_meas: {=u8:?}, t_int: {=u8:?} }}",
                self.t_meas(),
                self.t_int()
            )
        }
    }
    #[doc = "AGC6_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc6DigEng(pub u32);
    impl Agc6DigEng {
        #[doc = "Hold time selection, bits 10:4."]
        #[must_use]
        #[inline(always)]
        pub const fn hold_time_sel_10_4(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Hold time selection, bits 10:4."]
        #[inline(always)]
        pub const fn set_hold_time_sel_10_4(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
    }
    impl Default for Agc6DigEng {
        #[inline(always)]
        fn default() -> Agc6DigEng {
            Agc6DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc6DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc6DigEng")
                .field("hold_time_sel_10_4", &self.hold_time_sel_10_4())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc6DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc6DigEng {{ hold_time_sel_10_4: {=u8:?} }}",
                self.hold_time_sel_10_4()
            )
        }
    }
    #[doc = "AGC7_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc7DigEng(pub u32);
    impl Agc7DigEng {
        #[doc = "Low threshold selection, bits 10:4."]
        #[must_use]
        #[inline(always)]
        pub const fn th_low_sel_10_4(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Low threshold selection, bits 10:4."]
        #[inline(always)]
        pub const fn set_th_low_sel_10_4(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
    }
    impl Default for Agc7DigEng {
        #[inline(always)]
        fn default() -> Agc7DigEng {
            Agc7DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc7DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc7DigEng")
                .field("th_low_sel_10_4", &self.th_low_sel_10_4())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc7DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Agc7DigEng {{ th_low_sel_10_4: {=u8:?} }}", self.th_low_sel_10_4())
        }
    }
    #[doc = "AGC8_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc8DigEng(pub u32);
    impl Agc8DigEng {
        #[doc = "Hold time selection, bits 3:0."]
        #[must_use]
        #[inline(always)]
        pub const fn hold_time_sel_3_0(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Hold time selection, bits 3:0."]
        #[inline(always)]
        pub const fn set_hold_time_sel_3_0(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Low threshold selection, bits 3:0."]
        #[must_use]
        #[inline(always)]
        pub const fn th_low_sel_3_0(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Low threshold selection, bits 3:0."]
        #[inline(always)]
        pub const fn set_th_low_sel_3_0(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Agc8DigEng {
        #[inline(always)]
        fn default() -> Agc8DigEng {
            Agc8DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc8DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc8DigEng")
                .field("hold_time_sel_3_0", &self.hold_time_sel_3_0())
                .field("th_low_sel_3_0", &self.th_low_sel_3_0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc8DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc8DigEng {{ hold_time_sel_3_0: {=u8:?}, th_low_sel_3_0: {=u8:?} }}",
                self.hold_time_sel_3_0(),
                self.th_low_sel_3_0()
            )
        }
    }
    #[doc = "AGC9_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Agc9DigEng(pub u32);
    impl Agc9DigEng {
        #[doc = "Initial AGC value."]
        #[must_use]
        #[inline(always)]
        pub const fn start_seq(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Initial AGC value."]
        #[inline(always)]
        pub const fn set_start_seq(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Maximum value for the AGC value."]
        #[must_use]
        #[inline(always)]
        pub const fn max_seq(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Maximum value for the AGC value."]
        #[inline(always)]
        pub const fn set_max_seq(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Agc9DigEng {
        #[inline(always)]
        fn default() -> Agc9DigEng {
            Agc9DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Agc9DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Agc9DigEng")
                .field("start_seq", &self.start_seq())
                .field("max_seq", &self.max_seq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Agc9DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Agc9DigEng {{ start_seq: {=u8:?}, max_seq: {=u8:?} }}",
                self.start_seq(),
                self.max_seq()
            )
        }
    }
    #[doc = "AGC_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AgcDigOut(pub u32);
    impl AgcDigOut {
        #[doc = "AGC attenuation value."]
        #[must_use]
        #[inline(always)]
        pub const fn agc_att_out(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "AGC attenuation value."]
        #[inline(always)]
        pub const fn set_agc_att_out(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for AgcDigOut {
        #[inline(always)]
        fn default() -> AgcDigOut {
            AgcDigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for AgcDigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("AgcDigOut")
                .field("agc_att_out", &self.agc_att_out())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for AgcDigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "AgcDigOut {{ agc_att_out: {=u8:?} }}", self.agc_att_out())
        }
    }
    #[doc = "AGC_HW_TRIM_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AgcHwTrimOut(pub u32);
    impl AgcHwTrimOut {
        #[doc = "AGC trim value (provided by the HW trimming, automatically loaded on POR)."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_agc_antennae_trim(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x07;
            val as u8
        }
        #[doc = "AGC trim value (provided by the HW trimming, automatically loaded on POR)."]
        #[inline(always)]
        pub const fn set_hw_agc_antennae_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
        }
    }
    impl Default for AgcHwTrimOut {
        #[inline(always)]
        fn default() -> AgcHwTrimOut {
            AgcHwTrimOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for AgcHwTrimOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("AgcHwTrimOut")
                .field("hw_agc_antennae_trim", &self.hw_agc_antennae_trim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for AgcHwTrimOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "AgcHwTrimOut {{ hw_agc_antennae_trim: {=u8:?} }}",
                self.hw_agc_antennae_trim()
            )
        }
    }
    #[doc = "AGC1n_DIG_ENG register, mapping for AGC step n."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AgcStepDigEng(pub u32);
    impl AgcStepDigEng {
        #[doc = "Attenuation at IF level for the AGC step. The RMs of STM32WB05/WB06/WB07 document bits 5:0 as a single ATT_n\\[5:0\\]
field."]
        #[must_use]
        #[inline(always)]
        pub const fn att_if(&self) -> super::vals::AttIf {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::AttIf::from_bits(val as u8)
        }
        #[doc = "Attenuation at IF level for the AGC step. The RMs of STM32WB05/WB06/WB07 document bits 5:0 as a single ATT_n\\[5:0\\]
field."]
        #[inline(always)]
        pub const fn set_att_if(&mut self, val: super::vals::AttIf) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Attenuation at LNA level for the AGC step (0: 0 dB, 1: -6 dB). The RMs of STM32WB05/WB06/WB07 document bits 5:0 as a single ATT_n\\[5:0\\]
field."]
        #[must_use]
        #[inline(always)]
        pub const fn att_lna(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Attenuation at LNA level for the AGC step (0: 0 dB, 1: -6 dB). The RMs of STM32WB05/WB06/WB07 document bits 5:0 as a single ATT_n\\[5:0\\]
field."]
        #[inline(always)]
        pub const fn set_att_lna(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Attenuation at antenna level for the AGC step. The RMs of STM32WB05/WB06/WB07 document bits 5:0 as a single ATT_n\\[5:0\\]
field."]
        #[must_use]
        #[inline(always)]
        pub const fn att_ant(&self) -> super::vals::AttAnt {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::AttAnt::from_bits(val as u8)
        }
        #[doc = "Attenuation at antenna level for the AGC step. The RMs of STM32WB05/WB06/WB07 document bits 5:0 as a single ATT_n\\[5:0\\]
field."]
        #[inline(always)]
        pub const fn set_att_ant(&mut self, val: super::vals::AttAnt) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
    }
    impl Default for AgcStepDigEng {
        #[inline(always)]
        fn default() -> AgcStepDigEng {
            AgcStepDigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for AgcStepDigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("AgcStepDigEng")
                .field("att_if", &self.att_if())
                .field("att_lna", &self.att_lna())
                .field("att_ant", &self.att_ant())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for AgcStepDigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "AgcStepDigEng {{ att_if: {:?}, att_lna: {=bool:?}, att_ant: {:?} }}",
                self.att_if(),
                self.att_lna(),
                self.att_ant()
            )
        }
    }
    #[doc = "ANTSW0_DIG_USR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Antsw0DigUsr(pub u32);
    impl Antsw0DigUsr {
        #[doc = "specifies the exact timing of the first I/Q sampling in the reference period. 8 bits on STM32WB05, 7 bits on STM32WB09."]
        #[must_use]
        #[inline(always)]
        pub const fn rx_time_to_sample(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "specifies the exact timing of the first I/Q sampling in the reference period. 8 bits on STM32WB05, 7 bits on STM32WB09."]
        #[inline(always)]
        pub const fn set_rx_time_to_sample(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Antsw0DigUsr {
        #[inline(always)]
        fn default() -> Antsw0DigUsr {
            Antsw0DigUsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Antsw0DigUsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Antsw0DigUsr")
                .field("rx_time_to_sample", &self.rx_time_to_sample())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Antsw0DigUsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Antsw0DigUsr {{ rx_time_to_sample: {=u8:?} }}",
                self.rx_time_to_sample()
            )
        }
    }
    #[doc = "ANTSW1_DIG_USR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Antsw1DigUsr(pub u32);
    impl Antsw1DigUsr {
        #[doc = "specifies the exact timing of the antenna switching at receiver level (in AoA). 8 bits on STM32WB05, 6 bits on STM32WB09."]
        #[must_use]
        #[inline(always)]
        pub const fn rx_time_to_switch(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "specifies the exact timing of the antenna switching at receiver level (in AoA). 8 bits on STM32WB05, 6 bits on STM32WB09."]
        #[inline(always)]
        pub const fn set_rx_time_to_switch(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Antsw1DigUsr {
        #[inline(always)]
        fn default() -> Antsw1DigUsr {
            Antsw1DigUsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Antsw1DigUsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Antsw1DigUsr")
                .field("rx_time_to_switch", &self.rx_time_to_switch())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Antsw1DigUsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Antsw1DigUsr {{ rx_time_to_switch: {=u8:?} }}",
                self.rx_time_to_switch()
            )
        }
    }
    #[doc = "ANTSW2_DIG_USR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Antsw2DigUsr(pub u32);
    impl Antsw2DigUsr {
        #[doc = "specifies the exact timing of the antenna switching during transmission at LE_1M baud rate (in AoD). 8 bits on STM32WB05, 7 bits on STM32WB09."]
        #[must_use]
        #[inline(always)]
        pub const fn tx_time_to_switch(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "specifies the exact timing of the antenna switching during transmission at LE_1M baud rate (in AoD). 8 bits on STM32WB05, 7 bits on STM32WB09."]
        #[inline(always)]
        pub const fn set_tx_time_to_switch(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Antsw2DigUsr {
        #[inline(always)]
        fn default() -> Antsw2DigUsr {
            Antsw2DigUsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Antsw2DigUsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Antsw2DigUsr")
                .field("tx_time_to_switch", &self.tx_time_to_switch())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Antsw2DigUsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Antsw2DigUsr {{ tx_time_to_switch: {=u8:?} }}",
                self.tx_time_to_switch()
            )
        }
    }
    #[doc = "ANTSW3_DIG_USR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Antsw3DigUsr(pub u32);
    impl Antsw3DigUsr {
        #[doc = "specifies the exact timing of the antenna switching during transmission at LE_2M baud rate (in AoD). 8 bits on STM32WB05, 7 bits on STM32WB09."]
        #[must_use]
        #[inline(always)]
        pub const fn tx_time_to_switch_2m(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "specifies the exact timing of the antenna switching during transmission at LE_2M baud rate (in AoD). 8 bits on STM32WB05, 7 bits on STM32WB09."]
        #[inline(always)]
        pub const fn set_tx_time_to_switch_2m(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Antsw3DigUsr {
        #[inline(always)]
        fn default() -> Antsw3DigUsr {
            Antsw3DigUsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Antsw3DigUsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Antsw3DigUsr")
                .field("tx_time_to_switch_2m", &self.tx_time_to_switch_2m())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Antsw3DigUsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Antsw3DigUsr {{ tx_time_to_switch_2m: {=u8:?} }}",
                self.tx_time_to_switch_2m()
            )
        }
    }
    #[doc = "CBIAS0_ANA_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cbias0AnaEng(pub u32);
    impl Cbias0AnaEng {
        #[doc = "overloaded value for cbias current trimming (when CBIAS0_TRIM_TST_SEL = 1)."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_ibias_trim(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "overloaded value for cbias current trimming (when CBIAS0_TRIM_TST_SEL = 1)."]
        #[inline(always)]
        pub const fn set_rfd_cbias_ibias_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "overloaded value for cbias current trimming (when CBIAS0_TRIM_TST_SEL = 1)."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_iptat_trim(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "overloaded value for cbias current trimming (when CBIAS0_TRIM_TST_SEL = 1)."]
        #[inline(always)]
        pub const fn set_rfd_cbias_iptat_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Cbias0AnaEng {
        #[inline(always)]
        fn default() -> Cbias0AnaEng {
            Cbias0AnaEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cbias0AnaEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cbias0AnaEng")
                .field("rfd_cbias_ibias_trim", &self.rfd_cbias_ibias_trim())
                .field("rfd_cbias_iptat_trim", &self.rfd_cbias_iptat_trim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cbias0AnaEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cbias0AnaEng {{ rfd_cbias_ibias_trim: {=u8:?}, rfd_cbias_iptat_trim: {=u8:?} }}",
                self.rfd_cbias_ibias_trim(),
                self.rfd_cbias_iptat_trim()
            )
        }
    }
    #[doc = "CBIAS0_HW_TRIM_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cbias0HwTrimOut(pub u32);
    impl Cbias0HwTrimOut {
        #[doc = "CBIAS current (provided by the HW trimming, automatically loaded on POR)."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_cbias_ibias_trim(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "CBIAS current (provided by the HW trimming, automatically loaded on POR)."]
        #[inline(always)]
        pub const fn set_hw_cbias_ibias_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "CBIAS current (provided by the HW trimming, automatically loaded on POR)."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_cbias_iptat_trim(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "CBIAS current (provided by the HW trimming, automatically loaded on POR)."]
        #[inline(always)]
        pub const fn set_hw_cbias_iptat_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Cbias0HwTrimOut {
        #[inline(always)]
        fn default() -> Cbias0HwTrimOut {
            Cbias0HwTrimOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cbias0HwTrimOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cbias0HwTrimOut")
                .field("hw_cbias_ibias_trim", &self.hw_cbias_ibias_trim())
                .field("hw_cbias_iptat_trim", &self.hw_cbias_iptat_trim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cbias0HwTrimOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cbias0HwTrimOut {{ hw_cbias_ibias_trim: {=u8:?}, hw_cbias_iptat_trim: {=u8:?} }}",
                self.hw_cbias_ibias_trim(),
                self.hw_cbias_iptat_trim()
            )
        }
    }
    #[doc = "CBIAS1_ANA_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cbias1AnaEng(pub u32);
    impl Cbias1AnaEng {
        #[doc = "Software value to overload HW VBG current trimming (only on STM32WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_vbg_trim(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Software value to overload HW VBG current trimming (only on STM32WB06/WB07)."]
        #[inline(always)]
        pub const fn set_rfd_cbias_vbg_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Enable CB for ATB (only on STM32WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_ena_atb_curr(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Enable CB for ATB (only on STM32WB06/WB07)."]
        #[inline(always)]
        pub const fn set_rfd_cbias_ena_atb_curr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Select the moment to activate the current 2 section. 0: from ENA_LDO state, 1: from VBG_BOOST state of the radio FSM (only on STM32WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn cbias_curr2_preboost(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Select the moment to activate the current 2 section. 0: from ENA_LDO state, 1: from VBG_BOOST state of the radio FSM (only on STM32WB06/WB07)."]
        #[inline(always)]
        pub const fn set_cbias_curr2_preboost(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "When set, RFD_CBIAS_VBG_TRIM is used instead of HW trimming (only on STM32WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn cbias_vbg_trim_tst_sel(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "When set, RFD_CBIAS_VBG_TRIM is used instead of HW trimming (only on STM32WB06/WB07)."]
        #[inline(always)]
        pub const fn set_cbias_vbg_trim_tst_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "When set, RFD_CBIAS_(IPTAT/IBIAS)_TRIM are used instead of HW trimmings."]
        #[must_use]
        #[inline(always)]
        pub const fn cbias0_trim_tst_sel(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "When set, RFD_CBIAS_(IPTAT/IBIAS)_TRIM are used instead of HW trimmings."]
        #[inline(always)]
        pub const fn set_cbias0_trim_tst_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Cbias1AnaEng {
        #[inline(always)]
        fn default() -> Cbias1AnaEng {
            Cbias1AnaEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cbias1AnaEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cbias1AnaEng")
                .field("rfd_cbias_vbg_trim", &self.rfd_cbias_vbg_trim())
                .field("rfd_cbias_ena_atb_curr", &self.rfd_cbias_ena_atb_curr())
                .field("cbias_curr2_preboost", &self.cbias_curr2_preboost())
                .field("cbias_vbg_trim_tst_sel", &self.cbias_vbg_trim_tst_sel())
                .field("cbias0_trim_tst_sel", &self.cbias0_trim_tst_sel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cbias1AnaEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cbias1AnaEng {{ rfd_cbias_vbg_trim: {=u8:?}, rfd_cbias_ena_atb_curr: {=bool:?}, cbias_curr2_preboost: {=bool:?}, cbias_vbg_trim_tst_sel: {=bool:?}, cbias0_trim_tst_sel: {=bool:?} }}",
                self.rfd_cbias_vbg_trim(),
                self.rfd_cbias_ena_atb_curr(),
                self.cbias_curr2_preboost(),
                self.cbias_vbg_trim_tst_sel(),
                self.cbias0_trim_tst_sel()
            )
        }
    }
    #[doc = "CBIAS1_HW_TRIM_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cbias1HwTrimOut(pub u32);
    impl Cbias1HwTrimOut {
        #[doc = "VBG current (provided by the HW trimming, automatically loaded on POR)."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_cbias_vbg_trim(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "VBG current (provided by the HW trimming, automatically loaded on POR)."]
        #[inline(always)]
        pub const fn set_hw_cbias_vbg_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for Cbias1HwTrimOut {
        #[inline(always)]
        fn default() -> Cbias1HwTrimOut {
            Cbias1HwTrimOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cbias1HwTrimOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cbias1HwTrimOut")
                .field("hw_cbias_vbg_trim", &self.hw_cbias_vbg_trim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cbias1HwTrimOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cbias1HwTrimOut {{ hw_cbias_vbg_trim: {=u8:?} }}",
                self.hw_cbias_vbg_trim()
            )
        }
    }
    #[doc = "CBIAS_ANA_TEST register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CbiasAnaTest(pub u32);
    impl CbiasAnaTest {
        #[doc = "Selection. 0: default value, 1: forced by this register."]
        #[must_use]
        #[inline(always)]
        pub const fn cbias_ana_tst_sel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Selection. 0: default value, 1: forced by this register."]
        #[inline(always)]
        pub const fn set_cbias_ana_tst_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Enable core central bias."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_ena_core(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Enable core central bias."]
        #[inline(always)]
        pub const fn set_rfd_cbias_ena_core(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enable the CBIAS current 1."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_sel_curr_1(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the CBIAS current 1."]
        #[inline(always)]
        pub const fn set_rfd_cbias_sel_curr_1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Enable the CBIAS current 2."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_sel_curr_2(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the CBIAS current 2."]
        #[inline(always)]
        pub const fn set_rfd_cbias_sel_curr_2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Disable the noise filter."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_ena_nf_off(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Disable the noise filter."]
        #[inline(always)]
        pub const fn set_rfd_cbias_ena_nf_off(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "VBG boost enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_ena_vbg_boost(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "VBG boost enable."]
        #[inline(always)]
        pub const fn set_rfd_cbias_ena_vbg_boost(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "VBG enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_cbias_ena_vbg(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "VBG enable."]
        #[inline(always)]
        pub const fn set_rfd_cbias_ena_vbg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for CbiasAnaTest {
        #[inline(always)]
        fn default() -> CbiasAnaTest {
            CbiasAnaTest(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for CbiasAnaTest {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("CbiasAnaTest")
                .field("cbias_ana_tst_sel", &self.cbias_ana_tst_sel())
                .field("rfd_cbias_ena_core", &self.rfd_cbias_ena_core())
                .field("rfd_cbias_sel_curr_1", &self.rfd_cbias_sel_curr_1())
                .field("rfd_cbias_sel_curr_2", &self.rfd_cbias_sel_curr_2())
                .field("rfd_cbias_ena_nf_off", &self.rfd_cbias_ena_nf_off())
                .field("rfd_cbias_ena_vbg_boost", &self.rfd_cbias_ena_vbg_boost())
                .field("rfd_cbias_ena_vbg", &self.rfd_cbias_ena_vbg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for CbiasAnaTest {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "CbiasAnaTest {{ cbias_ana_tst_sel: {=bool:?}, rfd_cbias_ena_core: {=bool:?}, rfd_cbias_sel_curr_1: {=bool:?}, rfd_cbias_sel_curr_2: {=bool:?}, rfd_cbias_ena_nf_off: {=bool:?}, rfd_cbias_ena_vbg_boost: {=bool:?}, rfd_cbias_ena_vbg: {=bool:?} }}",
                self.cbias_ana_tst_sel(),
                self.rfd_cbias_ena_core(),
                self.rfd_cbias_sel_curr_1(),
                self.rfd_cbias_sel_curr_2(),
                self.rfd_cbias_ena_nf_off(),
                self.rfd_cbias_ena_vbg_boost(),
                self.rfd_cbias_ena_vbg()
            )
        }
    }
    #[doc = "CR0_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr0DigEng(pub u32);
    impl Cr0DigEng {
        #[doc = "Gain of the clock recovery loop after Access Address detection, 2^-(CR_GAIN_AFTER)."]
        #[must_use]
        #[inline(always)]
        pub const fn cr_gain_after(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Gain of the clock recovery loop after Access Address detection, 2^-(CR_GAIN_AFTER)."]
        #[inline(always)]
        pub const fn set_cr_gain_after(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Gain of the clock recovery loop before Access Address detection, 2^-(CR_GAIN_BEFORE)."]
        #[must_use]
        #[inline(always)]
        pub const fn cr_gain_before(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Gain of the clock recovery loop before Access Address detection, 2^-(CR_GAIN_BEFORE)."]
        #[inline(always)]
        pub const fn set_cr_gain_before(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Cr0DigEng {
        #[inline(always)]
        fn default() -> Cr0DigEng {
            Cr0DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr0DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr0DigEng")
                .field("cr_gain_after", &self.cr_gain_after())
                .field("cr_gain_before", &self.cr_gain_before())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr0DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr0DigEng {{ cr_gain_after: {=u8:?}, cr_gain_before: {=u8:?} }}",
                self.cr_gain_after(),
                self.cr_gain_before()
            )
        }
    }
    #[doc = "CR0_LR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr0Lr(pub u32);
    impl Cr0Lr {
        #[doc = "Set the gain of the clock recovery loop after Access Address detection to the value 2^(-CR_LR_GAIN_ AFTER) when the coded PHY is in use."]
        #[must_use]
        #[inline(always)]
        pub const fn cr_lr_gain_after(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Set the gain of the clock recovery loop after Access Address detection to the value 2^(-CR_LR_GAIN_ AFTER) when the coded PHY is in use."]
        #[inline(always)]
        pub const fn set_cr_lr_gain_after(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Set the gain of the clock recovery loop before Access Address detection to the value 2^(-CR_LR_GAIN_ BEFORE) when the coded PHY is in use."]
        #[must_use]
        #[inline(always)]
        pub const fn cr_lr_gain_before(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Set the gain of the clock recovery loop before Access Address detection to the value 2^(-CR_LR_GAIN_ BEFORE) when the coded PHY is in use."]
        #[inline(always)]
        pub const fn set_cr_lr_gain_before(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Cr0Lr {
        #[inline(always)]
        fn default() -> Cr0Lr {
            Cr0Lr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr0Lr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr0Lr")
                .field("cr_lr_gain_after", &self.cr_lr_gain_after())
                .field("cr_lr_gain_before", &self.cr_lr_gain_before())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr0Lr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr0Lr {{ cr_lr_gain_after: {=u8:?}, cr_lr_gain_before: {=u8:?} }}",
                self.cr_lr_gain_after(),
                self.cr_lr_gain_before()
            )
        }
    }
    #[doc = "DEM_MOD_DIG_USR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DemModDigUsr(pub u32);
    impl DemModDigUsr {
        #[doc = "Index for internal lock up table in which the synthesizer setup is contained."]
        #[must_use]
        #[inline(always)]
        pub const fn channel_num(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x7f;
            val as u8
        }
        #[doc = "Index for internal lock up table in which the synthesizer setup is contained."]
        #[inline(always)]
        pub const fn set_channel_num(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u32) & 0x7f) << 1usize);
        }
    }
    impl Default for DemModDigUsr {
        #[inline(always)]
        fn default() -> DemModDigUsr {
            DemModDigUsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for DemModDigUsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("DemModDigUsr")
                .field("channel_num", &self.channel_num())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for DemModDigUsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "DemModDigUsr {{ channel_num: {=u8:?} }}", self.channel_num())
        }
    }
    #[doc = "DEMOD_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DemodDigOut(pub u32);
    impl DemodDigOut {
        #[doc = "CI field."]
        #[must_use]
        #[inline(always)]
        pub const fn ci_field(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "CI field."]
        #[inline(always)]
        pub const fn set_ci_field(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "aac_found."]
        #[must_use]
        #[inline(always)]
        pub const fn aac_found(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "aac_found."]
        #[inline(always)]
        pub const fn set_aac_found(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "pd_found."]
        #[must_use]
        #[inline(always)]
        pub const fn pd_found(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "pd_found."]
        #[inline(always)]
        pub const fn set_pd_found(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "rx_end."]
        #[must_use]
        #[inline(always)]
        pub const fn rx_end(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "rx_end."]
        #[inline(always)]
        pub const fn set_rx_end(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for DemodDigOut {
        #[inline(always)]
        fn default() -> DemodDigOut {
            DemodDigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for DemodDigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("DemodDigOut")
                .field("ci_field", &self.ci_field())
                .field("aac_found", &self.aac_found())
                .field("pd_found", &self.pd_found())
                .field("rx_end", &self.rx_end())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for DemodDigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "DemodDigOut {{ ci_field: {=u8:?}, aac_found: {=bool:?}, pd_found: {=bool:?}, rx_end: {=bool:?} }}",
                self.ci_field(),
                self.aac_found(),
                self.pd_found(),
                self.rx_end()
            )
        }
    }
    #[doc = "DTB0_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtb0DigEng(pub u32);
    impl Dtb0DigEng {
        #[doc = "Enable DTB."]
        #[must_use]
        #[inline(always)]
        pub const fn dtb_en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable DTB."]
        #[inline(always)]
        pub const fn set_dtb_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DTB configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn dtb_cfg(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x0f;
            val as u8
        }
        #[doc = "DTB configuration."]
        #[inline(always)]
        pub const fn set_dtb_cfg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 1usize)) | (((val as u32) & 0x0f) << 1usize);
        }
    }
    impl Default for Dtb0DigEng {
        #[inline(always)]
        fn default() -> Dtb0DigEng {
            Dtb0DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dtb0DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtb0DigEng")
                .field("dtb_en", &self.dtb_en())
                .field("dtb_cfg", &self.dtb_cfg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtb0DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dtb0DigEng {{ dtb_en: {=bool:?}, dtb_cfg: {=u8:?} }}",
                self.dtb_en(),
                self.dtb_cfg()
            )
        }
    }
    #[doc = "DTB5_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtb5DigEng(pub u32);
    impl Dtb5DigEng {
        #[doc = "Radio FSM control selection. 0: the Radio FSM is controlled by the signals generated by the RRM and sequencer, 1: the Radio FSM is controlled by the bits of this register."]
        #[must_use]
        #[inline(always)]
        pub const fn rxtx_start_sel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Radio FSM control selection. 0: the Radio FSM is controlled by the signals generated by the RRM and sequencer, 1: the Radio FSM is controlled by the bits of this register."]
        #[inline(always)]
        pub const fn set_rxtx_start_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Force TX_ACTIVE signal."]
        #[must_use]
        #[inline(always)]
        pub const fn tx_active(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Force TX_ACTIVE signal."]
        #[inline(always)]
        pub const fn set_tx_active(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Force RX_ACTIVE signal."]
        #[must_use]
        #[inline(always)]
        pub const fn rx_active(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Force RX_ACTIVE signal."]
        #[inline(always)]
        pub const fn set_rx_active(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Force INITIALIZE signal (emulate a token request of the IP_BLE)."]
        #[must_use]
        #[inline(always)]
        pub const fn initialize(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Force INITIALIZE signal (emulate a token request of the IP_BLE)."]
        #[inline(always)]
        pub const fn set_initialize(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "enable port selection."]
        #[must_use]
        #[inline(always)]
        pub const fn port_selected_en(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "enable port selection."]
        #[inline(always)]
        pub const fn set_port_selected_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "force port_selected\\[0\\]
signal."]
        #[must_use]
        #[inline(always)]
        pub const fn port_selected_0(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "force port_selected\\[0\\]
signal."]
        #[inline(always)]
        pub const fn set_port_selected_0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Dtb5DigEng {
        #[inline(always)]
        fn default() -> Dtb5DigEng {
            Dtb5DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dtb5DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtb5DigEng")
                .field("rxtx_start_sel", &self.rxtx_start_sel())
                .field("tx_active", &self.tx_active())
                .field("rx_active", &self.rx_active())
                .field("initialize", &self.initialize())
                .field("port_selected_en", &self.port_selected_en())
                .field("port_selected_0", &self.port_selected_0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtb5DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dtb5DigEng {{ rxtx_start_sel: {=bool:?}, tx_active: {=bool:?}, rx_active: {=bool:?}, initialize: {=bool:?}, port_selected_en: {=bool:?}, port_selected_0: {=bool:?} }}",
                self.rxtx_start_sel(),
                self.tx_active(),
                self.rx_active(),
                self.initialize(),
                self.port_selected_en(),
                self.port_selected_0()
            )
        }
    }
    #[doc = "FSM_STATUS_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FsmStatusDigOut(pub u32);
    impl FsmStatusDigOut {
        #[doc = "RF FSM state."]
        #[must_use]
        #[inline(always)]
        pub const fn status(&self) -> super::vals::FsmStatus {
            let val = (self.0 >> 0usize) & 0x1f;
            super::vals::FsmStatus::from_bits(val as u8)
        }
        #[doc = "RF FSM state."]
        #[inline(always)]
        pub const fn set_status(&mut self, val: super::vals::FsmStatus) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val.to_bits() as u32) & 0x1f) << 0usize);
        }
        #[doc = "PLL calibration error."]
        #[must_use]
        #[inline(always)]
        pub const fn synth_cal_error(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "PLL calibration error."]
        #[inline(always)]
        pub const fn set_synth_cal_error(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for FsmStatusDigOut {
        #[inline(always)]
        fn default() -> FsmStatusDigOut {
            FsmStatusDigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for FsmStatusDigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("FsmStatusDigOut")
                .field("status", &self.status())
                .field("synth_cal_error", &self.synth_cal_error())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for FsmStatusDigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "FsmStatusDigOut {{ status: {:?}, synth_cal_error: {=bool:?} }}",
                self.status(),
                self.synth_cal_error()
            )
        }
    }
    #[doc = "LDO_ANA_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct LdoAnaEng(pub u32);
    impl LdoAnaEng {
        #[doc = "RF_REG level bypass mode (only on STM32WB05/WB09)."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_rf_reg_bypass(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "RF_REG level bypass mode (only on STM32WB05/WB09)."]
        #[inline(always)]
        pub const fn set_rfd_rf_reg_bypass(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VDD level bypass mode for the LDO_TRANSFO (only on STM32WB05/WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_ldo_transfo_bypass(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "VDD level bypass mode for the LDO_TRANSFO (only on STM32WB05/WB06/WB07)."]
        #[inline(always)]
        pub const fn set_rfd_ldo_transfo_bypass(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "VDD level bypass mode for the RXADC LDO (only on STM32WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_ldo_rxadc_bypass(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "VDD level bypass mode for the RXADC LDO (only on STM32WB06/WB07)."]
        #[inline(always)]
        pub const fn set_rfd_ldo_rxadc_bypass(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "VDD level bypass mode for the RX/TX LDO (only on STM32WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_ldo_rx_tx_bypass(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "VDD level bypass mode for the RX/TX LDO (only on STM32WB06/WB07)."]
        #[inline(always)]
        pub const fn set_rfd_ldo_rx_tx_bypass(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for LdoAnaEng {
        #[inline(always)]
        fn default() -> LdoAnaEng {
            LdoAnaEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for LdoAnaEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("LdoAnaEng")
                .field("rfd_rf_reg_bypass", &self.rfd_rf_reg_bypass())
                .field("rfd_ldo_transfo_bypass", &self.rfd_ldo_transfo_bypass())
                .field("rfd_ldo_rxadc_bypass", &self.rfd_ldo_rxadc_bypass())
                .field("rfd_ldo_rx_tx_bypass", &self.rfd_ldo_rx_tx_bypass())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for LdoAnaEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "LdoAnaEng {{ rfd_rf_reg_bypass: {=bool:?}, rfd_ldo_transfo_bypass: {=bool:?}, rfd_ldo_rxadc_bypass: {=bool:?}, rfd_ldo_rx_tx_bypass: {=bool:?} }}",
                self.rfd_rf_reg_bypass(),
                self.rfd_ldo_transfo_bypass(),
                self.rfd_ldo_rxadc_bypass(),
                self.rfd_ldo_rx_tx_bypass()
            )
        }
    }
    #[doc = "LR_AAC_THR_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct LrAacThrDigEng(pub u32);
    impl LrAacThrDigEng {
        #[doc = "address coded correlation threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn lr_aac_thr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "address coded correlation threshold."]
        #[inline(always)]
        pub const fn set_lr_aac_thr(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for LrAacThrDigEng {
        #[inline(always)]
        fn default() -> LrAacThrDigEng {
            LrAacThrDigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for LrAacThrDigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("LrAacThrDigEng")
                .field("lr_aac_thr", &self.lr_aac_thr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for LrAacThrDigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "LrAacThrDigEng {{ lr_aac_thr: {=u8:?} }}", self.lr_aac_thr())
        }
    }
    #[doc = "LR_PD_THR_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct LrPdThrDigEng(pub u32);
    impl LrPdThrDigEng {
        #[doc = "preamble detect threshold value."]
        #[must_use]
        #[inline(always)]
        pub const fn lr_pd_thr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "preamble detect threshold value."]
        #[inline(always)]
        pub const fn set_lr_pd_thr(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for LrPdThrDigEng {
        #[inline(always)]
        fn default() -> LrPdThrDigEng {
            LrPdThrDigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for LrPdThrDigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("LrPdThrDigEng")
                .field("lr_pd_thr", &self.lr_pd_thr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for LrPdThrDigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "LrPdThrDigEng {{ lr_pd_thr: {=u8:?} }}", self.lr_pd_thr())
        }
    }
    #[doc = "LR_RSSI_THR_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct LrRssiThrDigEng(pub u32);
    impl LrRssiThrDigEng {
        #[doc = "RSSI or peak threshold value."]
        #[must_use]
        #[inline(always)]
        pub const fn lr_rssi_thr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "RSSI or peak threshold value."]
        #[inline(always)]
        pub const fn set_lr_rssi_thr(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for LrRssiThrDigEng {
        #[inline(always)]
        fn default() -> LrRssiThrDigEng {
            LrRssiThrDigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for LrRssiThrDigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("LrRssiThrDigEng")
                .field("lr_rssi_thr", &self.lr_rssi_thr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for LrRssiThrDigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "LrRssiThrDigEng {{ lr_rssi_thr: {=u8:?} }}", self.lr_rssi_thr())
        }
    }
    #[doc = "MOD0_DIG_TST register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mod0DigTst(pub u32);
    impl Mod0DigTst {
        #[doc = "Modulator test selection. 0: forced by modulator (normal mode), 1: forced by MODx_DIG_TST register values (test mode)."]
        #[must_use]
        #[inline(always)]
        pub const fn mod_dig_test_sel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Modulator test selection. 0: forced by modulator (normal mode), 1: forced by MODx_DIG_TST register values (test mode)."]
        #[inline(always)]
        pub const fn set_mod_dig_test_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Bypass modulation."]
        #[must_use]
        #[inline(always)]
        pub const fn pmu_no_modultation(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Bypass modulation."]
        #[inline(always)]
        pub const fn set_pmu_no_modultation(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Fraction part, bits 3:0."]
        #[must_use]
        #[inline(always)]
        pub const fn kforce_3_0(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Fraction part, bits 3:0."]
        #[inline(always)]
        pub const fn set_kforce_3_0(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Mod0DigTst {
        #[inline(always)]
        fn default() -> Mod0DigTst {
            Mod0DigTst(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mod0DigTst {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mod0DigTst")
                .field("mod_dig_test_sel", &self.mod_dig_test_sel())
                .field("pmu_no_modultation", &self.pmu_no_modultation())
                .field("kforce_3_0", &self.kforce_3_0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mod0DigTst {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mod0DigTst {{ mod_dig_test_sel: {=bool:?}, pmu_no_modultation: {=bool:?}, kforce_3_0: {=u8:?} }}",
                self.mod_dig_test_sel(),
                self.pmu_no_modultation(),
                self.kforce_3_0()
            )
        }
    }
    #[doc = "MOD1_DIG_TST register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mod1DigTst(pub u32);
    impl Mod1DigTst {
        #[doc = "Fraction part, bits 11:4."]
        #[must_use]
        #[inline(always)]
        pub const fn kforce_11_4(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Fraction part, bits 11:4."]
        #[inline(always)]
        pub const fn set_kforce_11_4(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Mod1DigTst {
        #[inline(always)]
        fn default() -> Mod1DigTst {
            Mod1DigTst(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mod1DigTst {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mod1DigTst")
                .field("kforce_11_4", &self.kforce_11_4())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mod1DigTst {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Mod1DigTst {{ kforce_11_4: {=u8:?} }}", self.kforce_11_4())
        }
    }
    #[doc = "MOD2_DIG_TST register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mod2DigTst(pub u32);
    impl Mod2DigTst {
        #[doc = "Fraction part, bits 19:12."]
        #[must_use]
        #[inline(always)]
        pub const fn kforce_19_12(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Fraction part, bits 19:12."]
        #[inline(always)]
        pub const fn set_kforce_19_12(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Mod2DigTst {
        #[inline(always)]
        fn default() -> Mod2DigTst {
            Mod2DigTst(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mod2DigTst {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mod2DigTst")
                .field("kforce_19_12", &self.kforce_19_12())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mod2DigTst {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Mod2DigTst {{ kforce_19_12: {=u8:?} }}", self.kforce_19_12())
        }
    }
    #[doc = "MOD3_DIG_TST register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mod3DigTst(pub u32);
    impl Mod3DigTst {
        #[doc = "Integer part."]
        #[must_use]
        #[inline(always)]
        pub const fn aforce(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Integer part."]
        #[inline(always)]
        pub const fn set_aforce(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[doc = "Integer part."]
        #[must_use]
        #[inline(always)]
        pub const fn mforce(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x1f;
            val as u8
        }
        #[doc = "Integer part."]
        #[inline(always)]
        pub const fn set_mforce(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 3usize)) | (((val as u32) & 0x1f) << 3usize);
        }
    }
    impl Default for Mod3DigTst {
        #[inline(always)]
        fn default() -> Mod3DigTst {
            Mod3DigTst(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mod3DigTst {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mod3DigTst")
                .field("aforce", &self.aforce())
                .field("mforce", &self.mforce())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mod3DigTst {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mod3DigTst {{ aforce: {=u8:?}, mforce: {=u8:?} }}",
                self.aforce(),
                self.mforce()
            )
        }
    }
    #[doc = "PHYCTRL_DIG_USR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PhyctrlDigUsr(pub u32);
    impl PhyctrlDigUsr {
        #[doc = "RXTXPHY selection."]
        #[must_use]
        #[inline(always)]
        pub const fn rxtxphy(&self) -> super::vals::Rxtxphy {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Rxtxphy::from_bits(val as u8)
        }
        #[doc = "RXTXPHY selection."]
        #[inline(always)]
        pub const fn set_rxtxphy(&mut self, val: super::vals::Rxtxphy) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
    }
    impl Default for PhyctrlDigUsr {
        #[inline(always)]
        fn default() -> PhyctrlDigUsr {
            PhyctrlDigUsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for PhyctrlDigUsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PhyctrlDigUsr")
                .field("rxtxphy", &self.rxtxphy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PhyctrlDigUsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "PhyctrlDigUsr {{ rxtxphy: {:?} }}", self.rxtxphy())
        }
    }
    #[doc = "RADIO_FSM_USR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RadioFsmUsr(pub u32);
    impl RadioFsmUsr {
        #[doc = "Tx mode bit, written by the Bluetooth LE sequencer, not used by the hardware (documented only for STM32WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn txmode(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Tx mode bit, written by the Bluetooth LE sequencer, not used by the hardware (documented only for STM32WB06/WB07)."]
        #[inline(always)]
        pub const fn set_txmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CBP calibration enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn en_calib_cbp(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CBP calibration enable bit."]
        #[inline(always)]
        pub const fn set_en_calib_cbp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "SYNTH calibration enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn en_calib_synth(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "SYNTH calibration enable bit."]
        #[inline(always)]
        pub const fn set_en_calib_synth(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "PA Power coefficient."]
        #[must_use]
        #[inline(always)]
        pub const fn pa_power(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x1f;
            val as u8
        }
        #[doc = "PA Power coefficient."]
        #[inline(always)]
        pub const fn set_pa_power(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 3usize)) | (((val as u32) & 0x1f) << 3usize);
        }
    }
    impl Default for RadioFsmUsr {
        #[inline(always)]
        fn default() -> RadioFsmUsr {
            RadioFsmUsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RadioFsmUsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RadioFsmUsr")
                .field("txmode", &self.txmode())
                .field("en_calib_cbp", &self.en_calib_cbp())
                .field("en_calib_synth", &self.en_calib_synth())
                .field("pa_power", &self.pa_power())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for RadioFsmUsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RadioFsmUsr {{ txmode: {=bool:?}, en_calib_cbp: {=bool:?}, en_calib_synth: {=bool:?}, pa_power: {=u8:?} }}",
                self.txmode(),
                self.en_calib_cbp(),
                self.en_calib_synth(),
                self.pa_power()
            )
        }
    }
    #[doc = "RSSI0_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rssi0DigOut(pub u32);
    impl Rssi0DigOut {
        #[doc = "Measure of the received signal strength."]
        #[must_use]
        #[inline(always)]
        pub const fn rssi_meas_out_7_0(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Measure of the received signal strength."]
        #[inline(always)]
        pub const fn set_rssi_meas_out_7_0(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Rssi0DigOut {
        #[inline(always)]
        fn default() -> Rssi0DigOut {
            Rssi0DigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rssi0DigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rssi0DigOut")
                .field("rssi_meas_out_7_0", &self.rssi_meas_out_7_0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rssi0DigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rssi0DigOut {{ rssi_meas_out_7_0: {=u8:?} }}",
                self.rssi_meas_out_7_0()
            )
        }
    }
    #[doc = "RSSI1_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rssi1DigOut(pub u32);
    impl Rssi1DigOut {
        #[doc = "Measure of the received signal strength."]
        #[must_use]
        #[inline(always)]
        pub const fn rssi_meas_out_15_8(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Measure of the received signal strength."]
        #[inline(always)]
        pub const fn set_rssi_meas_out_15_8(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Rssi1DigOut {
        #[inline(always)]
        fn default() -> Rssi1DigOut {
            Rssi1DigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rssi1DigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rssi1DigOut")
                .field("rssi_meas_out_15_8", &self.rssi_meas_out_15_8())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rssi1DigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rssi1DigOut {{ rssi_meas_out_15_8: {=u8:?} }}",
                self.rssi_meas_out_15_8()
            )
        }
    }
    #[doc = "RXADC_ANA_USR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxadcAnaUsr(pub u32);
    impl RxadcAnaUsr {
        #[doc = "ADC loop delay control bits for I channel to apply when SW overload is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_rxadc_delaytrim_i(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "ADC loop delay control bits for I channel to apply when SW overload is enabled."]
        #[inline(always)]
        pub const fn set_rfd_rxadc_delaytrim_i(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[doc = "ADC loop delay control bits for Q channel to apply when SW overload is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_rxadc_delaytrim_q(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x07;
            val as u8
        }
        #[doc = "ADC loop delay control bits for Q channel to apply when SW overload is enabled."]
        #[inline(always)]
        pub const fn set_rfd_rxadc_delaytrim_q(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 3usize)) | (((val as u32) & 0x07) << 3usize);
        }
        #[doc = "Enable the SW overload on RXADX delay trimming."]
        #[must_use]
        #[inline(always)]
        pub const fn rxadc_delaytrim_i_tst_sel(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the SW overload on RXADX delay trimming."]
        #[inline(always)]
        pub const fn set_rxadc_delaytrim_i_tst_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Enable the SW overload on RXADX delay trimming."]
        #[must_use]
        #[inline(always)]
        pub const fn rxadc_delaytrim_q_tst_sel(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the SW overload on RXADX delay trimming."]
        #[inline(always)]
        pub const fn set_rxadc_delaytrim_q_tst_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for RxadcAnaUsr {
        #[inline(always)]
        fn default() -> RxadcAnaUsr {
            RxadcAnaUsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RxadcAnaUsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RxadcAnaUsr")
                .field("rfd_rxadc_delaytrim_i", &self.rfd_rxadc_delaytrim_i())
                .field("rfd_rxadc_delaytrim_q", &self.rfd_rxadc_delaytrim_q())
                .field("rxadc_delaytrim_i_tst_sel", &self.rxadc_delaytrim_i_tst_sel())
                .field("rxadc_delaytrim_q_tst_sel", &self.rxadc_delaytrim_q_tst_sel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for RxadcAnaUsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RxadcAnaUsr {{ rfd_rxadc_delaytrim_i: {=u8:?}, rfd_rxadc_delaytrim_q: {=u8:?}, rxadc_delaytrim_i_tst_sel: {=bool:?}, rxadc_delaytrim_q_tst_sel: {=bool:?} }}",
                self.rfd_rxadc_delaytrim_i(),
                self.rfd_rxadc_delaytrim_q(),
                self.rxadc_delaytrim_i_tst_sel(),
                self.rxadc_delaytrim_q_tst_sel()
            )
        }
    }
    #[doc = "RXADC_HW_TRIM_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxadcHwTrimOut(pub u32);
    impl RxadcHwTrimOut {
        #[doc = "control bits of the RX ADC loop delay for I channel (provided by the HW trimming, automatically loaded on POR)."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_rxadc_delaytrim_i(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "control bits of the RX ADC loop delay for I channel (provided by the HW trimming, automatically loaded on POR)."]
        #[inline(always)]
        pub const fn set_hw_rxadc_delaytrim_i(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[doc = "control bits of the RX ADC loop delay for Q channel (provided by the HW trimming, automatically loaded on POR)."]
        #[must_use]
        #[inline(always)]
        pub const fn hw_rxadc_delaytrim_q(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x07;
            val as u8
        }
        #[doc = "control bits of the RX ADC loop delay for Q channel (provided by the HW trimming, automatically loaded on POR)."]
        #[inline(always)]
        pub const fn set_hw_rxadc_delaytrim_q(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 3usize)) | (((val as u32) & 0x07) << 3usize);
        }
    }
    impl Default for RxadcHwTrimOut {
        #[inline(always)]
        fn default() -> RxadcHwTrimOut {
            RxadcHwTrimOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RxadcHwTrimOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RxadcHwTrimOut")
                .field("hw_rxadc_delaytrim_i", &self.hw_rxadc_delaytrim_i())
                .field("hw_rxadc_delaytrim_q", &self.hw_rxadc_delaytrim_q())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for RxadcHwTrimOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RxadcHwTrimOut {{ hw_rxadc_delaytrim_i: {=u8:?}, hw_rxadc_delaytrim_q: {=u8:?} }}",
                self.hw_rxadc_delaytrim_i(),
                self.hw_rxadc_delaytrim_q()
            )
        }
    }
    #[doc = "SYNTHCAL0_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Synthcal0DigEng(pub u32);
    impl Synthcal0DigEng {
        #[doc = "for Debug purpose."]
        #[must_use]
        #[inline(always)]
        pub const fn synthcal_debug_bus_sel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "for Debug purpose."]
        #[inline(always)]
        pub const fn set_synthcal_debug_bus_sel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Define the frequency applied on the PLL during calibration phase."]
        #[must_use]
        #[inline(always)]
        pub const fn synth_if_freq_cal(&self) -> super::vals::SynthIfFreqCal {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::SynthIfFreqCal::from_bits(val as u8)
        }
        #[doc = "Define the frequency applied on the PLL during calibration phase."]
        #[inline(always)]
        pub const fn set_synth_if_freq_cal(&mut self, val: super::vals::SynthIfFreqCal) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
    }
    impl Default for Synthcal0DigEng {
        #[inline(always)]
        fn default() -> Synthcal0DigEng {
            Synthcal0DigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Synthcal0DigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Synthcal0DigEng")
                .field("synthcal_debug_bus_sel", &self.synthcal_debug_bus_sel())
                .field("synth_if_freq_cal", &self.synth_if_freq_cal())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Synthcal0DigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Synthcal0DigEng {{ synthcal_debug_bus_sel: {=u8:?}, synth_if_freq_cal: {:?} }}",
                self.synthcal_debug_bus_sel(),
                self.synth_if_freq_cal()
            )
        }
    }
    #[doc = "SYNTHCAL0_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Synthcal0DigOut(pub u32);
    impl Synthcal0DigOut {
        #[doc = "VCO CALAMP value."]
        #[must_use]
        #[inline(always)]
        pub const fn vco_calamp_out_6_0(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "VCO CALAMP value."]
        #[inline(always)]
        pub const fn set_vco_calamp_out_6_0(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
    }
    impl Default for Synthcal0DigOut {
        #[inline(always)]
        fn default() -> Synthcal0DigOut {
            Synthcal0DigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Synthcal0DigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Synthcal0DigOut")
                .field("vco_calamp_out_6_0", &self.vco_calamp_out_6_0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Synthcal0DigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Synthcal0DigOut {{ vco_calamp_out_6_0: {=u8:?} }}",
                self.vco_calamp_out_6_0()
            )
        }
    }
    #[doc = "SYNTHCAL1_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Synthcal1DigOut(pub u32);
    impl Synthcal1DigOut {
        #[doc = "VCO CALAMP value."]
        #[must_use]
        #[inline(always)]
        pub const fn vco_calamp_out_10_7(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "VCO CALAMP value."]
        #[inline(always)]
        pub const fn set_vco_calamp_out_10_7(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for Synthcal1DigOut {
        #[inline(always)]
        fn default() -> Synthcal1DigOut {
            Synthcal1DigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Synthcal1DigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Synthcal1DigOut")
                .field("vco_calamp_out_10_7", &self.vco_calamp_out_10_7())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Synthcal1DigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Synthcal1DigOut {{ vco_calamp_out_10_7: {=u8:?} }}",
                self.vco_calamp_out_10_7()
            )
        }
    }
    #[doc = "SYNTHCAL2_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Synthcal2DigOut(pub u32);
    impl Synthcal2DigOut {
        #[doc = "VCO CALFREQ value."]
        #[must_use]
        #[inline(always)]
        pub const fn vco_calfreq_out(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "VCO CALFREQ value."]
        #[inline(always)]
        pub const fn set_vco_calfreq_out(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
    }
    impl Default for Synthcal2DigOut {
        #[inline(always)]
        fn default() -> Synthcal2DigOut {
            Synthcal2DigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Synthcal2DigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Synthcal2DigOut")
                .field("vco_calfreq_out", &self.vco_calfreq_out())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Synthcal2DigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Synthcal2DigOut {{ vco_calfreq_out: {=u8:?} }}",
                self.vco_calfreq_out()
            )
        }
    }
    #[doc = "SYNTHCAL3_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Synthcal3DigOut(pub u32);
    impl Synthcal3DigOut {
        #[doc = "Calibration debug bus (only bits 3:0 on STM32WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn synthcal_debug_bus(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Calibration debug bus (only bits 3:0 on STM32WB06/WB07)."]
        #[inline(always)]
        pub const fn set_synthcal_debug_bus(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Synthcal3DigOut {
        #[inline(always)]
        fn default() -> Synthcal3DigOut {
            Synthcal3DigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Synthcal3DigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Synthcal3DigOut")
                .field("synthcal_debug_bus", &self.synthcal_debug_bus())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Synthcal3DigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Synthcal3DigOut {{ synthcal_debug_bus: {=u8:?} }}",
                self.synthcal_debug_bus()
            )
        }
    }
    #[doc = "SYNTHCAL4_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Synthcal4DigOut(pub u32);
    impl Synthcal4DigOut {
        #[doc = "Calibration word."]
        #[must_use]
        #[inline(always)]
        pub const fn mod_ref_dac_word_out(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Calibration word."]
        #[inline(always)]
        pub const fn set_mod_ref_dac_word_out(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
    }
    impl Default for Synthcal4DigOut {
        #[inline(always)]
        fn default() -> Synthcal4DigOut {
            Synthcal4DigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Synthcal4DigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Synthcal4DigOut")
                .field("mod_ref_dac_word_out", &self.mod_ref_dac_word_out())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Synthcal4DigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Synthcal4DigOut {{ mod_ref_dac_word_out: {=u8:?} }}",
                self.mod_ref_dac_word_out()
            )
        }
    }
    #[doc = "SYNTHCAL5_DIG_OUT register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Synthcal5DigOut(pub u32);
    impl Synthcal5DigOut {
        #[doc = "CBP Calibration word."]
        #[must_use]
        #[inline(always)]
        pub const fn cbp_calib_word(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "CBP Calibration word."]
        #[inline(always)]
        pub const fn set_cbp_calib_word(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for Synthcal5DigOut {
        #[inline(always)]
        fn default() -> Synthcal5DigOut {
            Synthcal5DigOut(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Synthcal5DigOut {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Synthcal5DigOut")
                .field("cbp_calib_word", &self.cbp_calib_word())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Synthcal5DigOut {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Synthcal5DigOut {{ cbp_calib_word: {=u8:?} }}",
                self.cbp_calib_word()
            )
        }
    }
    #[doc = "VIT_CONF_DIG_ENG register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VitConfDigEng(pub u32);
    impl VitConfDigEng {
        #[doc = "Viterbi enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vit_en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Viterbi enable."]
        #[inline(always)]
        pub const fn set_vit_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Preamble detection mode selection (only on STM32WB06/WB07)."]
        #[must_use]
        #[inline(always)]
        pub const fn pd_detect_mode(&self) -> super::vals::PdDetectMode {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::PdDetectMode::from_bits(val as u8)
        }
        #[doc = "Preamble detection mode selection (only on STM32WB06/WB07)."]
        #[inline(always)]
        pub const fn set_pd_detect_mode(&mut self, val: super::vals::PdDetectMode) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
    }
    impl Default for VitConfDigEng {
        #[inline(always)]
        fn default() -> VitConfDigEng {
            VitConfDigEng(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for VitConfDigEng {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("VitConfDigEng")
                .field("vit_en", &self.vit_en())
                .field("pd_detect_mode", &self.pd_detect_mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for VitConfDigEng {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "VitConfDigEng {{ vit_en: {=bool:?}, pd_detect_mode: {:?} }}",
                self.vit_en(),
                self.pd_detect_mode()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum AttAnt {
        #[doc = "0 dB (no attenuation)."]
        Db0 = 0x0,
        #[doc = "-6 dB."]
        DbMinus6 = 0x01,
        #[doc = "-12 dB."]
        DbMinus12 = 0x02,
        #[doc = "-18 dB."]
        DbMinus18 = 0x03,
    }
    impl AttAnt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> AttAnt {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for AttAnt {
        #[inline(always)]
        fn from(val: u8) -> AttAnt {
            AttAnt::from_bits(val)
        }
    }
    impl From<AttAnt> for u8 {
        #[inline(always)]
        fn from(val: AttAnt) -> u8 {
            AttAnt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum AttIf {
        #[doc = "0 dB (no attenuation)."]
        Db0 = 0x0,
        #[doc = "-6 dB."]
        DbMinus6 = 0x01,
        #[doc = "-12 dB."]
        DbMinus12 = 0x02,
        #[doc = "-18 dB."]
        DbMinus18 = 0x03,
        #[doc = "-24 dB."]
        DbMinus24 = 0x04,
        #[doc = "-30 dB."]
        DbMinus30 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl AttIf {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> AttIf {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for AttIf {
        #[inline(always)]
        fn from(val: u8) -> AttIf {
            AttIf::from_bits(val)
        }
    }
    impl From<AttIf> for u8 {
        #[inline(always)]
        fn from(val: AttIf) -> u8 {
            AttIf::to_bits(val)
        }
    }
    #[doc = "RF FSM state."]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum FsmStatus {
        #[doc = "IDLE."]
        Idle = 0x0,
        #[doc = "ACTIVE1."]
        Active1 = 0x01,
        #[doc = "ENA_RF_REG (VBG_BOOST on STM32WB06/WB07)."]
        EnaRfReg = 0x02,
        #[doc = "ENA_CURR."]
        EnaCurr = 0x03,
        #[doc = "ACTIVE2."]
        Active2 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "ENA_TRANSFO_LDO (ENA_LDO on STM32WB06/WB07)."]
        EnaTransfoLdo = 0x10,
        #[doc = "SYNTH_SETUP."]
        SynthSetup = 0x11,
        #[doc = "CALIB10."]
        Calib10 = 0x12,
        #[doc = "CALIB01."]
        Calib01 = 0x13,
        #[doc = "CALIB11."]
        Calib11 = 0x14,
        #[doc = "LOCKRXTX."]
        Lockrxtx = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "EN_RX."]
        EnRx = 0x18,
        #[doc = "EN_PA."]
        EnPa = 0x19,
        #[doc = "RX."]
        Rx = 0x1a,
        #[doc = "RX_802_RESET (not on STM32WB09)."]
        Rx802Reset = 0x1b,
        #[doc = "TX."]
        Tx = 0x1c,
        _RESERVED_1d = 0x1d,
        #[doc = "PA_DWN_ANA."]
        PaDwnAna = 0x1e,
        _RESERVED_1f = 0x1f,
    }
    impl FsmStatus {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> FsmStatus {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for FsmStatus {
        #[inline(always)]
        fn from(val: u8) -> FsmStatus {
            FsmStatus::from_bits(val)
        }
    }
    impl From<FsmStatus> for u8 {
        #[inline(always)]
        fn from(val: FsmStatus) -> u8 {
            FsmStatus::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum PdDetectMode {
        #[doc = "Preamble detection by peak repetition."]
        PeakRepetition = 0x0,
        #[doc = "Preamble detection by RSSI."]
        Rssi = 0x01,
    }
    impl PdDetectMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> PdDetectMode {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for PdDetectMode {
        #[inline(always)]
        fn from(val: u8) -> PdDetectMode {
            PdDetectMode::from_bits(val)
        }
    }
    impl From<PdDetectMode> for u8 {
        #[inline(always)]
        fn from(val: PdDetectMode) -> u8 {
            PdDetectMode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Rxtxphy {
        #[doc = "Uncoded PHY 1 Mb/s."]
        Uncoded1m = 0x0,
        #[doc = "Uncoded PHY 2 Mb/s."]
        Uncoded2m = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "Coded PHY S=8 1 Mb/s."]
        CodedS8 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Coded PHY S=2 1 Mb/s."]
        CodedS2 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Rxtxphy {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Rxtxphy {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Rxtxphy {
        #[inline(always)]
        fn from(val: u8) -> Rxtxphy {
            Rxtxphy::from_bits(val)
        }
    }
    impl From<Rxtxphy> for u8 {
        #[inline(always)]
        fn from(val: Rxtxphy) -> u8 {
            Rxtxphy::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SynthIfFreqCal {
        #[doc = "Calibration is done between RX and TX frequencies (at freq_channel - 0.8 MHz)."]
        MidRxTx = 0x0,
        #[doc = "Calibration is done at TX frequency (at freq_channel)."]
        Tx = 0x01,
        #[doc = "Calibration is done at RX frequency (at freq_channel - 1.6 MHz)."]
        Rx = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl SynthIfFreqCal {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SynthIfFreqCal {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SynthIfFreqCal {
        #[inline(always)]
        fn from(val: u8) -> SynthIfFreqCal {
            SynthIfFreqCal::from_bits(val)
        }
    }
    impl From<SynthIfFreqCal> for u8 {
        #[inline(always)]
        fn from(val: SynthIfFreqCal) -> u8 {
            SynthIfFreqCal::to_bits(val)
        }
    }
}
