#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Analog-to-digital converter"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adc {
    ptr: *mut u8,
}
unsafe impl Send for Adc {}
unsafe impl Sync for Adc {}
impl Adc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Version register"]
    #[inline(always)]
    pub const fn version_id(self) -> crate::common::Reg<regs::VersionId, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "ADC configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> crate::common::Reg<regs::Conf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "ADC control register"]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "ADC input voltage switch selection register"]
    #[inline(always)]
    pub const fn switch(self) -> crate::common::Reg<regs::Switch, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Down sampler configuration register"]
    #[inline(always)]
    pub const fn ds_conf(self) -> crate::common::Reg<regs::DsConf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "ADC sequence programming register. SEQ\\[0\\]
is SEQ_1 (conversions 0 to 7), SEQ\\[1\\]
is SEQ_2 (conversions 8 to 15)."]
    #[inline(always)]
    pub const fn seq(self, n: usize) -> crate::common::Reg<regs::Seq, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 4usize) as _) }
    }
    #[doc = "ADC gain and offset correction register. COMP\\[n\\]
is COMP_(n+1), calibration point n+1."]
    #[inline(always)]
    pub const fn comp(self, n: usize) -> crate::common::Reg<regs::Comp, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize + n * 4usize) as _) }
    }
    #[doc = "ADC gain and offset selection register"]
    #[inline(always)]
    pub const fn comp_sel(self) -> crate::common::Reg<regs::CompSel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "ADC watchdog threshold register"]
    #[inline(always)]
    pub const fn wd_th(self) -> crate::common::Reg<regs::WdTh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "ADC watchdog configuration register"]
    #[inline(always)]
    pub const fn wd_conf(self) -> crate::common::Reg<regs::WdConf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Down sampler data out register"]
    #[inline(always)]
    pub const fn ds_dataout(self) -> crate::common::Reg<regs::DsDataout, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "ADC interrupt status register"]
    #[inline(always)]
    pub const fn irq_status(self) -> crate::common::Reg<regs::IrqStatus, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "ADC interrupt enable register"]
    #[inline(always)]
    pub const fn irq_enable(self) -> crate::common::Reg<regs::IrqEnable, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
}
pub mod regs {
    #[doc = "ADC gain and offset correction register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Comp(pub u32);
    impl Comp {
        #[doc = "Calibration point gain AUXADC_GAIN_1V2"]
        #[must_use]
        #[inline(always)]
        pub const fn gain(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Calibration point gain AUXADC_GAIN_1V2"]
        #[inline(always)]
        pub const fn set_gain(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Calibration point signed offset compensation"]
        #[must_use]
        #[inline(always)]
        pub const fn offset(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0xff;
            val as u8
        }
        #[doc = "Calibration point signed offset compensation"]
        #[inline(always)]
        pub const fn set_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 12usize)) | (((val as u32) & 0xff) << 12usize);
        }
    }
    impl Default for Comp {
        #[inline(always)]
        fn default() -> Comp {
            Comp(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Comp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Comp")
                .field("gain", &self.gain())
                .field("offset", &self.offset())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Comp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Comp {{ gain: {=u16:?}, offset: {=u8:?} }}",
                self.gain(),
                self.offset()
            )
        }
    }
    #[doc = "ADC gain and offset selection register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CompSel(pub u32);
    impl CompSel {
        #[doc = "Gain/offset pair used in ADC mode x. 0 to 2 are single negative, single positive and differential with the 1.2 V range, 3 to 5 the same with 2.4 V, 6 to 8 with 3.6 V."]
        #[must_use]
        #[inline(always)]
        pub const fn offset_gain(&self, n: usize) -> super::vals::OffsetGain {
            assert!(n < 9usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x03;
            super::vals::OffsetGain::from_bits(val as u8)
        }
        #[doc = "Gain/offset pair used in ADC mode x. 0 to 2 are single negative, single positive and differential with the 1.2 V range, 3 to 5 the same with 2.4 V, 6 to 8 with 3.6 V."]
        #[inline(always)]
        pub const fn set_offset_gain(&mut self, n: usize, val: super::vals::OffsetGain) {
            assert!(n < 9usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
    }
    impl Default for CompSel {
        #[inline(always)]
        fn default() -> CompSel {
            CompSel(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for CompSel {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("CompSel")
                .field("offset_gain[0]", &self.offset_gain(0usize))
                .field("offset_gain[1]", &self.offset_gain(1usize))
                .field("offset_gain[2]", &self.offset_gain(2usize))
                .field("offset_gain[3]", &self.offset_gain(3usize))
                .field("offset_gain[4]", &self.offset_gain(4usize))
                .field("offset_gain[5]", &self.offset_gain(5usize))
                .field("offset_gain[6]", &self.offset_gain(6usize))
                .field("offset_gain[7]", &self.offset_gain(7usize))
                .field("offset_gain[8]", &self.offset_gain(8usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for CompSel {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "CompSel {{ offset_gain[0]: {:?}, offset_gain[1]: {:?}, offset_gain[2]: {:?}, offset_gain[3]: {:?}, offset_gain[4]: {:?}, offset_gain[5]: {:?}, offset_gain[6]: {:?}, offset_gain[7]: {:?}, offset_gain[8]: {:?} }}",
                self.offset_gain(0usize),
                self.offset_gain(1usize),
                self.offset_gain(2usize),
                self.offset_gain(3usize),
                self.offset_gain(4usize),
                self.offset_gain(5usize),
                self.offset_gain(6usize),
                self.offset_gain(7usize),
                self.offset_gain(8usize)
            )
        }
    }
    #[doc = "ADC configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Conf(pub u32);
    impl Conf {
        #[doc = "Regular sequence runs continuously (until CTRL.STOP_OP_MODE is set) instead of stopping at the end of the sequence"]
        #[must_use]
        #[inline(always)]
        pub const fn cont(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Regular sequence runs continuously (until CTRL.STOP_OP_MODE is set) instead of stopping at the end of the sequence"]
        #[inline(always)]
        pub const fn set_cont(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Enable the sequence mode (conversions SEQ0 to SEQ_LEN). When cleared only SEQ0 is converted."]
        #[must_use]
        #[inline(always)]
        pub const fn sequence(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the sequence mode (conversions SEQ0 to SEQ_LEN). When cleared only SEQ0 is converted."]
        #[inline(always)]
        pub const fn set_sequence(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Number of conversions in a regular sequence, minus one"]
        #[must_use]
        #[inline(always)]
        pub const fn seq_len(&self) -> u8 {
            let val = (self.0 >> 2usize) & 0x0f;
            val as u8
        }
        #[doc = "Number of conversions in a regular sequence, minus one"]
        #[inline(always)]
        pub const fn set_seq_len(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 2usize)) | (((val as u32) & 0x0f) << 2usize);
        }
        #[doc = "Synchronize the ADC start conversion with a pulse generated by the SMPS. Must be 0 when PWRC_CR5.NOSMPS = 1."]
        #[must_use]
        #[inline(always)]
        pub const fn smps_synchro_ena(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronize the ADC start conversion with a pulse generated by the SMPS. Must be 0 when PWRC_CR5.NOSMPS = 1."]
        #[inline(always)]
        pub const fn set_smps_synchro_ena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Conversion rate of ADC. F_ADC = F_ADC_CLK / (16 + 16 * SAMPLE_RATE_MSB + 4 * SAMPLE_RATE), F_ADC_CLK is the analog ADC clock frequency (16 MHz by default)."]
        #[must_use]
        #[inline(always)]
        pub const fn sample_rate(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x03;
            val as u8
        }
        #[doc = "Conversion rate of ADC. F_ADC = F_ADC_CLK / (16 + 16 * SAMPLE_RATE_MSB + 4 * SAMPLE_RATE), F_ADC_CLK is the analog ADC clock frequency (16 MHz by default)."]
        #[inline(always)]
        pub const fn set_sample_rate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 11usize)) | (((val as u32) & 0x03) << 11usize);
        }
        #[doc = "Enable the DMA mode for the down sampler data path"]
        #[must_use]
        #[inline(always)]
        pub const fn dma_ds_ena(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the DMA mode for the down sampler data path"]
        #[inline(always)]
        pub const fn set_dma_ds_ena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Down sampler overrun configuration (0: the previous data is kept, the new one is lost; 1: the previous data is lost, the new one is kept)"]
        #[must_use]
        #[inline(always)]
        pub const fn ovr_ds_cfg(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Down sampler overrun configuration (0: the previous data is kept, the new one is lost; 1: the previous data is lost, the new one is kept)"]
        #[inline(always)]
        pub const fn set_ovr_ds_cfg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Invert bit to bit the ADC data output (1's complement) when a single negative input is connected to the ADC (set by default)"]
        #[must_use]
        #[inline(always)]
        pub const fn bit_invert_sn(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Invert bit to bit the ADC data output (1's complement) when a single negative input is connected to the ADC (set by default)"]
        #[inline(always)]
        pub const fn set_bit_invert_sn(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Invert bit to bit the ADC data output (1's complement) when a differential input is connected to the ADC"]
        #[must_use]
        #[inline(always)]
        pub const fn bit_invert_diff(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Invert bit to bit the ADC data output (1's complement) when a differential input is connected to the ADC"]
        #[inline(always)]
        pub const fn set_bit_invert_diff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Input sampling method (0: sampling time is 125 ns regardless of the sampling period; 1: sampling time is a function of the sampling period)"]
        #[must_use]
        #[inline(always)]
        pub const fn adc_cont_1v2(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Input sampling method (0: sampling time is 125 ns regardless of the sampling period; 1: sampling time is a function of the sampling period)"]
        #[inline(always)]
        pub const fn set_adc_cont_1v2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Sample rate MSB, extension of SAMPLE_RATE. See SAMPLE_RATE."]
        #[must_use]
        #[inline(always)]
        pub const fn sample_rate_msb(&self) -> u8 {
            let val = (self.0 >> 21usize) & 0x07;
            val as u8
        }
        #[doc = "Sample rate MSB, extension of SAMPLE_RATE. See SAMPLE_RATE."]
        #[inline(always)]
        pub const fn set_sample_rate_msb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 21usize)) | (((val as u32) & 0x07) << 21usize);
        }
    }
    impl Default for Conf {
        #[inline(always)]
        fn default() -> Conf {
            Conf(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Conf {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Conf")
                .field("cont", &self.cont())
                .field("sequence", &self.sequence())
                .field("seq_len", &self.seq_len())
                .field("smps_synchro_ena", &self.smps_synchro_ena())
                .field("sample_rate", &self.sample_rate())
                .field("dma_ds_ena", &self.dma_ds_ena())
                .field("ovr_ds_cfg", &self.ovr_ds_cfg())
                .field("bit_invert_sn", &self.bit_invert_sn())
                .field("bit_invert_diff", &self.bit_invert_diff())
                .field("adc_cont_1v2", &self.adc_cont_1v2())
                .field("sample_rate_msb", &self.sample_rate_msb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Conf {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Conf {{ cont: {=bool:?}, sequence: {=bool:?}, seq_len: {=u8:?}, smps_synchro_ena: {=bool:?}, sample_rate: {=u8:?}, dma_ds_ena: {=bool:?}, ovr_ds_cfg: {=bool:?}, bit_invert_sn: {=bool:?}, bit_invert_diff: {=bool:?}, adc_cont_1v2: {=bool:?}, sample_rate_msb: {=u8:?} }}",
                self.cont(),
                self.sequence(),
                self.seq_len(),
                self.smps_synchro_ena(),
                self.sample_rate(),
                self.dma_ds_ena(),
                self.ovr_ds_cfg(),
                self.bit_invert_sn(),
                self.bit_invert_diff(),
                self.adc_cont_1v2(),
                self.sample_rate_msb()
            )
        }
    }
    #[doc = "ADC control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Power on the ADC"]
        #[must_use]
        #[inline(always)]
        pub const fn adc_on_off(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Power on the ADC"]
        #[inline(always)]
        pub const fn set_adc_on_off(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Start an ADC conversion. Set by software, cleared by hardware."]
        #[must_use]
        #[inline(always)]
        pub const fn start_conv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Start an ADC conversion. Set by software, cleared by hardware."]
        #[inline(always)]
        pub const fn set_start_conv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Stop the on-going ADC mode. Set by software, cleared by hardware. Wait around 10 us before starting a new conversion."]
        #[must_use]
        #[inline(always)]
        pub const fn stop_op_mode(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Stop the on-going ADC mode. Set by software, cleared by hardware. Wait around 10 us before starting a new conversion."]
        #[inline(always)]
        pub const fn set_stop_op_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enable the LDO associated to the ADC block. Must not be set on VFQFPN32 packages. Not documented in the STM32WB09 reference manual."]
        #[must_use]
        #[inline(always)]
        pub const fn adc_ldo_ena(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the LDO associated to the ADC block. Must not be set on VFQFPN32 packages. Not documented in the STM32WB09 reference manual."]
        #[inline(always)]
        pub const fn set_adc_ldo_ena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Ctrl {
        #[inline(always)]
        fn default() -> Ctrl {
            Ctrl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ctrl")
                .field("adc_on_off", &self.adc_on_off())
                .field("start_conv", &self.start_conv())
                .field("stop_op_mode", &self.stop_op_mode())
                .field("adc_ldo_ena", &self.adc_ldo_ena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ adc_on_off: {=bool:?}, start_conv: {=bool:?}, stop_op_mode: {=bool:?}, adc_ldo_ena: {=bool:?} }}",
                self.adc_on_off(),
                self.start_conv(),
                self.stop_op_mode(),
                self.adc_ldo_ena()
            )
        }
    }
    #[doc = "Down sampler configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DsConf(pub u32);
    impl DsConf {
        #[doc = "Down sampler ratio (N factor)"]
        #[must_use]
        #[inline(always)]
        pub const fn ds_ratio(&self) -> super::vals::DsRatio {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::DsRatio::from_bits(val as u8)
        }
        #[doc = "Down sampler ratio (N factor)"]
        #[inline(always)]
        pub const fn set_ds_ratio(&mut self, val: super::vals::DsRatio) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Down sampler width of data output (DS_DATA)"]
        #[must_use]
        #[inline(always)]
        pub const fn ds_width(&self) -> super::vals::DsWidth {
            let val = (self.0 >> 3usize) & 0x07;
            super::vals::DsWidth::from_bits(val as u8)
        }
        #[doc = "Down sampler width of data output (DS_DATA)"]
        #[inline(always)]
        pub const fn set_ds_width(&mut self, val: super::vals::DsWidth) {
            self.0 = (self.0 & !(0x07 << 3usize)) | (((val.to_bits() as u32) & 0x07) << 3usize);
        }
    }
    impl Default for DsConf {
        #[inline(always)]
        fn default() -> DsConf {
            DsConf(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for DsConf {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("DsConf")
                .field("ds_ratio", &self.ds_ratio())
                .field("ds_width", &self.ds_width())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for DsConf {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "DsConf {{ ds_ratio: {:?}, ds_width: {:?} }}",
                self.ds_ratio(),
                self.ds_width()
            )
        }
    }
    #[doc = "Down sampler data out register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DsDataout(pub u32);
    impl DsDataout {
        #[doc = "Converted data at the output of the down sampler"]
        #[must_use]
        #[inline(always)]
        pub const fn ds_data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Converted data at the output of the down sampler"]
        #[inline(always)]
        pub const fn set_ds_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for DsDataout {
        #[inline(always)]
        fn default() -> DsDataout {
            DsDataout(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for DsDataout {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("DsDataout").field("ds_data", &self.ds_data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for DsDataout {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "DsDataout {{ ds_data: {=u16:?} }}", self.ds_data())
        }
    }
    #[doc = "ADC interrupt enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IrqEnable(pub u32);
    impl IrqEnable {
        #[doc = "End of ADC conversion interrupt enable (used in test mode only)"]
        #[must_use]
        #[inline(always)]
        pub const fn eoc_irq_ena(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "End of ADC conversion interrupt enable (used in test mode only)"]
        #[inline(always)]
        pub const fn set_eoc_irq_ena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "End of down sampler conversion interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn eods_irq_ena(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "End of down sampler conversion interrupt enable"]
        #[inline(always)]
        pub const fn set_eods_irq_ena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "End of regular sequence interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn eos_irq_ena(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "End of regular sequence interrupt enable"]
        #[inline(always)]
        pub const fn set_eos_irq_ena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Analog watchdog interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn awd_irq_ena(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Analog watchdog interrupt enable"]
        #[inline(always)]
        pub const fn set_awd_irq_ena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Down sampler overrun (at least one data lost) interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ovr_ds_irq_ena(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Down sampler overrun (at least one data lost) interrupt enable"]
        #[inline(always)]
        pub const fn set_ovr_ds_irq_ena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for IrqEnable {
        #[inline(always)]
        fn default() -> IrqEnable {
            IrqEnable(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IrqEnable {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IrqEnable")
                .field("eoc_irq_ena", &self.eoc_irq_ena())
                .field("eods_irq_ena", &self.eods_irq_ena())
                .field("eos_irq_ena", &self.eos_irq_ena())
                .field("awd_irq_ena", &self.awd_irq_ena())
                .field("ovr_ds_irq_ena", &self.ovr_ds_irq_ena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IrqEnable {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "IrqEnable {{ eoc_irq_ena: {=bool:?}, eods_irq_ena: {=bool:?}, eos_irq_ena: {=bool:?}, awd_irq_ena: {=bool:?}, ovr_ds_irq_ena: {=bool:?} }}",
                self.eoc_irq_ena(),
                self.eods_irq_ena(),
                self.eos_irq_ena(),
                self.awd_irq_ena(),
                self.ovr_ds_irq_ena()
            )
        }
    }
    #[doc = "ADC interrupt status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IrqStatus(pub u32);
    impl IrqStatus {
        #[doc = "End of ADC conversion interrupt flag. Write 1 to clear. (used in test mode only)"]
        #[must_use]
        #[inline(always)]
        pub const fn eoc_irq(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "End of ADC conversion interrupt flag. Write 1 to clear. (used in test mode only)"]
        #[inline(always)]
        pub const fn set_eoc_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "End of down sampler conversion interrupt flag. Write 1 to clear."]
        #[must_use]
        #[inline(always)]
        pub const fn eods_irq(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "End of down sampler conversion interrupt flag. Write 1 to clear."]
        #[inline(always)]
        pub const fn set_eods_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "End of regular sequence interrupt flag. Write 1 to clear."]
        #[must_use]
        #[inline(always)]
        pub const fn eos_irq(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "End of regular sequence interrupt flag. Write 1 to clear."]
        #[inline(always)]
        pub const fn set_eos_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Analog watchdog interrupt flag. Write 1 to clear."]
        #[must_use]
        #[inline(always)]
        pub const fn awd_irq(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Analog watchdog interrupt flag. Write 1 to clear."]
        #[inline(always)]
        pub const fn set_awd_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Down sampler overrun (at least one data lost) interrupt flag. Write 1 to clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ovr_ds_irq(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Down sampler overrun (at least one data lost) interrupt flag. Write 1 to clear."]
        #[inline(always)]
        pub const fn set_ovr_ds_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for IrqStatus {
        #[inline(always)]
        fn default() -> IrqStatus {
            IrqStatus(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IrqStatus {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IrqStatus")
                .field("eoc_irq", &self.eoc_irq())
                .field("eods_irq", &self.eods_irq())
                .field("eos_irq", &self.eos_irq())
                .field("awd_irq", &self.awd_irq())
                .field("ovr_ds_irq", &self.ovr_ds_irq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IrqStatus {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "IrqStatus {{ eoc_irq: {=bool:?}, eods_irq: {=bool:?}, eos_irq: {=bool:?}, awd_irq: {=bool:?}, ovr_ds_irq: {=bool:?} }}",
                self.eoc_irq(),
                self.eods_irq(),
                self.eos_irq(),
                self.awd_irq(),
                self.ovr_ds_irq()
            )
        }
    }
    #[doc = "ADC sequence programming register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seq(pub u32);
    impl Seq {
        #[doc = "Channel code for conversion x of the sequence (8*n + x for SEQ\\[n\\])"]
        #[must_use]
        #[inline(always)]
        pub const fn seq(&self, n: usize) -> super::vals::SeqChannel {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x0f;
            super::vals::SeqChannel::from_bits(val as u8)
        }
        #[doc = "Channel code for conversion x of the sequence (8*n + x for SEQ\\[n\\])"]
        #[inline(always)]
        pub const fn set_seq(&mut self, n: usize, val: super::vals::SeqChannel) {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x0f << offs)) | (((val.to_bits() as u32) & 0x0f) << offs);
        }
    }
    impl Default for Seq {
        #[inline(always)]
        fn default() -> Seq {
            Seq(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Seq {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Seq")
                .field("seq[0]", &self.seq(0usize))
                .field("seq[1]", &self.seq(1usize))
                .field("seq[2]", &self.seq(2usize))
                .field("seq[3]", &self.seq(3usize))
                .field("seq[4]", &self.seq(4usize))
                .field("seq[5]", &self.seq(5usize))
                .field("seq[6]", &self.seq(6usize))
                .field("seq[7]", &self.seq(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seq {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seq {{ seq[0]: {:?}, seq[1]: {:?}, seq[2]: {:?}, seq[3]: {:?}, seq[4]: {:?}, seq[5]: {:?}, seq[6]: {:?}, seq[7]: {:?} }}",
                self.seq(0usize),
                self.seq(1usize),
                self.seq(2usize),
                self.seq(3usize),
                self.seq(4usize),
                self.seq(5usize),
                self.seq(6usize),
                self.seq(7usize)
            )
        }
    }
    #[doc = "ADC input voltage switch selection register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Switch(pub u32);
    impl Switch {
        #[doc = "Input voltage range for input x. 0 to 3 are VINM\\[0..3\\]
and VINP\\[0..3\\]-VINM\\[0..3\\], 4 to 7 are VINP\\[0..3\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn se_vin(&self, n: usize) -> super::vals::SeVin {
            assert!(n < 8usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x03;
            super::vals::SeVin::from_bits(val as u8)
        }
        #[doc = "Input voltage range for input x. 0 to 3 are VINM\\[0..3\\]
and VINP\\[0..3\\]-VINM\\[0..3\\], 4 to 7 are VINP\\[0..3\\]."]
        #[inline(always)]
        pub const fn set_se_vin(&mut self, n: usize, val: super::vals::SeVin) {
            assert!(n < 8usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
    }
    impl Default for Switch {
        #[inline(always)]
        fn default() -> Switch {
            Switch(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Switch {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Switch")
                .field("se_vin[0]", &self.se_vin(0usize))
                .field("se_vin[1]", &self.se_vin(1usize))
                .field("se_vin[2]", &self.se_vin(2usize))
                .field("se_vin[3]", &self.se_vin(3usize))
                .field("se_vin[4]", &self.se_vin(4usize))
                .field("se_vin[5]", &self.se_vin(5usize))
                .field("se_vin[6]", &self.se_vin(6usize))
                .field("se_vin[7]", &self.se_vin(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Switch {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Switch {{ se_vin[0]: {:?}, se_vin[1]: {:?}, se_vin[2]: {:?}, se_vin[3]: {:?}, se_vin[4]: {:?}, se_vin[5]: {:?}, se_vin[6]: {:?}, se_vin[7]: {:?} }}",
                self.se_vin(0usize),
                self.se_vin(1usize),
                self.se_vin(2usize),
                self.se_vin(3usize),
                self.se_vin(4usize),
                self.se_vin(5usize),
                self.se_vin(6usize),
                self.se_vin(7usize)
            )
        }
    }
    #[doc = "Version register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VersionId(pub u32);
    impl VersionId {
        #[doc = "Version of the embedded IP"]
        #[must_use]
        #[inline(always)]
        pub const fn version_id(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Version of the embedded IP"]
        #[inline(always)]
        pub const fn set_version_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for VersionId {
        #[inline(always)]
        fn default() -> VersionId {
            VersionId(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for VersionId {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("VersionId")
                .field("version_id", &self.version_id())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for VersionId {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "VersionId {{ version_id: {=u8:?} }}", self.version_id())
        }
    }
    #[doc = "ADC watchdog configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct WdConf(pub u32);
    impl WdConf {
        #[doc = "Analog watchdog channel selection. Bit 0..3 VINM\\[0..3\\], bit 4 GND (WB09) or not used (WB05), bit 5 VBAT, bit 6 GND, bit 7 VDDA (negative input). Bit 8..11 VINP\\[0..3\\], bit 12 VBAT (WB09) or not used (WB05), bit 13 TEMP, bit 14 GND, bit 15 VDDA (positive input)."]
        #[must_use]
        #[inline(always)]
        pub const fn awd_chx(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Analog watchdog channel selection. Bit 0..3 VINM\\[0..3\\], bit 4 GND (WB09) or not used (WB05), bit 5 VBAT, bit 6 GND, bit 7 VDDA (negative input). Bit 8..11 VINP\\[0..3\\], bit 12 VBAT (WB09) or not used (WB05), bit 13 TEMP, bit 14 GND, bit 15 VDDA (positive input)."]
        #[inline(always)]
        pub const fn set_awd_chx(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for WdConf {
        #[inline(always)]
        fn default() -> WdConf {
            WdConf(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for WdConf {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("WdConf").field("awd_chx", &self.awd_chx()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for WdConf {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "WdConf {{ awd_chx: {=u16:?} }}", self.awd_chx())
        }
    }
    #[doc = "ADC watchdog threshold register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct WdTh(pub u32);
    impl WdTh {
        #[doc = "Analog watchdog low level threshold"]
        #[must_use]
        #[inline(always)]
        pub const fn wd_lt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Analog watchdog low level threshold"]
        #[inline(always)]
        pub const fn set_wd_lt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Analog watchdog high level threshold"]
        #[must_use]
        #[inline(always)]
        pub const fn wd_ht(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Analog watchdog high level threshold"]
        #[inline(always)]
        pub const fn set_wd_ht(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for WdTh {
        #[inline(always)]
        fn default() -> WdTh {
            WdTh(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for WdTh {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("WdTh")
                .field("wd_lt", &self.wd_lt())
                .field("wd_ht", &self.wd_ht())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for WdTh {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "WdTh {{ wd_lt: {=u16:?}, wd_ht: {=u16:?} }}",
                self.wd_lt(),
                self.wd_ht()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum DsRatio {
        #[doc = "No down sampling"]
        Div1 = 0x0,
        #[doc = "Down sampling ratio 2"]
        Div2 = 0x01,
        #[doc = "Down sampling ratio 4"]
        Div4 = 0x02,
        #[doc = "Down sampling ratio 8"]
        Div8 = 0x03,
        #[doc = "Down sampling ratio 16"]
        Div16 = 0x04,
        #[doc = "Down sampling ratio 32"]
        Div32 = 0x05,
        #[doc = "Down sampling ratio 64"]
        Div64 = 0x06,
        #[doc = "Down sampling ratio 128"]
        Div128 = 0x07,
    }
    impl DsRatio {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> DsRatio {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for DsRatio {
        #[inline(always)]
        fn from(val: u8) -> DsRatio {
            DsRatio::from_bits(val)
        }
    }
    impl From<DsRatio> for u8 {
        #[inline(always)]
        fn from(val: DsRatio) -> u8 {
            DsRatio::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum DsWidth {
        #[doc = "12-bit output"]
        Bits12 = 0x0,
        #[doc = "13-bit output"]
        Bits13 = 0x01,
        #[doc = "14-bit output"]
        Bits14 = 0x02,
        #[doc = "15-bit output"]
        Bits15 = 0x03,
        #[doc = "16-bit output"]
        Bits16 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl DsWidth {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> DsWidth {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for DsWidth {
        #[inline(always)]
        fn from(val: u8) -> DsWidth {
            DsWidth::from_bits(val)
        }
    }
    impl From<DsWidth> for u8 {
        #[inline(always)]
        fn from(val: DsWidth) -> u8 {
            DsWidth::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum OffsetGain {
        #[doc = "Gain and offset from COMP\\[0\\]
(COMP_1)"]
        Comp1 = 0x0,
        #[doc = "Gain and offset from COMP\\[1\\]
(COMP_2)"]
        Comp2 = 0x01,
        #[doc = "Gain and offset from COMP\\[2\\]
(COMP_3)"]
        Comp3 = 0x02,
        #[doc = "Gain and offset from COMP\\[3\\]
(COMP_4)"]
        Comp4 = 0x03,
    }
    impl OffsetGain {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> OffsetGain {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for OffsetGain {
        #[inline(always)]
        fn from(val: u8) -> OffsetGain {
            OffsetGain::from_bits(val)
        }
    }
    impl From<OffsetGain> for u8 {
        #[inline(always)]
        fn from(val: OffsetGain) -> u8 {
            OffsetGain::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SeVin {
        #[doc = "Vinput = 1.2 V"]
        Range1v2 = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "Vinput = 2.4 V"]
        Range2v4 = 0x02,
        #[doc = "Vinput = 3.6 V"]
        Range3v6 = 0x03,
    }
    impl SeVin {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SeVin {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SeVin {
        #[inline(always)]
        fn from(val: u8) -> SeVin {
            SeVin::from_bits(val)
        }
    }
    impl From<SeVin> for u8 {
        #[inline(always)]
        fn from(val: SeVin) -> u8 {
            SeVin::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SeqChannel {
        #[doc = "VINM\\[0\\]
to ADC single negative input"]
        VinM0 = 0x0,
        #[doc = "VINM\\[1\\]
to ADC single negative input"]
        VinM1 = 0x01,
        #[doc = "VINM\\[2\\]
to ADC single negative input"]
        VinM2 = 0x02,
        #[doc = "VINM\\[3\\]
to ADC single negative input"]
        VinM3 = 0x03,
        #[doc = "VINP\\[0\\]
to ADC single positive input"]
        VinP0 = 0x04,
        #[doc = "VINP\\[1\\]
to ADC single positive input"]
        VinP1 = 0x05,
        #[doc = "VINP\\[2\\]
to ADC single positive input"]
        VinP2 = 0x06,
        #[doc = "VINP\\[3\\]
to ADC single positive input"]
        VinP3 = 0x07,
        #[doc = "VINP\\[0\\]-VINM\\[0\\]
to ADC differential input"]
        Diff0 = 0x08,
        #[doc = "VINP\\[1\\]-VINM\\[1\\]
to ADC differential input"]
        Diff1 = 0x09,
        #[doc = "VINP\\[2\\]-VINM\\[2\\]
to ADC differential input"]
        Diff2 = 0x0a,
        #[doc = "VINP\\[3\\]-VINM\\[3\\]
to ADC differential input"]
        Diff3 = 0x0b,
        #[doc = "VBAT battery level detector"]
        Vbat = 0x0c,
        #[doc = "Temperature sensor"]
        TempSensor = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl SeqChannel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SeqChannel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SeqChannel {
        #[inline(always)]
        fn from(val: u8) -> SeqChannel {
            SeqChannel::from_bits(val)
        }
    }
    impl From<SeqChannel> for u8 {
        #[inline(always)]
        fn from(val: SeqChannel) -> u8 {
            SeqChannel::to_bits(val)
        }
    }
}
