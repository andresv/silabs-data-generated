#[doc = "VDAC peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Vdac {
    ptr: *mut u8,
}
unsafe impl Send for Vdac {}
unsafe impl Sync for Vdac {}
impl Vdac {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn ipversion(self) -> crate::common::Reg<regs::Ipversion, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn en(self) -> crate::common::Reg<regs::En, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn swrst(self) -> crate::common::Reg<regs::Swrst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn cfg(self) -> crate::common::Reg<regs::Cfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn ch0cfg(self) -> crate::common::Reg<regs::Ch0cfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn ch1cfg(self) -> crate::common::Reg<regs::Ch1cfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn ch0f(self) -> crate::common::Reg<regs::Ch0f, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn ch1f(self) -> crate::common::Reg<regs::Ch1f, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn outctrl(self) -> crate::common::Reg<regs::Outctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn outtimercfg(self) -> crate::common::Reg<regs::Outtimercfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn en_set(self) -> crate::common::Reg<regs::En, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1004usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn swrst_set(self) -> crate::common::Reg<regs::Swrst, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1008usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn cfg_set(self) -> crate::common::Reg<regs::Cfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x100cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn ch0cfg_set(self) -> crate::common::Reg<regs::Ch0cfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1014usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn ch1cfg_set(self) -> crate::common::Reg<regs::Ch1cfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1018usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn cmd_set(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x101cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1020usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn ien_set(self) -> crate::common::Reg<regs::Ien, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1024usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn ch0f_set(self) -> crate::common::Reg<regs::Ch0f, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1028usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn ch1f_set(self) -> crate::common::Reg<regs::Ch1f, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x102cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn outctrl_set(self) -> crate::common::Reg<regs::Outctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1030usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn outtimercfg_set(self) -> crate::common::Reg<regs::Outtimercfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1034usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn en_clr(self) -> crate::common::Reg<regs::En, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2004usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn swrst_clr(self) -> crate::common::Reg<regs::Swrst, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2008usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn cfg_clr(self) -> crate::common::Reg<regs::Cfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x200cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn ch0cfg_clr(self) -> crate::common::Reg<regs::Ch0cfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2014usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn ch1cfg_clr(self) -> crate::common::Reg<regs::Ch1cfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2018usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn cmd_clr(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x201cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2020usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn ien_clr(self) -> crate::common::Reg<regs::Ien, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2024usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn ch0f_clr(self) -> crate::common::Reg<regs::Ch0f, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2028usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn ch1f_clr(self) -> crate::common::Reg<regs::Ch1f, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x202cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn outctrl_clr(self) -> crate::common::Reg<regs::Outctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2030usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn outtimercfg_clr(self) -> crate::common::Reg<regs::Outtimercfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2034usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn en_tgl(self) -> crate::common::Reg<regs::En, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3004usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn swrst_tgl(self) -> crate::common::Reg<regs::Swrst, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3008usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn cfg_tgl(self) -> crate::common::Reg<regs::Cfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x300cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn ch0cfg_tgl(self) -> crate::common::Reg<regs::Ch0cfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3014usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn ch1cfg_tgl(self) -> crate::common::Reg<regs::Ch1cfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3018usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn cmd_tgl(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x301cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn if_tgl(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3020usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn ien_tgl(self) -> crate::common::Reg<regs::Ien, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3024usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn ch0f_tgl(self) -> crate::common::Reg<regs::Ch0f, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3028usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn ch1f_tgl(self) -> crate::common::Reg<regs::Ch1f, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x302cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn outctrl_tgl(self) -> crate::common::Reg<regs::Outctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3030usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn outtimercfg_tgl(self) -> crate::common::Reg<regs::Outtimercfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3034usize) as _) }
    }
}
pub mod regs {
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg(pub u32);
    impl Cfg {
        #[doc = "Differential Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn diff(&self) -> super::vals::Diff {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Diff::from_bits(val as u8)
        }
        #[doc = "Differential Mode."]
        #[inline(always)]
        pub const fn set_diff(&mut self, val: super::vals::Diff) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Sine Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sinemode(&self) -> super::vals::Sinemode {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Sinemode::from_bits(val as u8)
        }
        #[doc = "Sine Mode."]
        #[inline(always)]
        pub const fn set_sinemode(&mut self, val: super::vals::Sinemode) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Sine Wave Reset When inactive."]
        #[must_use]
        #[inline(always)]
        pub const fn sinereset(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Sine Wave Reset When inactive."]
        #[inline(always)]
        pub const fn set_sinereset(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 0 Start Reset Prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0prescrst(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Start Reset Prescaler."]
        #[inline(always)]
        pub const fn set_ch0prescrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Reference Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn refrsel(&self) -> super::vals::Refrsel {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Refrsel::from_bits(val as u8)
        }
        #[doc = "Reference Selection."]
        #[inline(always)]
        pub const fn set_refrsel(&mut self, val: super::vals::Refrsel) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Prescaler Setting for DAC clock."]
        #[must_use]
        #[inline(always)]
        pub const fn presc(&self) -> u8 {
            let val = (self.0 >> 7usize) & 0x7f;
            val as u8
        }
        #[doc = "Prescaler Setting for DAC clock."]
        #[inline(always)]
        pub const fn set_presc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 7usize)) | (((val as u32) & 0x7f) << 7usize);
        }
        #[doc = "Internal Timer Overflow Period."]
        #[must_use]
        #[inline(always)]
        pub const fn timerovrflowperiod(&self) -> super::vals::Timerovrflowperiod {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Timerovrflowperiod::from_bits(val as u8)
        }
        #[doc = "Internal Timer Overflow Period."]
        #[inline(always)]
        pub const fn set_timerovrflowperiod(&mut self, val: super::vals::Timerovrflowperiod) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "Refresh Timer Overflow Period."]
        #[must_use]
        #[inline(always)]
        pub const fn refreshperiod(&self) -> super::vals::Refreshperiod {
            let val = (self.0 >> 20usize) & 0x07;
            super::vals::Refreshperiod::from_bits(val as u8)
        }
        #[doc = "Refresh Timer Overflow Period."]
        #[inline(always)]
        pub const fn set_refreshperiod(&mut self, val: super::vals::Refreshperiod) {
            self.0 = (self.0 & !(0x07 << 20usize)) | (((val.to_bits() as u32) & 0x07) << 20usize);
        }
        #[doc = "Bias Keepwarm Mode Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn biaskeepwarm(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Bias Keepwarm Mode Enable."]
        #[inline(always)]
        pub const fn set_biaskeepwarm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "VDAC DMA Wakeup."]
        #[must_use]
        #[inline(always)]
        pub const fn dmawu(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "VDAC DMA Wakeup."]
        #[inline(always)]
        pub const fn set_dmawu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Always allow clk_dac."]
        #[must_use]
        #[inline(always)]
        pub const fn ondemandclk(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Always allow clk_dac."]
        #[inline(always)]
        pub const fn set_ondemandclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Debug Halt."]
        #[must_use]
        #[inline(always)]
        pub const fn dbghalt(&self) -> super::vals::Dbghalt {
            let val = (self.0 >> 27usize) & 0x01;
            super::vals::Dbghalt::from_bits(val as u8)
        }
        #[doc = "Debug Halt."]
        #[inline(always)]
        pub const fn set_dbghalt(&mut self, val: super::vals::Dbghalt) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val.to_bits() as u32) & 0x01) << 27usize);
        }
        #[doc = "DAC Warmup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn warmuptime(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x07;
            val as u8
        }
        #[doc = "DAC Warmup Time."]
        #[inline(always)]
        pub const fn set_warmuptime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val as u32) & 0x07) << 28usize);
        }
    }
    impl Default for Cfg {
        #[inline(always)]
        fn default() -> Cfg {
            Cfg(0)
        }
    }
    impl core::fmt::Debug for Cfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfg")
                .field("diff", &self.diff())
                .field("sinemode", &self.sinemode())
                .field("sinereset", &self.sinereset())
                .field("ch0prescrst", &self.ch0prescrst())
                .field("refrsel", &self.refrsel())
                .field("presc", &self.presc())
                .field("timerovrflowperiod", &self.timerovrflowperiod())
                .field("refreshperiod", &self.refreshperiod())
                .field("biaskeepwarm", &self.biaskeepwarm())
                .field("dmawu", &self.dmawu())
                .field("ondemandclk", &self.ondemandclk())
                .field("dbghalt", &self.dbghalt())
                .field("warmuptime", &self.warmuptime())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfg {{ diff: {:?}, sinemode: {:?}, sinereset: {=bool:?}, ch0prescrst: {=bool:?}, refrsel: {:?}, presc: {=u8:?}, timerovrflowperiod: {:?}, refreshperiod: {:?}, biaskeepwarm: {=bool:?}, dmawu: {=bool:?}, ondemandclk: {=bool:?}, dbghalt: {:?}, warmuptime: {=u8:?} }}",
                self.diff(),
                self.sinemode(),
                self.sinereset(),
                self.ch0prescrst(),
                self.refrsel(),
                self.presc(),
                self.timerovrflowperiod(),
                self.refreshperiod(),
                self.biaskeepwarm(),
                self.dmawu(),
                self.ondemandclk(),
                self.dbghalt(),
                self.warmuptime()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch0cfg(pub u32);
    impl Ch0cfg {
        #[doc = "Channel 0 Conversion Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn convmode(&self) -> super::vals::Ch0cfgConvmode {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Ch0cfgConvmode::from_bits(val as u8)
        }
        #[doc = "Channel 0 Conversion Mode."]
        #[inline(always)]
        pub const fn set_convmode(&mut self, val: super::vals::Ch0cfgConvmode) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 0 Power Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn powermode(&self) -> super::vals::Ch0cfgPowermode {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Ch0cfgPowermode::from_bits(val as u8)
        }
        #[doc = "Channel 0 Power Mode."]
        #[inline(always)]
        pub const fn set_powermode(&mut self, val: super::vals::Ch0cfgPowermode) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 0 Trigger Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn trigmode(&self) -> super::vals::Ch0cfgTrigmode {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Ch0cfgTrigmode::from_bits(val as u8)
        }
        #[doc = "Channel 0 Trigger Mode."]
        #[inline(always)]
        pub const fn set_trigmode(&mut self, val: super::vals::Ch0cfgTrigmode) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Channel 0 Refresh Source."]
        #[must_use]
        #[inline(always)]
        pub const fn refreshsource(&self) -> super::vals::Ch0cfgRefreshsource {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Ch0cfgRefreshsource::from_bits(val as u8)
        }
        #[doc = "Channel 0 Refresh Source."]
        #[inline(always)]
        pub const fn set_refreshsource(&mut self, val: super::vals::Ch0cfgRefreshsource) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Channel 0 FIFO Low Watermark."]
        #[must_use]
        #[inline(always)]
        pub const fn fifodvl(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x03;
            val as u8
        }
        #[doc = "Channel 0 FIFO Low Watermark."]
        #[inline(always)]
        pub const fn set_fifodvl(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 11usize)) | (((val as u32) & 0x03) << 11usize);
        }
        #[doc = "Channel 0 High Cap Load Mode Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn highcaploaden(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 High Cap Load Mode Enable."]
        #[inline(always)]
        pub const fn set_highcaploaden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Channel 0 Keepwarm Mode Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn keepwarm(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Keepwarm Mode Enable."]
        #[inline(always)]
        pub const fn set_keepwarm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ch0cfg {
        #[inline(always)]
        fn default() -> Ch0cfg {
            Ch0cfg(0)
        }
    }
    impl core::fmt::Debug for Ch0cfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch0cfg")
                .field("convmode", &self.convmode())
                .field("powermode", &self.powermode())
                .field("trigmode", &self.trigmode())
                .field("refreshsource", &self.refreshsource())
                .field("fifodvl", &self.fifodvl())
                .field("highcaploaden", &self.highcaploaden())
                .field("keepwarm", &self.keepwarm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch0cfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch0cfg {{ convmode: {:?}, powermode: {:?}, trigmode: {:?}, refreshsource: {:?}, fifodvl: {=u8:?}, highcaploaden: {=bool:?}, keepwarm: {=bool:?} }}",
                self.convmode(),
                self.powermode(),
                self.trigmode(),
                self.refreshsource(),
                self.fifodvl(),
                self.highcaploaden(),
                self.keepwarm()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch0f(pub u32);
    impl Ch0f {
        #[doc = "Channel 0 Data."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Channel 0 Data."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Ch0f {
        #[inline(always)]
        fn default() -> Ch0f {
            Ch0f(0)
        }
    }
    impl core::fmt::Debug for Ch0f {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch0f").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch0f {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ch0f {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch1cfg(pub u32);
    impl Ch1cfg {
        #[doc = "Channel 1 Conversion Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn convmode(&self) -> super::vals::Ch1cfgConvmode {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Ch1cfgConvmode::from_bits(val as u8)
        }
        #[doc = "Channel 1 Conversion Mode."]
        #[inline(always)]
        pub const fn set_convmode(&mut self, val: super::vals::Ch1cfgConvmode) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Power Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn powermode(&self) -> super::vals::Ch1cfgPowermode {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Ch1cfgPowermode::from_bits(val as u8)
        }
        #[doc = "Channel 1 Power Mode."]
        #[inline(always)]
        pub const fn set_powermode(&mut self, val: super::vals::Ch1cfgPowermode) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 1 Trigger Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn trigmode(&self) -> super::vals::Ch1cfgTrigmode {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Ch1cfgTrigmode::from_bits(val as u8)
        }
        #[doc = "Channel 1 Trigger Mode."]
        #[inline(always)]
        pub const fn set_trigmode(&mut self, val: super::vals::Ch1cfgTrigmode) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Channel 1 Refresh Source."]
        #[must_use]
        #[inline(always)]
        pub const fn refreshsource(&self) -> super::vals::Ch1cfgRefreshsource {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Ch1cfgRefreshsource::from_bits(val as u8)
        }
        #[doc = "Channel 1 Refresh Source."]
        #[inline(always)]
        pub const fn set_refreshsource(&mut self, val: super::vals::Ch1cfgRefreshsource) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Channel 1 FIFO Low Watermark."]
        #[must_use]
        #[inline(always)]
        pub const fn fifodvl(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x03;
            val as u8
        }
        #[doc = "Channel 1 FIFO Low Watermark."]
        #[inline(always)]
        pub const fn set_fifodvl(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 11usize)) | (((val as u32) & 0x03) << 11usize);
        }
        #[doc = "Channel 1 High Cap Load Mode Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn highcaploaden(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 High Cap Load Mode Enable."]
        #[inline(always)]
        pub const fn set_highcaploaden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Channel 1 Keepwarm Mode Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn keepwarm(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Keepwarm Mode Enable."]
        #[inline(always)]
        pub const fn set_keepwarm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ch1cfg {
        #[inline(always)]
        fn default() -> Ch1cfg {
            Ch1cfg(0)
        }
    }
    impl core::fmt::Debug for Ch1cfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch1cfg")
                .field("convmode", &self.convmode())
                .field("powermode", &self.powermode())
                .field("trigmode", &self.trigmode())
                .field("refreshsource", &self.refreshsource())
                .field("fifodvl", &self.fifodvl())
                .field("highcaploaden", &self.highcaploaden())
                .field("keepwarm", &self.keepwarm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch1cfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch1cfg {{ convmode: {:?}, powermode: {:?}, trigmode: {:?}, refreshsource: {:?}, fifodvl: {=u8:?}, highcaploaden: {=bool:?}, keepwarm: {=bool:?} }}",
                self.convmode(),
                self.powermode(),
                self.trigmode(),
                self.refreshsource(),
                self.fifodvl(),
                self.highcaploaden(),
                self.keepwarm()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch1f(pub u32);
    impl Ch1f {
        #[doc = "Channel 1 Data."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Channel 1 Data."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Ch1f {
        #[inline(always)]
        fn default() -> Ch1f {
            Ch1f(0)
        }
    }
    impl core::fmt::Debug for Ch1f {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch1f").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch1f {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ch1f {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "DAC Channel 0 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DAC Channel 0 Enable."]
        #[inline(always)]
        pub const fn set_ch0en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DAC Channel 0 Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0dis(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DAC Channel 0 Disable."]
        #[inline(always)]
        pub const fn set_ch0dis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DAC Channel 1 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1en(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "DAC Channel 1 Enable."]
        #[inline(always)]
        pub const fn set_ch1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "DAC Channel 1 Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1dis(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "DAC Channel 1 Disable."]
        #[inline(always)]
        pub const fn set_ch1dis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CH0 WFIFO Flush."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0fifoflush(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 WFIFO Flush."]
        #[inline(always)]
        pub const fn set_ch0fifoflush(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CH1 WFIFO Flush."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1fifoflush(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 WFIFO Flush."]
        #[inline(always)]
        pub const fn set_ch1fifoflush(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Start Sine Wave Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn sinemodestart(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Start Sine Wave Generation."]
        #[inline(always)]
        pub const fn set_sinemodestart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Stop Sine Wave Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn sinemodestop(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Stop Sine Wave Generation."]
        #[inline(always)]
        pub const fn set_sinemodestop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Cmd {
        #[inline(always)]
        fn default() -> Cmd {
            Cmd(0)
        }
    }
    impl core::fmt::Debug for Cmd {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmd")
                .field("ch0en", &self.ch0en())
                .field("ch0dis", &self.ch0dis())
                .field("ch1en", &self.ch1en())
                .field("ch1dis", &self.ch1dis())
                .field("ch0fifoflush", &self.ch0fifoflush())
                .field("ch1fifoflush", &self.ch1fifoflush())
                .field("sinemodestart", &self.sinemodestart())
                .field("sinemodestop", &self.sinemodestop())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ ch0en: {=bool:?}, ch0dis: {=bool:?}, ch1en: {=bool:?}, ch1dis: {=bool:?}, ch0fifoflush: {=bool:?}, ch1fifoflush: {=bool:?}, sinemodestart: {=bool:?}, sinemodestop: {=bool:?} }}",
                self.ch0en(),
                self.ch0dis(),
                self.ch1en(),
                self.ch1dis(),
                self.ch0fifoflush(),
                self.ch1fifoflush(),
                self.sinemodestart(),
                self.sinemodestop()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct En(pub u32);
    impl En {
        #[doc = "VDAC Module Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VDAC Module Enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Disablement busy status."]
        #[must_use]
        #[inline(always)]
        pub const fn disabling(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Disablement busy status."]
        #[inline(always)]
        pub const fn set_disabling(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for En {
        #[inline(always)]
        fn default() -> En {
            En(0)
        }
    }
    impl core::fmt::Debug for En {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("En")
                .field("en", &self.en())
                .field("disabling", &self.disabling())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for En {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "En {{ en: {=bool:?}, disabling: {=bool:?} }}",
                self.en(),
                self.disabling()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "CH0 Conversion Done Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0cd(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Conversion Done Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0cd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CH1 Conversion Done Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1cd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Conversion Done Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1cd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CH0 Data Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0of(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Data Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0of(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "CH1 Data Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1of(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Data Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1of(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CH0 Data Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0uf(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Data Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CH1 Data Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1uf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Data Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "ABUS Allocation Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn abusallocerr(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "ABUS Allocation Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_abusallocerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "CH0 Data Valid Level Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0dvl(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Data Valid Level Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0dvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "CH1 Data Valid Level Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1dvl(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Data Valid Level Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1dvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "ABUS Input Conflict Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn abusinputconflict(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "ABUS Input Conflict Interrupt Flag."]
        #[inline(always)]
        pub const fn set_abusinputconflict(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
    }
    impl Default for Ien {
        #[inline(always)]
        fn default() -> Ien {
            Ien(0)
        }
    }
    impl core::fmt::Debug for Ien {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ien")
                .field("ch0cd", &self.ch0cd())
                .field("ch1cd", &self.ch1cd())
                .field("ch0of", &self.ch0of())
                .field("ch1of", &self.ch1of())
                .field("ch0uf", &self.ch0uf())
                .field("ch1uf", &self.ch1uf())
                .field("abusallocerr", &self.abusallocerr())
                .field("ch0dvl", &self.ch0dvl())
                .field("ch1dvl", &self.ch1dvl())
                .field("abusinputconflict", &self.abusinputconflict())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ ch0cd: {=bool:?}, ch1cd: {=bool:?}, ch0of: {=bool:?}, ch1of: {=bool:?}, ch0uf: {=bool:?}, ch1uf: {=bool:?}, abusallocerr: {=bool:?}, ch0dvl: {=bool:?}, ch1dvl: {=bool:?}, abusinputconflict: {=bool:?} }}",
                self.ch0cd(),
                self.ch1cd(),
                self.ch0of(),
                self.ch1of(),
                self.ch0uf(),
                self.ch1uf(),
                self.abusallocerr(),
                self.ch0dvl(),
                self.ch1dvl(),
                self.abusinputconflict()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "CH0 Conversion Done Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0cd(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Conversion Done Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0cd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CH1 Conversion Done Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1cd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Conversion Done Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1cd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CH0 Data Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0of(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Data Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0of(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "CH1 Data Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1of(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Data Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1of(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CH0 Data Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0uf(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Data Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CH1 Data Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1uf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Data Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "ABUS Port Allocation Error Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn abusallocerr(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "ABUS Port Allocation Error Flag."]
        #[inline(always)]
        pub const fn set_abusallocerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "CH0 Data Valid Level Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0dvl(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Data Valid Level Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0dvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "CH1 Data Valid Level Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1dvl(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Data Valid Level Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1dvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "ABUS Input Conflict Error Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn abusinputconflict(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "ABUS Input Conflict Error Flag."]
        #[inline(always)]
        pub const fn set_abusinputconflict(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
    }
    impl Default for If {
        #[inline(always)]
        fn default() -> If {
            If(0)
        }
    }
    impl core::fmt::Debug for If {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("If")
                .field("ch0cd", &self.ch0cd())
                .field("ch1cd", &self.ch1cd())
                .field("ch0of", &self.ch0of())
                .field("ch1of", &self.ch1of())
                .field("ch0uf", &self.ch0uf())
                .field("ch1uf", &self.ch1uf())
                .field("abusallocerr", &self.abusallocerr())
                .field("ch0dvl", &self.ch0dvl())
                .field("ch1dvl", &self.ch1dvl())
                .field("abusinputconflict", &self.abusinputconflict())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ ch0cd: {=bool:?}, ch1cd: {=bool:?}, ch0of: {=bool:?}, ch1of: {=bool:?}, ch0uf: {=bool:?}, ch1uf: {=bool:?}, abusallocerr: {=bool:?}, ch0dvl: {=bool:?}, ch1dvl: {=bool:?}, abusinputconflict: {=bool:?} }}",
                self.ch0cd(),
                self.ch1cd(),
                self.ch0of(),
                self.ch1of(),
                self.ch0uf(),
                self.ch1uf(),
                self.abusallocerr(),
                self.ch0dvl(),
                self.ch1dvl(),
                self.abusinputconflict()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ipversion(pub u32);
    impl Ipversion {
        #[doc = "IPVERSION."]
        #[must_use]
        #[inline(always)]
        pub const fn ipversion(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "IPVERSION."]
        #[inline(always)]
        pub const fn set_ipversion(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ipversion {
        #[inline(always)]
        fn default() -> Ipversion {
            Ipversion(0)
        }
    }
    impl core::fmt::Debug for Ipversion {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ipversion")
                .field("ipversion", &self.ipversion())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ipversion {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ipversion {{ ipversion: {=u32:?} }}", self.ipversion())
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Outctrl(pub u32);
    impl Outctrl {
        #[doc = "CH0 Main Output Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mainoutench0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Main Output Enable."]
        #[inline(always)]
        pub const fn set_mainoutench0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CH1 Main Output Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mainoutench1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Main Output Enable."]
        #[inline(always)]
        pub const fn set_mainoutench1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CH0 Alternative Output Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn auxoutench0(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Alternative Output Enable."]
        #[inline(always)]
        pub const fn set_auxoutench0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "CH1 Alternative Output Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn auxoutench1(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Alternative Output Enable."]
        #[inline(always)]
        pub const fn set_auxoutench1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CH1 Main and Alternative Output Short."]
        #[must_use]
        #[inline(always)]
        pub const fn shortch0(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Main and Alternative Output Short."]
        #[inline(always)]
        pub const fn set_shortch0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CH0 Main and Alternative Output Short."]
        #[must_use]
        #[inline(always)]
        pub const fn shortch1(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Main and Alternative Output Short."]
        #[inline(always)]
        pub const fn set_shortch1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "CH0 ABUS Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn abusportselch0(&self) -> super::vals::Abusportselch0 {
            let val = (self.0 >> 12usize) & 0x07;
            super::vals::Abusportselch0::from_bits(val as u8)
        }
        #[doc = "CH0 ABUS Port Select."]
        #[inline(always)]
        pub const fn set_abusportselch0(&mut self, val: super::vals::Abusportselch0) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val.to_bits() as u32) & 0x07) << 12usize);
        }
        #[doc = "CH0 ABUS Pin Select."]
        #[must_use]
        #[inline(always)]
        pub const fn abuspinselch0(&self) -> u8 {
            let val = (self.0 >> 15usize) & 0x3f;
            val as u8
        }
        #[doc = "CH0 ABUS Pin Select."]
        #[inline(always)]
        pub const fn set_abuspinselch0(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 15usize)) | (((val as u32) & 0x3f) << 15usize);
        }
        #[doc = "CH1 ABUS Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn abusportselch1(&self) -> super::vals::Abusportselch1 {
            let val = (self.0 >> 22usize) & 0x07;
            super::vals::Abusportselch1::from_bits(val as u8)
        }
        #[doc = "CH1 ABUS Port Select."]
        #[inline(always)]
        pub const fn set_abusportselch1(&mut self, val: super::vals::Abusportselch1) {
            self.0 = (self.0 & !(0x07 << 22usize)) | (((val.to_bits() as u32) & 0x07) << 22usize);
        }
        #[doc = "CH1 ABUS Pin Select."]
        #[must_use]
        #[inline(always)]
        pub const fn abuspinselch1(&self) -> u8 {
            let val = (self.0 >> 25usize) & 0x3f;
            val as u8
        }
        #[doc = "CH1 ABUS Pin Select."]
        #[inline(always)]
        pub const fn set_abuspinselch1(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 25usize)) | (((val as u32) & 0x3f) << 25usize);
        }
    }
    impl Default for Outctrl {
        #[inline(always)]
        fn default() -> Outctrl {
            Outctrl(0)
        }
    }
    impl core::fmt::Debug for Outctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Outctrl")
                .field("mainoutench0", &self.mainoutench0())
                .field("mainoutench1", &self.mainoutench1())
                .field("auxoutench0", &self.auxoutench0())
                .field("auxoutench1", &self.auxoutench1())
                .field("shortch0", &self.shortch0())
                .field("shortch1", &self.shortch1())
                .field("abusportselch0", &self.abusportselch0())
                .field("abuspinselch0", &self.abuspinselch0())
                .field("abusportselch1", &self.abusportselch1())
                .field("abuspinselch1", &self.abuspinselch1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Outctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Outctrl {{ mainoutench0: {=bool:?}, mainoutench1: {=bool:?}, auxoutench0: {=bool:?}, auxoutench1: {=bool:?}, shortch0: {=bool:?}, shortch1: {=bool:?}, abusportselch0: {:?}, abuspinselch0: {=u8:?}, abusportselch1: {:?}, abuspinselch1: {=u8:?} }}",
                self.mainoutench0(),
                self.mainoutench1(),
                self.auxoutench0(),
                self.auxoutench1(),
                self.shortch0(),
                self.shortch1(),
                self.abusportselch0(),
                self.abuspinselch0(),
                self.abusportselch1(),
                self.abuspinselch1()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Outtimercfg(pub u32);
    impl Outtimercfg {
        #[doc = "CH0 Output Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0outholdtime(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "CH0 Output Hold Time."]
        #[inline(always)]
        pub const fn set_ch0outholdtime(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "CH1 Output Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1outholdtime(&self) -> u16 {
            let val = (self.0 >> 15usize) & 0x03ff;
            val as u16
        }
        #[doc = "CH1 Output Hold Time."]
        #[inline(always)]
        pub const fn set_ch1outholdtime(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 15usize)) | (((val as u32) & 0x03ff) << 15usize);
        }
    }
    impl Default for Outtimercfg {
        #[inline(always)]
        fn default() -> Outtimercfg {
            Outtimercfg(0)
        }
    }
    impl core::fmt::Debug for Outtimercfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Outtimercfg")
                .field("ch0outholdtime", &self.ch0outholdtime())
                .field("ch1outholdtime", &self.ch1outholdtime())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Outtimercfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Outtimercfg {{ ch0outholdtime: {=u16:?}, ch1outholdtime: {=u16:?} }}",
                self.ch0outholdtime(),
                self.ch1outholdtime()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Channel 0 Enabled Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0ens(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Enabled Status."]
        #[inline(always)]
        pub const fn set_ch0ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Enabled Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1ens(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Enabled Status."]
        #[inline(always)]
        pub const fn set_ch1ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 0 Warmed Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0warm(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Warmed Status."]
        #[inline(always)]
        pub const fn set_ch0warm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 1 Warmed Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1warm(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Warmed Status."]
        #[inline(always)]
        pub const fn set_ch1warm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 0 FIFO Full Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0fifofull(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 FIFO Full Status."]
        #[inline(always)]
        pub const fn set_ch0fifofull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 1 FIFO Full Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1fifofull(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 FIFO Full Status."]
        #[inline(always)]
        pub const fn set_ch1fifofull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 0 FIFO Valid Count."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0fifocnt(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Channel 0 FIFO Valid Count."]
        #[inline(always)]
        pub const fn set_ch0fifocnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Channel 1 FIFO Valid Count."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1fifocnt(&self) -> u8 {
            let val = (self.0 >> 15usize) & 0x07;
            val as u8
        }
        #[doc = "Channel 1 FIFO Valid Count."]
        #[inline(always)]
        pub const fn set_ch1fifocnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 15usize)) | (((val as u32) & 0x07) << 15usize);
        }
        #[doc = "Channel 0 Current Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0currentstate(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Current Status."]
        #[inline(always)]
        pub const fn set_ch0currentstate(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Channel 1 Current Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1currentstate(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Current Status."]
        #[inline(always)]
        pub const fn set_ch1currentstate(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Channel 0 FIFO Empty Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0fifoempty(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 FIFO Empty Status."]
        #[inline(always)]
        pub const fn set_ch0fifoempty(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Channel 1 FIFO Empty Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1fifoempty(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 FIFO Empty Status."]
        #[inline(always)]
        pub const fn set_ch1fifoempty(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "CH0 FIFO Flush Sync Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0fifoflbusy(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 FIFO Flush Sync Busy."]
        #[inline(always)]
        pub const fn set_ch0fifoflbusy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "CH1 FIFO Flush Sync Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1fifoflbusy(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 FIFO Flush Sync Busy."]
        #[inline(always)]
        pub const fn set_ch1fifoflbusy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "ABUS Input Conflict Status."]
        #[must_use]
        #[inline(always)]
        pub const fn abusinputconflict(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "ABUS Input Conflict Status."]
        #[inline(always)]
        pub const fn set_abusinputconflict(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Sine Wave Output Status on Channel."]
        #[must_use]
        #[inline(always)]
        pub const fn sineactive(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Sine Wave Output Status on Channel."]
        #[inline(always)]
        pub const fn set_sineactive(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "ABUS Allocation Error Status."]
        #[must_use]
        #[inline(always)]
        pub const fn abusallocerr(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "ABUS Allocation Error Status."]
        #[inline(always)]
        pub const fn set_abusallocerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Sync Busy Combined."]
        #[must_use]
        #[inline(always)]
        pub const fn syncbusy(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Sync Busy Combined."]
        #[inline(always)]
        pub const fn set_syncbusy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Status {
        #[inline(always)]
        fn default() -> Status {
            Status(0)
        }
    }
    impl core::fmt::Debug for Status {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Status")
                .field("ch0ens", &self.ch0ens())
                .field("ch1ens", &self.ch1ens())
                .field("ch0warm", &self.ch0warm())
                .field("ch1warm", &self.ch1warm())
                .field("ch0fifofull", &self.ch0fifofull())
                .field("ch1fifofull", &self.ch1fifofull())
                .field("ch0fifocnt", &self.ch0fifocnt())
                .field("ch1fifocnt", &self.ch1fifocnt())
                .field("ch0currentstate", &self.ch0currentstate())
                .field("ch1currentstate", &self.ch1currentstate())
                .field("ch0fifoempty", &self.ch0fifoempty())
                .field("ch1fifoempty", &self.ch1fifoempty())
                .field("ch0fifoflbusy", &self.ch0fifoflbusy())
                .field("ch1fifoflbusy", &self.ch1fifoflbusy())
                .field("abusinputconflict", &self.abusinputconflict())
                .field("sineactive", &self.sineactive())
                .field("abusallocerr", &self.abusallocerr())
                .field("syncbusy", &self.syncbusy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ ch0ens: {=bool:?}, ch1ens: {=bool:?}, ch0warm: {=bool:?}, ch1warm: {=bool:?}, ch0fifofull: {=bool:?}, ch1fifofull: {=bool:?}, ch0fifocnt: {=u8:?}, ch1fifocnt: {=u8:?}, ch0currentstate: {=bool:?}, ch1currentstate: {=bool:?}, ch0fifoempty: {=bool:?}, ch1fifoempty: {=bool:?}, ch0fifoflbusy: {=bool:?}, ch1fifoflbusy: {=bool:?}, abusinputconflict: {=bool:?}, sineactive: {=bool:?}, abusallocerr: {=bool:?}, syncbusy: {=bool:?} }}",
                self.ch0ens(),
                self.ch1ens(),
                self.ch0warm(),
                self.ch1warm(),
                self.ch0fifofull(),
                self.ch1fifofull(),
                self.ch0fifocnt(),
                self.ch1fifocnt(),
                self.ch0currentstate(),
                self.ch1currentstate(),
                self.ch0fifoempty(),
                self.ch1fifoempty(),
                self.ch0fifoflbusy(),
                self.ch1fifoflbusy(),
                self.abusinputconflict(),
                self.sineactive(),
                self.abusallocerr(),
                self.syncbusy()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swrst(pub u32);
    impl Swrst {
        #[doc = "Software reset command."]
        #[must_use]
        #[inline(always)]
        pub const fn swrst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Software reset command."]
        #[inline(always)]
        pub const fn set_swrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Software reset busy status."]
        #[must_use]
        #[inline(always)]
        pub const fn resetting(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Software reset busy status."]
        #[inline(always)]
        pub const fn set_resetting(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Swrst {
        #[inline(always)]
        fn default() -> Swrst {
            Swrst(0)
        }
    }
    impl core::fmt::Debug for Swrst {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swrst")
                .field("swrst", &self.swrst())
                .field("resetting", &self.resetting())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swrst {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swrst {{ swrst: {=bool:?}, resetting: {=bool:?} }}",
                self.swrst(),
                self.resetting()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Abusportselch0 {
        #[doc = "No GPIO Selected for CH0 ABUS Output."]
        None = 0x0,
        #[doc = "Port A Selected."]
        Porta = 0x01,
        #[doc = "Port B Selected."]
        Portb = 0x02,
        #[doc = "Port C Selected."]
        Portc = 0x03,
        #[doc = "Port D Selected."]
        Portd = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Abusportselch0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Abusportselch0 {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Abusportselch0 {
        #[inline(always)]
        fn from(val: u8) -> Abusportselch0 {
            Abusportselch0::from_bits(val)
        }
    }
    impl From<Abusportselch0> for u8 {
        #[inline(always)]
        fn from(val: Abusportselch0) -> u8 {
            Abusportselch0::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Abusportselch1 {
        #[doc = "No GPIO Selected for CH1 ABUS Output."]
        None = 0x0,
        #[doc = "Port A Selected."]
        Porta = 0x01,
        #[doc = "Port B Selected."]
        Portb = 0x02,
        #[doc = "Port C Selected."]
        Portc = 0x03,
        #[doc = "Port D Selected."]
        Portd = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Abusportselch1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Abusportselch1 {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Abusportselch1 {
        #[inline(always)]
        fn from(val: u8) -> Abusportselch1 {
            Abusportselch1::from_bits(val)
        }
    }
    impl From<Abusportselch1> for u8 {
        #[inline(always)]
        fn from(val: Abusportselch1) -> u8 {
            Abusportselch1::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0cfgConvmode {
        #[doc = "DAC channel 0 is set in continuous mode."]
        Continuous = 0x0,
        #[doc = "DAC channel 0 is set in sample/shut off mode."]
        Sampleoff = 0x01,
    }
    impl Ch0cfgConvmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0cfgConvmode {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0cfgConvmode {
        #[inline(always)]
        fn from(val: u8) -> Ch0cfgConvmode {
            Ch0cfgConvmode::from_bits(val)
        }
    }
    impl From<Ch0cfgConvmode> for u8 {
        #[inline(always)]
        fn from(val: Ch0cfgConvmode) -> u8 {
            Ch0cfgConvmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0cfgPowermode {
        #[doc = "Default is High Power Mode."]
        Highpower = 0x0,
        #[doc = "Set this bit for Low Power Mode."]
        Lowpower = 0x01,
    }
    impl Ch0cfgPowermode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0cfgPowermode {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0cfgPowermode {
        #[inline(always)]
        fn from(val: u8) -> Ch0cfgPowermode {
            Ch0cfgPowermode::from_bits(val)
        }
    }
    impl From<Ch0cfgPowermode> for u8 {
        #[inline(always)]
        fn from(val: Ch0cfgPowermode) -> u8 {
            Ch0cfgPowermode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0cfgRefreshsource {
        #[doc = "No Refresh Source Selected for Channel 0."]
        None = 0x0,
        #[doc = "Channel 0 Refresh triggered by Refresh Timer Overflow."]
        Refreshtimer = 0x01,
        #[doc = "Channel 0 Refresh triggered by Sync PRS. PRS Trigger should have the same clock group as VDAC."]
        Syncprs = 0x02,
        #[doc = "Channel 0 Refresh triggered by Async PRS."]
        Asyncprs = 0x03,
    }
    impl Ch0cfgRefreshsource {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0cfgRefreshsource {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0cfgRefreshsource {
        #[inline(always)]
        fn from(val: u8) -> Ch0cfgRefreshsource {
            Ch0cfgRefreshsource::from_bits(val)
        }
    }
    impl From<Ch0cfgRefreshsource> for u8 {
        #[inline(always)]
        fn from(val: Ch0cfgRefreshsource) -> u8 {
            Ch0cfgRefreshsource::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0cfgTrigmode {
        #[doc = "No Conversion Trigger Source Selected for Channel 0."]
        None = 0x0,
        #[doc = "Channel 0 is triggered by Channel 0 FIFO (CH0F) write."]
        Sw = 0x01,
        #[doc = "Channel 0 is triggered by Sync PRS input. PRS Trigger should have the same clock group as VDAC."]
        Syncprs = 0x02,
        #[doc = "Channel 0 is triggered by LESENSE. Chips with LESENSE only (EFR32FG25)."]
        Lesense = 0x03,
        #[doc = "Channel 0 is triggered by Internal Timer Overflow."]
        Internaltimer = 0x04,
        #[doc = "Channel 0 is triggered by Async PRS input."]
        Asyncprs = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Ch0cfgTrigmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0cfgTrigmode {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0cfgTrigmode {
        #[inline(always)]
        fn from(val: u8) -> Ch0cfgTrigmode {
            Ch0cfgTrigmode::from_bits(val)
        }
    }
    impl From<Ch0cfgTrigmode> for u8 {
        #[inline(always)]
        fn from(val: Ch0cfgTrigmode) -> u8 {
            Ch0cfgTrigmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1cfgConvmode {
        #[doc = "DAC channel 1 is set in continuous mode."]
        Continuous = 0x0,
        #[doc = "DAC channel 1 is set in sample/shut off mode."]
        Sampleoff = 0x01,
    }
    impl Ch1cfgConvmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1cfgConvmode {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1cfgConvmode {
        #[inline(always)]
        fn from(val: u8) -> Ch1cfgConvmode {
            Ch1cfgConvmode::from_bits(val)
        }
    }
    impl From<Ch1cfgConvmode> for u8 {
        #[inline(always)]
        fn from(val: Ch1cfgConvmode) -> u8 {
            Ch1cfgConvmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1cfgPowermode {
        #[doc = "Default is High Power Mode."]
        Highpower = 0x0,
        #[doc = "Set this bit for Low Power Mode."]
        Lowpower = 0x01,
    }
    impl Ch1cfgPowermode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1cfgPowermode {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1cfgPowermode {
        #[inline(always)]
        fn from(val: u8) -> Ch1cfgPowermode {
            Ch1cfgPowermode::from_bits(val)
        }
    }
    impl From<Ch1cfgPowermode> for u8 {
        #[inline(always)]
        fn from(val: Ch1cfgPowermode) -> u8 {
            Ch1cfgPowermode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1cfgRefreshsource {
        #[doc = "No Refresh Source Selected."]
        None = 0x0,
        #[doc = "CH1 Refresh Triggered by Refresh Timer Overflow."]
        Refreshtimer = 0x01,
        #[doc = "CH1 Refresh Triggered by Sync PRS. PRS Trigger should have the same clock group as VDAC."]
        Syncprs = 0x02,
        #[doc = "CH1 Refresh Triggered by Async PRS."]
        Asyncprs = 0x03,
    }
    impl Ch1cfgRefreshsource {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1cfgRefreshsource {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1cfgRefreshsource {
        #[inline(always)]
        fn from(val: u8) -> Ch1cfgRefreshsource {
            Ch1cfgRefreshsource::from_bits(val)
        }
    }
    impl From<Ch1cfgRefreshsource> for u8 {
        #[inline(always)]
        fn from(val: Ch1cfgRefreshsource) -> u8 {
            Ch1cfgRefreshsource::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1cfgTrigmode {
        #[doc = "No Conversion Trigger Source Selected for Channel 1."]
        None = 0x0,
        #[doc = "Channel 1 is triggered by Channel 1 FIFO (CH1F) write."]
        Sw = 0x01,
        #[doc = "Channel 1 is triggered by Sync PRS input.PRS Trigger should have the same clock group as VDAC."]
        Syncprs = 0x02,
        #[doc = "Channel 1 is triggered by LESENSE. Chips with LESENSE only (EFR32FG25)."]
        Lesense = 0x03,
        #[doc = "Channel 1 is triggered by Internal Timer Overflow."]
        Internaltimer = 0x04,
        #[doc = "Channel 1 is triggered by Async PRS input."]
        Asyncprs = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Ch1cfgTrigmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1cfgTrigmode {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1cfgTrigmode {
        #[inline(always)]
        fn from(val: u8) -> Ch1cfgTrigmode {
            Ch1cfgTrigmode::from_bits(val)
        }
    }
    impl From<Ch1cfgTrigmode> for u8 {
        #[inline(always)]
        fn from(val: Ch1cfgTrigmode) -> u8 {
            Ch1cfgTrigmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dbghalt {
        #[doc = "Continue operation as normal during debug mode."]
        Normal = 0x0,
        #[doc = "Complete the current conversion and then halt during debug mode."]
        Halt = 0x01,
    }
    impl Dbghalt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dbghalt {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dbghalt {
        #[inline(always)]
        fn from(val: u8) -> Dbghalt {
            Dbghalt::from_bits(val)
        }
    }
    impl From<Dbghalt> for u8 {
        #[inline(always)]
        fn from(val: Dbghalt) -> u8 {
            Dbghalt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Diff {
        #[doc = "Single ended output."]
        Singleended = 0x0,
        #[doc = "Differential output."]
        Differential = 0x01,
    }
    impl Diff {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Diff {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Diff {
        #[inline(always)]
        fn from(val: u8) -> Diff {
            Diff::from_bits(val)
        }
    }
    impl From<Diff> for u8 {
        #[inline(always)]
        fn from(val: Diff) -> u8 {
            Diff::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Refreshperiod {
        #[doc = "All channels with enabled refresh are refreshed every 2 CLK_REFRESH cycles."]
        Cycles2 = 0x0,
        #[doc = "All channels with enabled refresh are refreshed every 4 CLK_REFRESH cycles."]
        Cycles4 = 0x01,
        #[doc = "All channels with enabled refresh are refreshed every 8 CLK_REFRESH cycles."]
        Cycles8 = 0x02,
        #[doc = "All channels with enabled refresh are refreshed every 16 CLK_REFRESH cycles."]
        Cycles16 = 0x03,
        #[doc = "All channels with enabled refresh are refreshed every 32 CLK_REFRESH cycles."]
        Cycles32 = 0x04,
        #[doc = "All channels with enabled refresh are refreshed every 64 CLK_REFRESH cycles."]
        Cycles64 = 0x05,
        #[doc = "All channels with enabled refresh are refreshed every 128 CLK_REFRESH cycles."]
        Cycles128 = 0x06,
        #[doc = "All channels with enabled refresh are refreshed every 256 CLK_REFRESH cycles."]
        Cycles256 = 0x07,
    }
    impl Refreshperiod {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Refreshperiod {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Refreshperiod {
        #[inline(always)]
        fn from(val: u8) -> Refreshperiod {
            Refreshperiod::from_bits(val)
        }
    }
    impl From<Refreshperiod> for u8 {
        #[inline(always)]
        fn from(val: Refreshperiod) -> u8 {
            Refreshperiod::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Refrsel {
        #[doc = "Internal 1.25 V bandgap reference."]
        V125 = 0x0,
        #[doc = "Internal 2.5 V bandgap reference."]
        V25 = 0x01,
        #[doc = "AVDD reference."]
        Vdd = 0x02,
        #[doc = "External pin reference."]
        Ext = 0x03,
    }
    impl Refrsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Refrsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Refrsel {
        #[inline(always)]
        fn from(val: u8) -> Refrsel {
            Refrsel::from_bits(val)
        }
    }
    impl From<Refrsel> for u8 {
        #[inline(always)]
        fn from(val: Refrsel) -> u8 {
            Refrsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sinemode {
        #[doc = "Sine mode disabled. Sine reset to 0 degrees."]
        Dissinemode = 0x0,
        #[doc = "Sine mode enabled."]
        Ensinemode = 0x01,
    }
    impl Sinemode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sinemode {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sinemode {
        #[inline(always)]
        fn from(val: u8) -> Sinemode {
            Sinemode::from_bits(val)
        }
    }
    impl From<Sinemode> for u8 {
        #[inline(always)]
        fn from(val: Sinemode) -> u8 {
            Sinemode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Timerovrflowperiod {
        #[doc = "The Timer overflows every 2 Prescaled CLK_DAC cycles."]
        Cycles2 = 0x0,
        #[doc = "The Timer overflows every 4 Prescaled CLK_DAC cycles."]
        Cycles4 = 0x01,
        #[doc = "The Timer overflows every 8 Prescaled CLK_DAC cycles."]
        Cycles8 = 0x02,
        #[doc = "The Timer overflows every 16 Prescaled CLK_DAC cycles."]
        Cycles16 = 0x03,
        #[doc = "The Timer overflows every 32 Prescaled CLK_DAC cycles."]
        Cycles32 = 0x04,
        #[doc = "The Timer overflows every 64 Prescaled CLK_DAC cycles."]
        Cycles64 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Timerovrflowperiod {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Timerovrflowperiod {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Timerovrflowperiod {
        #[inline(always)]
        fn from(val: u8) -> Timerovrflowperiod {
            Timerovrflowperiod::from_bits(val)
        }
    }
    impl From<Timerovrflowperiod> for u8 {
        #[inline(always)]
        fn from(val: Timerovrflowperiod) -> u8 {
            Timerovrflowperiod::to_bits(val)
        }
    }
}
