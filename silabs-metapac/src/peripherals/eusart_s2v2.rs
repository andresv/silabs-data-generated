#[doc = "EUSART peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Eusart {
    ptr: *mut u8,
}
unsafe impl Send for Eusart {}
unsafe impl Sync for Eusart {}
impl Eusart {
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
    pub const fn cfg0(self) -> crate::common::Reg<regs::Cfg0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn cfg1(self) -> crate::common::Reg<regs::Cfg1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn cfg2(self) -> crate::common::Reg<regs::Cfg2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn framecfg(self) -> crate::common::Reg<regs::Framecfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn dtxdatcfg(self) -> crate::common::Reg<regs::Dtxdatcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn irhfcfg(self) -> crate::common::Reg<regs::Irhfcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "IrDA Low-Frequency Configuration. EUSART0 only (the low-frequency capable instance); reserved on EUSART1+."]
    #[inline(always)]
    pub const fn irlfcfg(self) -> crate::common::Reg<regs::Irlfcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn timingcfg(self) -> crate::common::Reg<regs::Timingcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn startframecfg(self) -> crate::common::Reg<regs::Startframecfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn sigframecfg(self) -> crate::common::Reg<regs::Sigframecfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn trigctrl(self) -> crate::common::Reg<regs::Trigctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "RX data, all 16 bits. Use it in synchronous mode and in asynchronous mode with DALICFG.DALIEN = 1. For asynchronous mode with DALIEN = 0, use rxdata_async."]
    #[inline(always)]
    pub const fn rxdata(self) -> crate::common::Reg<regs::Rxdata, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "RX data in asynchronous mode with DALICFG.DALIEN = 0. The same register as rxdata. A read pops one frame with its own parity and framing error bits."]
    #[inline(always)]
    pub const fn rxdata_async(self) -> crate::common::Reg<regs::RxdataAsync, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn rxdatap(self) -> crate::common::Reg<regs::Rxdatap, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "TX data, all 16 bits. Use it in synchronous mode and in asynchronous mode with DALICFG.DALIEN = 1. For asynchronous mode with DALIEN = 0, use txdata_async."]
    #[inline(always)]
    pub const fn txdata(self) -> crate::common::Reg<regs::Txdata, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "TX data and frame control bits in asynchronous mode with DALICFG.DALIEN = 0. The same register as txdata."]
    #[inline(always)]
    pub const fn txdata_async(self) -> crate::common::Reg<regs::TxdataAsync, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn syncbusy(self) -> crate::common::Reg<regs::Syncbusy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "No Description."]
    #[inline(always)]
    pub const fn dalicfg(self) -> crate::common::Reg<regs::Dalicfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn en_set(self) -> crate::common::Reg<regs::En, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1004usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn cfg0_set(self) -> crate::common::Reg<regs::Cfg0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1008usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn cfg1_set(self) -> crate::common::Reg<regs::Cfg1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x100cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn cfg2_set(self) -> crate::common::Reg<regs::Cfg2, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1010usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn framecfg_set(self) -> crate::common::Reg<regs::Framecfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1014usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn dtxdatcfg_set(self) -> crate::common::Reg<regs::Dtxdatcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1018usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn irhfcfg_set(self) -> crate::common::Reg<regs::Irhfcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x101cusize) as _) }
    }
    #[doc = "IrDA Low-Frequency Configuration. EUSART0 only (the low-frequency capable instance); reserved on EUSART1+. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn irlfcfg_set(self) -> crate::common::Reg<regs::Irlfcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1020usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn timingcfg_set(self) -> crate::common::Reg<regs::Timingcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1024usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn startframecfg_set(self) -> crate::common::Reg<regs::Startframecfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1028usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn sigframecfg_set(self) -> crate::common::Reg<regs::Sigframecfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x102cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn clkdiv_set(self) -> crate::common::Reg<regs::Clkdiv, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1030usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn trigctrl_set(self) -> crate::common::Reg<regs::Trigctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1034usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn cmd_set(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1038usize) as _) }
    }
    #[doc = "TX data and frame control bits in asynchronous mode with DALICFG.DALIEN = 0. The same register as txdata. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn txdata_async_set(self) -> crate::common::Reg<regs::TxdataAsync, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1044usize) as _) }
    }
    #[doc = "TX data, all 16 bits. Use it in synchronous mode and in asynchronous mode with DALICFG.DALIEN = 1. For asynchronous mode with DALIEN = 0, use txdata_async. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn txdata_set(self) -> crate::common::Reg<regs::Txdata, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1044usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x104cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn ien_set(self) -> crate::common::Reg<regs::Ien, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1050usize) as _) }
    }
    #[doc = "No Description. (write-1-to-set alias)"]
    #[inline(always)]
    pub const fn dalicfg_set(self) -> crate::common::Reg<regs::Dalicfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1058usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn en_clr(self) -> crate::common::Reg<regs::En, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2004usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn cfg0_clr(self) -> crate::common::Reg<regs::Cfg0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2008usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn cfg1_clr(self) -> crate::common::Reg<regs::Cfg1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x200cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn cfg2_clr(self) -> crate::common::Reg<regs::Cfg2, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2010usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn framecfg_clr(self) -> crate::common::Reg<regs::Framecfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2014usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn dtxdatcfg_clr(self) -> crate::common::Reg<regs::Dtxdatcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2018usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn irhfcfg_clr(self) -> crate::common::Reg<regs::Irhfcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x201cusize) as _) }
    }
    #[doc = "IrDA Low-Frequency Configuration. EUSART0 only (the low-frequency capable instance); reserved on EUSART1+. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn irlfcfg_clr(self) -> crate::common::Reg<regs::Irlfcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2020usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn timingcfg_clr(self) -> crate::common::Reg<regs::Timingcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2024usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn startframecfg_clr(self) -> crate::common::Reg<regs::Startframecfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2028usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn sigframecfg_clr(self) -> crate::common::Reg<regs::Sigframecfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x202cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn clkdiv_clr(self) -> crate::common::Reg<regs::Clkdiv, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2030usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn trigctrl_clr(self) -> crate::common::Reg<regs::Trigctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2034usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn cmd_clr(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2038usize) as _) }
    }
    #[doc = "TX data and frame control bits in asynchronous mode with DALICFG.DALIEN = 0. The same register as txdata. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn txdata_async_clr(self) -> crate::common::Reg<regs::TxdataAsync, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2044usize) as _) }
    }
    #[doc = "TX data, all 16 bits. Use it in synchronous mode and in asynchronous mode with DALICFG.DALIEN = 1. For asynchronous mode with DALIEN = 0, use txdata_async. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn txdata_clr(self) -> crate::common::Reg<regs::Txdata, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2044usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x204cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn ien_clr(self) -> crate::common::Reg<regs::Ien, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2050usize) as _) }
    }
    #[doc = "No Description. (write-1-to-clr alias)"]
    #[inline(always)]
    pub const fn dalicfg_clr(self) -> crate::common::Reg<regs::Dalicfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2058usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn en_tgl(self) -> crate::common::Reg<regs::En, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3004usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn cfg0_tgl(self) -> crate::common::Reg<regs::Cfg0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3008usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn cfg1_tgl(self) -> crate::common::Reg<regs::Cfg1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x300cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn cfg2_tgl(self) -> crate::common::Reg<regs::Cfg2, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3010usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn framecfg_tgl(self) -> crate::common::Reg<regs::Framecfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3014usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn dtxdatcfg_tgl(self) -> crate::common::Reg<regs::Dtxdatcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3018usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn irhfcfg_tgl(self) -> crate::common::Reg<regs::Irhfcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x301cusize) as _) }
    }
    #[doc = "IrDA Low-Frequency Configuration. EUSART0 only (the low-frequency capable instance); reserved on EUSART1+. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn irlfcfg_tgl(self) -> crate::common::Reg<regs::Irlfcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3020usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn timingcfg_tgl(self) -> crate::common::Reg<regs::Timingcfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3024usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn startframecfg_tgl(self) -> crate::common::Reg<regs::Startframecfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3028usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn sigframecfg_tgl(self) -> crate::common::Reg<regs::Sigframecfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x302cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn clkdiv_tgl(self) -> crate::common::Reg<regs::Clkdiv, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3030usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn trigctrl_tgl(self) -> crate::common::Reg<regs::Trigctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3034usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn cmd_tgl(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3038usize) as _) }
    }
    #[doc = "TX data and frame control bits in asynchronous mode with DALICFG.DALIEN = 0. The same register as txdata. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn txdata_async_tgl(self) -> crate::common::Reg<regs::TxdataAsync, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3044usize) as _) }
    }
    #[doc = "TX data, all 16 bits. Use it in synchronous mode and in asynchronous mode with DALICFG.DALIEN = 1. For asynchronous mode with DALIEN = 0, use txdata_async. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn txdata_tgl(self) -> crate::common::Reg<regs::Txdata, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3044usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn if_tgl(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x304cusize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn ien_tgl(self) -> crate::common::Reg<regs::Ien, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3050usize) as _) }
    }
    #[doc = "No Description. (write-1-to-tgl alias)"]
    #[inline(always)]
    pub const fn dalicfg_tgl(self) -> crate::common::Reg<regs::Dalicfg, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3058usize) as _) }
    }
}
pub mod regs {
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg0(pub u32);
    impl Cfg0 {
        #[doc = "Synchronous Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sync(&self) -> super::vals::Sync {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Sync::from_bits(val as u8)
        }
        #[doc = "Synchronous Mode."]
        #[inline(always)]
        pub const fn set_sync(&mut self, val: super::vals::Sync) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Loopback Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn loopbk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Loopback Enable."]
        #[inline(always)]
        pub const fn set_loopbk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Collision Check Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ccen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Collision Check Enable."]
        #[inline(always)]
        pub const fn set_ccen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Multi-Processor Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mpm(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-Processor Mode."]
        #[inline(always)]
        pub const fn set_mpm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Multi-Processor Address-Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn mpab(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-Processor Address-Bit."]
        #[inline(always)]
        pub const fn set_mpab(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Oversampling."]
        #[must_use]
        #[inline(always)]
        pub const fn ovs(&self) -> super::vals::Ovs {
            let val = (self.0 >> 5usize) & 0x07;
            super::vals::Ovs::from_bits(val as u8)
        }
        #[doc = "Oversampling."]
        #[inline(always)]
        pub const fn set_ovs(&mut self, val: super::vals::Ovs) {
            self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
        }
        #[doc = "Most Significant Bit First."]
        #[must_use]
        #[inline(always)]
        pub const fn msbf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Most Significant Bit First."]
        #[inline(always)]
        pub const fn set_msbf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Receiver Input Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn rxinv(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Input Invert."]
        #[inline(always)]
        pub const fn set_rxinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Transmitter output Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn txinv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter output Invert."]
        #[inline(always)]
        pub const fn set_txinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Automatic TX Tristate."]
        #[must_use]
        #[inline(always)]
        pub const fn autotri(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Automatic TX Tristate."]
        #[inline(always)]
        pub const fn set_autotri(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Skip Parity Error Frames."]
        #[must_use]
        #[inline(always)]
        pub const fn skipperrf(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Skip Parity Error Frames."]
        #[inline(always)]
        pub const fn set_skipperrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Halt DMA Read On Error."]
        #[must_use]
        #[inline(always)]
        pub const fn errsdma(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Halt DMA Read On Error."]
        #[inline(always)]
        pub const fn set_errsdma(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Disable RX On Error."]
        #[must_use]
        #[inline(always)]
        pub const fn errsrx(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Disable RX On Error."]
        #[inline(always)]
        pub const fn set_errsrx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Disable TX On Error."]
        #[must_use]
        #[inline(always)]
        pub const fn errstx(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Disable TX On Error."]
        #[inline(always)]
        pub const fn set_errstx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Majority Vote Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn mvdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Majority Vote Disable."]
        #[inline(always)]
        pub const fn set_mvdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "AUTOBAUD detection enable."]
        #[must_use]
        #[inline(always)]
        pub const fn autobauden(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "AUTOBAUD detection enable."]
        #[inline(always)]
        pub const fn set_autobauden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Cfg0 {
        #[inline(always)]
        fn default() -> Cfg0 {
            Cfg0(0)
        }
    }
    impl core::fmt::Debug for Cfg0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfg0")
                .field("sync", &self.sync())
                .field("loopbk", &self.loopbk())
                .field("ccen", &self.ccen())
                .field("mpm", &self.mpm())
                .field("mpab", &self.mpab())
                .field("ovs", &self.ovs())
                .field("msbf", &self.msbf())
                .field("rxinv", &self.rxinv())
                .field("txinv", &self.txinv())
                .field("autotri", &self.autotri())
                .field("skipperrf", &self.skipperrf())
                .field("errsdma", &self.errsdma())
                .field("errsrx", &self.errsrx())
                .field("errstx", &self.errstx())
                .field("mvdis", &self.mvdis())
                .field("autobauden", &self.autobauden())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfg0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfg0 {{ sync: {:?}, loopbk: {=bool:?}, ccen: {=bool:?}, mpm: {=bool:?}, mpab: {=bool:?}, ovs: {:?}, msbf: {=bool:?}, rxinv: {=bool:?}, txinv: {=bool:?}, autotri: {=bool:?}, skipperrf: {=bool:?}, errsdma: {=bool:?}, errsrx: {=bool:?}, errstx: {=bool:?}, mvdis: {=bool:?}, autobauden: {=bool:?} }}",
                self.sync(),
                self.loopbk(),
                self.ccen(),
                self.mpm(),
                self.mpab(),
                self.ovs(),
                self.msbf(),
                self.rxinv(),
                self.txinv(),
                self.autotri(),
                self.skipperrf(),
                self.errsdma(),
                self.errsrx(),
                self.errstx(),
                self.mvdis(),
                self.autobauden()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg1(pub u32);
    impl Cfg1 {
        #[doc = "Debug halt."]
        #[must_use]
        #[inline(always)]
        pub const fn dbghalt(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Debug halt."]
        #[inline(always)]
        pub const fn set_dbghalt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear-to-send Invert Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ctsinv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clear-to-send Invert Enable."]
        #[inline(always)]
        pub const fn set_ctsinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Clear-to-send Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ctsen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Clear-to-send Enable."]
        #[inline(always)]
        pub const fn set_ctsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Request-to-send Invert Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rtsinv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Request-to-send Invert Enable."]
        #[inline(always)]
        pub const fn set_rtsinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "RX Timeout."]
        #[must_use]
        #[inline(always)]
        pub const fn rxtimeout(&self) -> super::vals::Rxtimeout {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Rxtimeout::from_bits(val as u8)
        }
        #[doc = "RX Timeout."]
        #[inline(always)]
        pub const fn set_rxtimeout(&mut self, val: super::vals::Rxtimeout) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Transmitter DMA Wakeup. EUSART0 only; reserved on EUSART1+."]
        #[must_use]
        #[inline(always)]
        pub const fn txdmawu(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter DMA Wakeup. EUSART0 only; reserved on EUSART1+."]
        #[inline(always)]
        pub const fn set_txdmawu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Receiver DMA Wakeup. EUSART0 only; reserved on EUSART1+."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdmawu(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver DMA Wakeup. EUSART0 only; reserved on EUSART1+."]
        #[inline(always)]
        pub const fn set_rxdmawu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Start Frame Unblock Receiver."]
        #[must_use]
        #[inline(always)]
        pub const fn sfubrx(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Start Frame Unblock Receiver."]
        #[inline(always)]
        pub const fn set_sfubrx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "PRS RX Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxprsen(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "PRS RX Enable."]
        #[inline(always)]
        pub const fn set_rxprsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "TX FIFO Interrupt Watermark."]
        #[must_use]
        #[inline(always)]
        pub const fn txfiw(&self) -> super::vals::Txfiw {
            let val = (self.0 >> 16usize) & 0x0f;
            super::vals::Txfiw::from_bits(val as u8)
        }
        #[doc = "TX FIFO Interrupt Watermark."]
        #[inline(always)]
        pub const fn set_txfiw(&mut self, val: super::vals::Txfiw) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val.to_bits() as u32) & 0x0f) << 16usize);
        }
        #[doc = "Request-to-send RX FIFO Watermark."]
        #[must_use]
        #[inline(always)]
        pub const fn rtsrxfw(&self) -> super::vals::Rtsrxfw {
            let val = (self.0 >> 22usize) & 0x0f;
            super::vals::Rtsrxfw::from_bits(val as u8)
        }
        #[doc = "Request-to-send RX FIFO Watermark."]
        #[inline(always)]
        pub const fn set_rtsrxfw(&mut self, val: super::vals::Rtsrxfw) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val.to_bits() as u32) & 0x0f) << 22usize);
        }
        #[doc = "RX FIFO Interrupt Watermark."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfiw(&self) -> super::vals::Rxfiw {
            let val = (self.0 >> 27usize) & 0x0f;
            super::vals::Rxfiw::from_bits(val as u8)
        }
        #[doc = "RX FIFO Interrupt Watermark."]
        #[inline(always)]
        pub const fn set_rxfiw(&mut self, val: super::vals::Rxfiw) {
            self.0 = (self.0 & !(0x0f << 27usize)) | (((val.to_bits() as u32) & 0x0f) << 27usize);
        }
    }
    impl Default for Cfg1 {
        #[inline(always)]
        fn default() -> Cfg1 {
            Cfg1(0)
        }
    }
    impl core::fmt::Debug for Cfg1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfg1")
                .field("dbghalt", &self.dbghalt())
                .field("ctsinv", &self.ctsinv())
                .field("ctsen", &self.ctsen())
                .field("rtsinv", &self.rtsinv())
                .field("rxtimeout", &self.rxtimeout())
                .field("txdmawu", &self.txdmawu())
                .field("rxdmawu", &self.rxdmawu())
                .field("sfubrx", &self.sfubrx())
                .field("rxprsen", &self.rxprsen())
                .field("txfiw", &self.txfiw())
                .field("rtsrxfw", &self.rtsrxfw())
                .field("rxfiw", &self.rxfiw())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfg1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfg1 {{ dbghalt: {=bool:?}, ctsinv: {=bool:?}, ctsen: {=bool:?}, rtsinv: {=bool:?}, rxtimeout: {:?}, txdmawu: {=bool:?}, rxdmawu: {=bool:?}, sfubrx: {=bool:?}, rxprsen: {=bool:?}, txfiw: {:?}, rtsrxfw: {:?}, rxfiw: {:?} }}",
                self.dbghalt(),
                self.ctsinv(),
                self.ctsen(),
                self.rtsinv(),
                self.rxtimeout(),
                self.txdmawu(),
                self.rxdmawu(),
                self.sfubrx(),
                self.rxprsen(),
                self.txfiw(),
                self.rtsrxfw(),
                self.rxfiw()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg2(pub u32);
    impl Cfg2 {
        #[doc = "Main mode."]
        #[must_use]
        #[inline(always)]
        pub const fn master(&self) -> super::vals::Master {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Master::from_bits(val as u8)
        }
        #[doc = "Main mode."]
        #[inline(always)]
        pub const fn set_master(&mut self, val: super::vals::Master) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Clock Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn clkpol(&self) -> super::vals::Clkpol {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Clkpol::from_bits(val as u8)
        }
        #[doc = "Clock Polarity."]
        #[inline(always)]
        pub const fn set_clkpol(&mut self, val: super::vals::Clkpol) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Clock Edge for Setup/Sample."]
        #[must_use]
        #[inline(always)]
        pub const fn clkpha(&self) -> super::vals::Clkpha {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Clkpha::from_bits(val as u8)
        }
        #[doc = "Clock Edge for Setup/Sample."]
        #[inline(always)]
        pub const fn set_clkpha(&mut self, val: super::vals::Clkpha) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "Chip Select Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn csinv(&self) -> super::vals::Csinv {
            let val = (self.0 >> 3usize) & 0x01;
            super::vals::Csinv::from_bits(val as u8)
        }
        #[doc = "Chip Select Invert."]
        #[inline(always)]
        pub const fn set_csinv(&mut self, val: super::vals::Csinv) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
        }
        #[doc = "Always Transmit When RXFIFO Not Full."]
        #[must_use]
        #[inline(always)]
        pub const fn autotx(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Always Transmit When RXFIFO Not Full."]
        #[inline(always)]
        pub const fn set_autotx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Automatic Chip Select."]
        #[must_use]
        #[inline(always)]
        pub const fn autocs(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Automatic Chip Select."]
        #[inline(always)]
        pub const fn set_autocs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "PRS CLK Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn clkprsen(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "PRS CLK Enable."]
        #[inline(always)]
        pub const fn set_clkprsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Force Load to Shift Register."]
        #[must_use]
        #[inline(always)]
        pub const fn forceload(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Force Load to Shift Register."]
        #[inline(always)]
        pub const fn set_forceload(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Sync Clock Div."]
        #[must_use]
        #[inline(always)]
        pub const fn sdiv(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Sync Clock Div."]
        #[inline(always)]
        pub const fn set_sdiv(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Cfg2 {
        #[inline(always)]
        fn default() -> Cfg2 {
            Cfg2(0)
        }
    }
    impl core::fmt::Debug for Cfg2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfg2")
                .field("master", &self.master())
                .field("clkpol", &self.clkpol())
                .field("clkpha", &self.clkpha())
                .field("csinv", &self.csinv())
                .field("autotx", &self.autotx())
                .field("autocs", &self.autocs())
                .field("clkprsen", &self.clkprsen())
                .field("forceload", &self.forceload())
                .field("sdiv", &self.sdiv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfg2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfg2 {{ master: {:?}, clkpol: {:?}, clkpha: {:?}, csinv: {:?}, autotx: {=bool:?}, autocs: {=bool:?}, clkprsen: {=bool:?}, forceload: {=bool:?}, sdiv: {=u8:?} }}",
                self.master(),
                self.clkpol(),
                self.clkpha(),
                self.csinv(),
                self.autotx(),
                self.autocs(),
                self.clkprsen(),
                self.forceload(),
                self.sdiv()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clkdiv(pub u32);
    impl Clkdiv {
        #[doc = "Fractional Clock Divider."]
        #[must_use]
        #[inline(always)]
        pub const fn div(&self) -> u32 {
            let val = (self.0 >> 3usize) & 0x000f_ffff;
            val as u32
        }
        #[doc = "Fractional Clock Divider."]
        #[inline(always)]
        pub const fn set_div(&mut self, val: u32) {
            self.0 = (self.0 & !(0x000f_ffff << 3usize)) | (((val as u32) & 0x000f_ffff) << 3usize);
        }
    }
    impl Default for Clkdiv {
        #[inline(always)]
        fn default() -> Clkdiv {
            Clkdiv(0)
        }
    }
    impl core::fmt::Debug for Clkdiv {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clkdiv").field("div", &self.div()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clkdiv {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Clkdiv {{ div: {=u32:?} }}", self.div())
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Receiver Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Enable."]
        #[inline(always)]
        pub const fn set_rxen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Receiver Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdis(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Disable."]
        #[inline(always)]
        pub const fn set_rxdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Transmitter Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Enable."]
        #[inline(always)]
        pub const fn set_txen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Transmitter Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn txdis(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Disable."]
        #[inline(always)]
        pub const fn set_txdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Receiver Block Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxblocken(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Block Enable."]
        #[inline(always)]
        pub const fn set_rxblocken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Receiver Block Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxblockdis(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Block Disable."]
        #[inline(always)]
        pub const fn set_rxblockdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transmitter Tristate Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txtrien(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Tristate Enable."]
        #[inline(always)]
        pub const fn set_txtrien(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transmitter Tristate Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn txtridis(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Tristate Disable."]
        #[inline(always)]
        pub const fn set_txtridis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Clear TX FIFO."]
        #[must_use]
        #[inline(always)]
        pub const fn cleartx(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Clear TX FIFO."]
        #[inline(always)]
        pub const fn set_cleartx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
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
                .field("rxen", &self.rxen())
                .field("rxdis", &self.rxdis())
                .field("txen", &self.txen())
                .field("txdis", &self.txdis())
                .field("rxblocken", &self.rxblocken())
                .field("rxblockdis", &self.rxblockdis())
                .field("txtrien", &self.txtrien())
                .field("txtridis", &self.txtridis())
                .field("cleartx", &self.cleartx())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ rxen: {=bool:?}, rxdis: {=bool:?}, txen: {=bool:?}, txdis: {=bool:?}, rxblocken: {=bool:?}, rxblockdis: {=bool:?}, txtrien: {=bool:?}, txtridis: {=bool:?}, cleartx: {=bool:?} }}",
                self.rxen(),
                self.rxdis(),
                self.txen(),
                self.txdis(),
                self.rxblocken(),
                self.rxblockdis(),
                self.txtrien(),
                self.txtridis(),
                self.cleartx()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dalicfg(pub u32);
    impl Dalicfg {
        #[doc = "DALI Enable Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn dalien(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DALI Enable Bit."]
        #[inline(always)]
        pub const fn set_dalien(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DALI TX Databits."]
        #[must_use]
        #[inline(always)]
        pub const fn dalitxdatabits(&self) -> super::vals::Dalitxdatabits {
            let val = (self.0 >> 1usize) & 0x1f;
            super::vals::Dalitxdatabits::from_bits(val as u8)
        }
        #[doc = "DALI TX Databits."]
        #[inline(always)]
        pub const fn set_dalitxdatabits(&mut self, val: super::vals::Dalitxdatabits) {
            self.0 = (self.0 & !(0x1f << 1usize)) | (((val.to_bits() as u32) & 0x1f) << 1usize);
        }
        #[doc = "DALI RX Databits."]
        #[must_use]
        #[inline(always)]
        pub const fn dalirxdatabits(&self) -> super::vals::Dalirxdatabits {
            let val = (self.0 >> 8usize) & 0x1f;
            super::vals::Dalirxdatabits::from_bits(val as u8)
        }
        #[doc = "DALI RX Databits."]
        #[inline(always)]
        pub const fn set_dalirxdatabits(&mut self, val: super::vals::Dalirxdatabits) {
            self.0 = (self.0 & !(0x1f << 8usize)) | (((val.to_bits() as u32) & 0x1f) << 8usize);
        }
        #[doc = "DALI RX Enabled During Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn dalirxendt(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "DALI RX Enabled During Transmission."]
        #[inline(always)]
        pub const fn set_dalirxendt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Dalicfg {
        #[inline(always)]
        fn default() -> Dalicfg {
            Dalicfg(0)
        }
    }
    impl core::fmt::Debug for Dalicfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dalicfg")
                .field("dalien", &self.dalien())
                .field("dalitxdatabits", &self.dalitxdatabits())
                .field("dalirxdatabits", &self.dalirxdatabits())
                .field("dalirxendt", &self.dalirxendt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dalicfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dalicfg {{ dalien: {=bool:?}, dalitxdatabits: {:?}, dalirxdatabits: {:?}, dalirxendt: {=bool:?} }}",
                self.dalien(),
                self.dalitxdatabits(),
                self.dalirxdatabits(),
                self.dalirxendt()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtxdatcfg(pub u32);
    impl Dtxdatcfg {
        #[doc = "Default TX DATA."]
        #[must_use]
        #[inline(always)]
        pub const fn dtxdat(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Default TX DATA."]
        #[inline(always)]
        pub const fn set_dtxdat(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Dtxdatcfg {
        #[inline(always)]
        fn default() -> Dtxdatcfg {
            Dtxdatcfg(0)
        }
    }
    impl core::fmt::Debug for Dtxdatcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtxdatcfg").field("dtxdat", &self.dtxdat()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtxdatcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dtxdatcfg {{ dtxdat: {=u16:?} }}", self.dtxdat())
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct En(pub u32);
    impl En {
        #[doc = "Module enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Module enable."]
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
    pub struct Framecfg(pub u32);
    impl Framecfg {
        #[doc = "Data-Bit Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn databits(&self) -> super::vals::Databits {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::Databits::from_bits(val as u8)
        }
        #[doc = "Data-Bit Mode."]
        #[inline(always)]
        pub const fn set_databits(&mut self, val: super::vals::Databits) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "Parity-Bit Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn parity(&self) -> super::vals::Parity {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Parity::from_bits(val as u8)
        }
        #[doc = "Parity-Bit Mode."]
        #[inline(always)]
        pub const fn set_parity(&mut self, val: super::vals::Parity) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Stop-Bit Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn stopbits(&self) -> super::vals::Stopbits {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Stopbits::from_bits(val as u8)
        }
        #[doc = "Stop-Bit Mode."]
        #[inline(always)]
        pub const fn set_stopbits(&mut self, val: super::vals::Stopbits) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
    }
    impl Default for Framecfg {
        #[inline(always)]
        fn default() -> Framecfg {
            Framecfg(0)
        }
    }
    impl core::fmt::Debug for Framecfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Framecfg")
                .field("databits", &self.databits())
                .field("parity", &self.parity())
                .field("stopbits", &self.stopbits())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Framecfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Framecfg {{ databits: {:?}, parity: {:?}, stopbits: {:?} }}",
                self.databits(),
                self.parity(),
                self.stopbits()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "TX Complete Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TX Complete Enable."]
        #[inline(always)]
        pub const fn set_txc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TX FIFO Level Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txfl(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TX FIFO Level Enable."]
        #[inline(always)]
        pub const fn set_txfl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "RX FIFO Level Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfl(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Level Enable."]
        #[inline(always)]
        pub const fn set_rxfl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "RX FIFO Full Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfull(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Full Enable."]
        #[inline(always)]
        pub const fn set_rxfull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "RX FIFO Overflow Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxof(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Overflow Enable."]
        #[inline(always)]
        pub const fn set_rxof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "RX FIFO Underflow Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxuf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Underflow Enable."]
        #[inline(always)]
        pub const fn set_rxuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TX FIFO Overflow Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txof(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "TX FIFO Overflow Enable."]
        #[inline(always)]
        pub const fn set_txof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "TX FIFO Underflow Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txuf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "TX FIFO Underflow Enable."]
        #[inline(always)]
        pub const fn set_txuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Parity Error Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn perr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Parity Error Enable."]
        #[inline(always)]
        pub const fn set_perr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Framing Error Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Framing Error Enable."]
        #[inline(always)]
        pub const fn set_ferr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Multi-Processor Addr Frame Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mpaf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-Processor Addr Frame Enable."]
        #[inline(always)]
        pub const fn set_mpaf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Load Error Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn loaderr(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Load Error Enable."]
        #[inline(always)]
        pub const fn set_loaderr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Collision Check Fail Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ccf(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Collision Check Fail Enable."]
        #[inline(always)]
        pub const fn set_ccf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "TX IDLE Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txidle(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "TX IDLE Enable."]
        #[inline(always)]
        pub const fn set_txidle(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "CS Wake-up Enable. EUSART0 only; reserved on EUSART1+."]
        #[must_use]
        #[inline(always)]
        pub const fn cswu(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "CS Wake-up Enable. EUSART0 only; reserved on EUSART1+."]
        #[inline(always)]
        pub const fn set_cswu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Start Frame Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn startf(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Start Frame Enable."]
        #[inline(always)]
        pub const fn set_startf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Signal Frame Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sigf(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Signal Frame Enable."]
        #[inline(always)]
        pub const fn set_sigf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Auto Baud Complete Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn autobauddone(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Auto Baud Complete Enable."]
        #[inline(always)]
        pub const fn set_autobauddone(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "RX Timeout Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxto(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "RX Timeout Enable."]
        #[inline(always)]
        pub const fn set_rxto(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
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
                .field("txc", &self.txc())
                .field("txfl", &self.txfl())
                .field("rxfl", &self.rxfl())
                .field("rxfull", &self.rxfull())
                .field("rxof", &self.rxof())
                .field("rxuf", &self.rxuf())
                .field("txof", &self.txof())
                .field("txuf", &self.txuf())
                .field("perr", &self.perr())
                .field("ferr", &self.ferr())
                .field("mpaf", &self.mpaf())
                .field("loaderr", &self.loaderr())
                .field("ccf", &self.ccf())
                .field("txidle", &self.txidle())
                .field("cswu", &self.cswu())
                .field("startf", &self.startf())
                .field("sigf", &self.sigf())
                .field("autobauddone", &self.autobauddone())
                .field("rxto", &self.rxto())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ txc: {=bool:?}, txfl: {=bool:?}, rxfl: {=bool:?}, rxfull: {=bool:?}, rxof: {=bool:?}, rxuf: {=bool:?}, txof: {=bool:?}, txuf: {=bool:?}, perr: {=bool:?}, ferr: {=bool:?}, mpaf: {=bool:?}, loaderr: {=bool:?}, ccf: {=bool:?}, txidle: {=bool:?}, cswu: {=bool:?}, startf: {=bool:?}, sigf: {=bool:?}, autobauddone: {=bool:?}, rxto: {=bool:?} }}",
                self.txc(),
                self.txfl(),
                self.rxfl(),
                self.rxfull(),
                self.rxof(),
                self.rxuf(),
                self.txof(),
                self.txuf(),
                self.perr(),
                self.ferr(),
                self.mpaf(),
                self.loaderr(),
                self.ccf(),
                self.txidle(),
                self.cswu(),
                self.startf(),
                self.sigf(),
                self.autobauddone(),
                self.rxto()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "TX Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TX Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TX FIFO Level Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txfl(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TX FIFO Level Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txfl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "RX FIFO Level Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfl(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Level Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxfl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "RX FIFO Full Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfull(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Full Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxfull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "RX FIFO Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxof(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "RX FIFO Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxuf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TX FIFO Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txof(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "TX FIFO Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "TX FIFO Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txuf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "TX FIFO Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Parity Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn perr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Parity Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_perr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Framing Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Framing Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ferr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Multi-Processor Address Frame Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn mpaf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-Processor Address Frame Interrupt."]
        #[inline(always)]
        pub const fn set_mpaf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Load Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn loaderr(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Load Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_loaderr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Collision Check Fail Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccf(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Collision Check Fail Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ccf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "TX Idle Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txidle(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "TX Idle Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txidle(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "CS Wake-up Interrupt Flag. EUSART0 only; reserved on EUSART1+."]
        #[must_use]
        #[inline(always)]
        pub const fn cswu(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "CS Wake-up Interrupt Flag. EUSART0 only; reserved on EUSART1+."]
        #[inline(always)]
        pub const fn set_cswu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Start Frame Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn startf(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Start Frame Interrupt Flag."]
        #[inline(always)]
        pub const fn set_startf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Signal Frame Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn sigf(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Signal Frame Interrupt Flag."]
        #[inline(always)]
        pub const fn set_sigf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Auto Baud Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn autobauddone(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Auto Baud Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_autobauddone(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "RX Timeout Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxto(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "RX Timeout Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxto(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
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
                .field("txc", &self.txc())
                .field("txfl", &self.txfl())
                .field("rxfl", &self.rxfl())
                .field("rxfull", &self.rxfull())
                .field("rxof", &self.rxof())
                .field("rxuf", &self.rxuf())
                .field("txof", &self.txof())
                .field("txuf", &self.txuf())
                .field("perr", &self.perr())
                .field("ferr", &self.ferr())
                .field("mpaf", &self.mpaf())
                .field("loaderr", &self.loaderr())
                .field("ccf", &self.ccf())
                .field("txidle", &self.txidle())
                .field("cswu", &self.cswu())
                .field("startf", &self.startf())
                .field("sigf", &self.sigf())
                .field("autobauddone", &self.autobauddone())
                .field("rxto", &self.rxto())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ txc: {=bool:?}, txfl: {=bool:?}, rxfl: {=bool:?}, rxfull: {=bool:?}, rxof: {=bool:?}, rxuf: {=bool:?}, txof: {=bool:?}, txuf: {=bool:?}, perr: {=bool:?}, ferr: {=bool:?}, mpaf: {=bool:?}, loaderr: {=bool:?}, ccf: {=bool:?}, txidle: {=bool:?}, cswu: {=bool:?}, startf: {=bool:?}, sigf: {=bool:?}, autobauddone: {=bool:?}, rxto: {=bool:?} }}",
                self.txc(),
                self.txfl(),
                self.rxfl(),
                self.rxfull(),
                self.rxof(),
                self.rxuf(),
                self.txof(),
                self.txuf(),
                self.perr(),
                self.ferr(),
                self.mpaf(),
                self.loaderr(),
                self.ccf(),
                self.txidle(),
                self.cswu(),
                self.startf(),
                self.sigf(),
                self.autobauddone(),
                self.rxto()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ipversion(pub u32);
    impl Ipversion {
        #[doc = "IP version ID."]
        #[must_use]
        #[inline(always)]
        pub const fn ipversion(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "IP version ID."]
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
    pub struct Irhfcfg(pub u32);
    impl Irhfcfg {
        #[doc = "Enable IrDA Module."]
        #[must_use]
        #[inline(always)]
        pub const fn irhfen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable IrDA Module."]
        #[inline(always)]
        pub const fn set_irhfen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "IrDA TX Pulse Width."]
        #[must_use]
        #[inline(always)]
        pub const fn irhfpw(&self) -> super::vals::Irhfpw {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Irhfpw::from_bits(val as u8)
        }
        #[doc = "IrDA TX Pulse Width."]
        #[inline(always)]
        pub const fn set_irhfpw(&mut self, val: super::vals::Irhfpw) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "IrDA RX Filter."]
        #[must_use]
        #[inline(always)]
        pub const fn irhffilt(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "IrDA RX Filter."]
        #[inline(always)]
        pub const fn set_irhffilt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Irhfcfg {
        #[inline(always)]
        fn default() -> Irhfcfg {
            Irhfcfg(0)
        }
    }
    impl core::fmt::Debug for Irhfcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Irhfcfg")
                .field("irhfen", &self.irhfen())
                .field("irhfpw", &self.irhfpw())
                .field("irhffilt", &self.irhffilt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Irhfcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Irhfcfg {{ irhfen: {=bool:?}, irhfpw: {:?}, irhffilt: {=bool:?} }}",
                self.irhfen(),
                self.irhfpw(),
                self.irhffilt()
            )
        }
    }
    #[doc = "IrDA Low-Frequency Configuration. EUSART0 only."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Irlfcfg(pub u32);
    impl Irlfcfg {
        #[doc = "Pulse Generator/Extender Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn irlfen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Pulse Generator/Extender Enable."]
        #[inline(always)]
        pub const fn set_irlfen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Irlfcfg {
        #[inline(always)]
        fn default() -> Irlfcfg {
            Irlfcfg(0)
        }
    }
    impl core::fmt::Debug for Irlfcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Irlfcfg").field("irlfen", &self.irlfen()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Irlfcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Irlfcfg {{ irlfen: {=bool:?} }}", self.irlfen())
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxdata(pub u32);
    impl Rxdata {
        #[doc = "RX Data and Control bits."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdata(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "RX Data and Control bits."]
        #[inline(always)]
        pub const fn set_rxdata(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Rxdata {
        #[inline(always)]
        fn default() -> Rxdata {
            Rxdata(0)
        }
    }
    impl core::fmt::Debug for Rxdata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rxdata").field("rxdata", &self.rxdata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rxdata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Rxdata {{ rxdata: {=u16:?} }}", self.rxdata())
        }
    }
    #[doc = "RX data in asynchronous mode with DALICFG.DALIEN = 0. Source - the EUSART_RXDATA register description in the EFR32xG24 reference manual (rev. 1.1, section 21.5.16), and _EUSART_RXDATA_PERR_SHIFT and _EUSART_RXDATA_FERR_SHIFT in efr32mg22_eusart.h (Zlib). The MG24, FG25 and MG26 headers show only the 16-bit field, because DALI mode uses all 16 bits."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxdataAsync(pub u32);
    impl RxdataAsync {
        #[doc = "Received data, 7 to 9 bits."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdata(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "Received data, 7 to 9 bits."]
        #[inline(always)]
        pub const fn set_rxdata(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Parity error in this frame."]
        #[must_use]
        #[inline(always)]
        pub const fn perr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Parity error in this frame."]
        #[inline(always)]
        pub const fn set_perr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Framing error in this frame. A break also gives it."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Framing error in this frame. A break also gives it."]
        #[inline(always)]
        pub const fn set_ferr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for RxdataAsync {
        #[inline(always)]
        fn default() -> RxdataAsync {
            RxdataAsync(0)
        }
    }
    impl core::fmt::Debug for RxdataAsync {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RxdataAsync")
                .field("rxdata", &self.rxdata())
                .field("perr", &self.perr())
                .field("ferr", &self.ferr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for RxdataAsync {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RxdataAsync {{ rxdata: {=u16:?}, perr: {=bool:?}, ferr: {=bool:?} }}",
                self.rxdata(),
                self.perr(),
                self.ferr()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxdatap(pub u32);
    impl Rxdatap {
        #[doc = "RX Data Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdatap(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "RX Data Peek."]
        #[inline(always)]
        pub const fn set_rxdatap(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Rxdatap {
        #[inline(always)]
        fn default() -> Rxdatap {
            Rxdatap(0)
        }
    }
    impl core::fmt::Debug for Rxdatap {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rxdatap").field("rxdatap", &self.rxdatap()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rxdatap {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Rxdatap {{ rxdatap: {=u16:?} }}", self.rxdatap())
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sigframecfg(pub u32);
    impl Sigframecfg {
        #[doc = "Signal Frame Value."]
        #[must_use]
        #[inline(always)]
        pub const fn sigframe(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Signal Frame Value."]
        #[inline(always)]
        pub const fn set_sigframe(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Sigframecfg {
        #[inline(always)]
        fn default() -> Sigframecfg {
            Sigframecfg(0)
        }
    }
    impl core::fmt::Debug for Sigframecfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sigframecfg")
                .field("sigframe", &self.sigframe())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sigframecfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Sigframecfg {{ sigframe: {=u32:?} }}", self.sigframe())
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Startframecfg(pub u32);
    impl Startframecfg {
        #[doc = "Start Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn startframe(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "Start Frame."]
        #[inline(always)]
        pub const fn set_startframe(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
    }
    impl Default for Startframecfg {
        #[inline(always)]
        fn default() -> Startframecfg {
            Startframecfg(0)
        }
    }
    impl core::fmt::Debug for Startframecfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Startframecfg")
                .field("startframe", &self.startframe())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Startframecfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Startframecfg {{ startframe: {=u16:?} }}", self.startframe())
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Receiver Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn rxens(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Enable Status."]
        #[inline(always)]
        pub const fn set_rxens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Transmitter Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn txens(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Enable Status."]
        #[inline(always)]
        pub const fn set_txens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Block Incoming Data."]
        #[must_use]
        #[inline(always)]
        pub const fn rxblock(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Block Incoming Data."]
        #[inline(always)]
        pub const fn set_rxblock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Transmitter Tristated."]
        #[must_use]
        #[inline(always)]
        pub const fn txtri(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Tristated."]
        #[inline(always)]
        pub const fn set_txtri(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "TX Complete."]
        #[must_use]
        #[inline(always)]
        pub const fn txc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "TX Complete."]
        #[inline(always)]
        pub const fn set_txc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TX FIFO Level."]
        #[must_use]
        #[inline(always)]
        pub const fn txfl(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "TX FIFO Level."]
        #[inline(always)]
        pub const fn set_txfl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "RX FIFO Level."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfl(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Level."]
        #[inline(always)]
        pub const fn set_rxfl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "RX FIFO Full."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfull(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Full."]
        #[inline(always)]
        pub const fn set_rxfull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "RX Idle."]
        #[must_use]
        #[inline(always)]
        pub const fn rxidle(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "RX Idle."]
        #[inline(always)]
        pub const fn set_rxidle(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "TX Idle."]
        #[must_use]
        #[inline(always)]
        pub const fn txidle(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "TX Idle."]
        #[inline(always)]
        pub const fn set_txidle(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Valid entries in TX FIFO."]
        #[must_use]
        #[inline(always)]
        pub const fn txfcnt(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x1f;
            val as u8
        }
        #[doc = "Valid entries in TX FIFO."]
        #[inline(always)]
        pub const fn set_txfcnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
        }
        #[doc = "Auto Baud Rate Detection Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn autobauddone(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Auto Baud Rate Detection Completed."]
        #[inline(always)]
        pub const fn set_autobauddone(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "TX FIFO Clear Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn cleartxbusy(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "TX FIFO Clear Busy."]
        #[inline(always)]
        pub const fn set_cleartxbusy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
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
                .field("rxens", &self.rxens())
                .field("txens", &self.txens())
                .field("rxblock", &self.rxblock())
                .field("txtri", &self.txtri())
                .field("txc", &self.txc())
                .field("txfl", &self.txfl())
                .field("rxfl", &self.rxfl())
                .field("rxfull", &self.rxfull())
                .field("rxidle", &self.rxidle())
                .field("txidle", &self.txidle())
                .field("txfcnt", &self.txfcnt())
                .field("autobauddone", &self.autobauddone())
                .field("cleartxbusy", &self.cleartxbusy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ rxens: {=bool:?}, txens: {=bool:?}, rxblock: {=bool:?}, txtri: {=bool:?}, txc: {=bool:?}, txfl: {=bool:?}, rxfl: {=bool:?}, rxfull: {=bool:?}, rxidle: {=bool:?}, txidle: {=bool:?}, txfcnt: {=u8:?}, autobauddone: {=bool:?}, cleartxbusy: {=bool:?} }}",
                self.rxens(),
                self.txens(),
                self.rxblock(),
                self.txtri(),
                self.txc(),
                self.txfl(),
                self.rxfl(),
                self.rxfull(),
                self.rxidle(),
                self.txidle(),
                self.txfcnt(),
                self.autobauddone(),
                self.cleartxbusy()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Syncbusy(pub u32);
    impl Syncbusy {
        #[doc = "SYNCBUSY for DIV in CLKDIV."]
        #[must_use]
        #[inline(always)]
        pub const fn div(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for DIV in CLKDIV."]
        #[inline(always)]
        pub const fn set_div(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "SYNCBUSY for RXTEN in TRIGCTRL."]
        #[must_use]
        #[inline(always)]
        pub const fn rxten(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for RXTEN in TRIGCTRL."]
        #[inline(always)]
        pub const fn set_rxten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "SYNCBUSY for TXTEN in TRIGCTRL."]
        #[must_use]
        #[inline(always)]
        pub const fn txten(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for TXTEN in TRIGCTRL."]
        #[inline(always)]
        pub const fn set_txten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "SYNCBUSY for RXEN in CMD."]
        #[must_use]
        #[inline(always)]
        pub const fn rxen(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for RXEN in CMD."]
        #[inline(always)]
        pub const fn set_rxen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "SYNCBUSY for RXDIS in CMD."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for RXDIS in CMD."]
        #[inline(always)]
        pub const fn set_rxdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "SYNCBUSY for TXEN in CMD."]
        #[must_use]
        #[inline(always)]
        pub const fn txen(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for TXEN in CMD."]
        #[inline(always)]
        pub const fn set_txen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "SYNCBUSY for TXDIS in CMD."]
        #[must_use]
        #[inline(always)]
        pub const fn txdis(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for TXDIS in CMD."]
        #[inline(always)]
        pub const fn set_txdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "SYNCBUSY for RXBLOCKEN in CMD."]
        #[must_use]
        #[inline(always)]
        pub const fn rxblocken(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for RXBLOCKEN in CMD."]
        #[inline(always)]
        pub const fn set_rxblocken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "SYNCBUSY for RXBLOCKDIS in CMD."]
        #[must_use]
        #[inline(always)]
        pub const fn rxblockdis(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for RXBLOCKDIS in CMD."]
        #[inline(always)]
        pub const fn set_rxblockdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "SYNCBUSY for TXTRIEN in CMD."]
        #[must_use]
        #[inline(always)]
        pub const fn txtrien(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for TXTRIEN in CMD."]
        #[inline(always)]
        pub const fn set_txtrien(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "SYNCBUSY in TXTRIDIS in CMD."]
        #[must_use]
        #[inline(always)]
        pub const fn txtridis(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY in TXTRIDIS in CMD."]
        #[inline(always)]
        pub const fn set_txtridis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SYNCBUSY for AUTOTXTEN in TRIGCTRL."]
        #[must_use]
        #[inline(always)]
        pub const fn autotxten(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "SYNCBUSY for AUTOTXTEN in TRIGCTRL."]
        #[inline(always)]
        pub const fn set_autotxten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Syncbusy {
        #[inline(always)]
        fn default() -> Syncbusy {
            Syncbusy(0)
        }
    }
    impl core::fmt::Debug for Syncbusy {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Syncbusy")
                .field("div", &self.div())
                .field("rxten", &self.rxten())
                .field("txten", &self.txten())
                .field("rxen", &self.rxen())
                .field("rxdis", &self.rxdis())
                .field("txen", &self.txen())
                .field("txdis", &self.txdis())
                .field("rxblocken", &self.rxblocken())
                .field("rxblockdis", &self.rxblockdis())
                .field("txtrien", &self.txtrien())
                .field("txtridis", &self.txtridis())
                .field("autotxten", &self.autotxten())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Syncbusy {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Syncbusy {{ div: {=bool:?}, rxten: {=bool:?}, txten: {=bool:?}, rxen: {=bool:?}, rxdis: {=bool:?}, txen: {=bool:?}, txdis: {=bool:?}, rxblocken: {=bool:?}, rxblockdis: {=bool:?}, txtrien: {=bool:?}, txtridis: {=bool:?}, autotxten: {=bool:?} }}",
                self.div(),
                self.rxten(),
                self.txten(),
                self.rxen(),
                self.rxdis(),
                self.txen(),
                self.txdis(),
                self.rxblocken(),
                self.rxblockdis(),
                self.txtrien(),
                self.txtridis(),
                self.autotxten()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timingcfg(pub u32);
    impl Timingcfg {
        #[doc = "TX Delay Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn txdelay(&self) -> super::vals::Txdelay {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Txdelay::from_bits(val as u8)
        }
        #[doc = "TX Delay Transmission."]
        #[inline(always)]
        pub const fn set_txdelay(&mut self, val: super::vals::Txdelay) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Chip Select Setup."]
        #[must_use]
        #[inline(always)]
        pub const fn cssetup(&self) -> super::vals::Cssetup {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Cssetup::from_bits(val as u8)
        }
        #[doc = "Chip Select Setup."]
        #[inline(always)]
        pub const fn set_cssetup(&mut self, val: super::vals::Cssetup) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Chip Select Hold."]
        #[must_use]
        #[inline(always)]
        pub const fn cshold(&self) -> super::vals::Cshold {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Cshold::from_bits(val as u8)
        }
        #[doc = "Chip Select Hold."]
        #[inline(always)]
        pub const fn set_cshold(&mut self, val: super::vals::Cshold) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "Inter-Character Spacing."]
        #[must_use]
        #[inline(always)]
        pub const fn ics(&self) -> super::vals::Ics {
            let val = (self.0 >> 12usize) & 0x07;
            super::vals::Ics::from_bits(val as u8)
        }
        #[doc = "Inter-Character Spacing."]
        #[inline(always)]
        pub const fn set_ics(&mut self, val: super::vals::Ics) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val.to_bits() as u32) & 0x07) << 12usize);
        }
        #[doc = "Setup Window."]
        #[must_use]
        #[inline(always)]
        pub const fn setupwindow(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Setup Window."]
        #[inline(always)]
        pub const fn set_setupwindow(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
    }
    impl Default for Timingcfg {
        #[inline(always)]
        fn default() -> Timingcfg {
            Timingcfg(0)
        }
    }
    impl core::fmt::Debug for Timingcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timingcfg")
                .field("txdelay", &self.txdelay())
                .field("cssetup", &self.cssetup())
                .field("cshold", &self.cshold())
                .field("ics", &self.ics())
                .field("setupwindow", &self.setupwindow())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timingcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timingcfg {{ txdelay: {:?}, cssetup: {:?}, cshold: {:?}, ics: {:?}, setupwindow: {=u8:?} }}",
                self.txdelay(),
                self.cssetup(),
                self.cshold(),
                self.ics(),
                self.setupwindow()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Trigctrl(pub u32);
    impl Trigctrl {
        #[doc = "Receive Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxten(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Receive Trigger Enable."]
        #[inline(always)]
        pub const fn set_rxten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Transmit Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txten(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit Trigger Enable."]
        #[inline(always)]
        pub const fn set_txten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AUTOTX Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn autotxten(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AUTOTX Trigger Enable."]
        #[inline(always)]
        pub const fn set_autotxten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Trigctrl {
        #[inline(always)]
        fn default() -> Trigctrl {
            Trigctrl(0)
        }
    }
    impl core::fmt::Debug for Trigctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Trigctrl")
                .field("rxten", &self.rxten())
                .field("txten", &self.txten())
                .field("autotxten", &self.autotxten())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Trigctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Trigctrl {{ rxten: {=bool:?}, txten: {=bool:?}, autotxten: {=bool:?} }}",
                self.rxten(),
                self.txten(),
                self.autotxten()
            )
        }
    }
    #[doc = "No Description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Txdata(pub u32);
    impl Txdata {
        #[doc = "TX Data and Control bits."]
        #[must_use]
        #[inline(always)]
        pub const fn txdata(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TX Data and Control bits."]
        #[inline(always)]
        pub const fn set_txdata(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Txdata {
        #[inline(always)]
        fn default() -> Txdata {
            Txdata(0)
        }
    }
    impl core::fmt::Debug for Txdata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Txdata").field("txdata", &self.txdata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Txdata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Txdata {{ txdata: {=u16:?} }}", self.txdata())
        }
    }
    #[doc = "TX data and frame control bits in asynchronous mode with DALICFG.DALIEN = 0. Source - the EUSART_TXDATA register description and section 21.3.2.5.2 (Frame Transmission Control) in the EFR32xG24 reference manual (rev. 1.1), and _EUSART_TXDATA_TXBREAK_SHIFT in efr32mg22_eusart.h (Zlib). The MG24, FG25 and MG26 headers show only the 16-bit field, because DALI mode uses all 16 bits."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxdataAsync(pub u32);
    impl TxdataAsync {
        #[doc = "Data to send, 7 to 9 bits."]
        #[must_use]
        #[inline(always)]
        pub const fn txdata(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "Data to send, 7 to 9 bits."]
        #[inline(always)]
        pub const fn set_txdata(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Unblock the receiver (clear RXBLOCK) after this frame."]
        #[must_use]
        #[inline(always)]
        pub const fn ubrxat(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Unblock the receiver (clear RXBLOCK) after this frame."]
        #[inline(always)]
        pub const fn set_ubrxat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Tristate the transmitter (set TXTRI) after this frame."]
        #[must_use]
        #[inline(always)]
        pub const fn txtriat(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Tristate the transmitter (set TXTRI) after this frame."]
        #[inline(always)]
        pub const fn set_txtriat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Send this frame as a break. The output stays low during the stop bits, so the receiver sees a framing error or a break."]
        #[must_use]
        #[inline(always)]
        pub const fn txbreak(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Send this frame as a break. The output stays low during the stop bits, so the receiver sees a framing error or a break."]
        #[inline(always)]
        pub const fn set_txbreak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Disable the transmitter after this frame."]
        #[must_use]
        #[inline(always)]
        pub const fn txdisat(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Disable the transmitter after this frame."]
        #[inline(always)]
        pub const fn set_txdisat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable the receiver after this frame."]
        #[must_use]
        #[inline(always)]
        pub const fn rxenat(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the receiver after this frame."]
        #[inline(always)]
        pub const fn set_rxenat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for TxdataAsync {
        #[inline(always)]
        fn default() -> TxdataAsync {
            TxdataAsync(0)
        }
    }
    impl core::fmt::Debug for TxdataAsync {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("TxdataAsync")
                .field("txdata", &self.txdata())
                .field("ubrxat", &self.ubrxat())
                .field("txtriat", &self.txtriat())
                .field("txbreak", &self.txbreak())
                .field("txdisat", &self.txdisat())
                .field("rxenat", &self.rxenat())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for TxdataAsync {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "TxdataAsync {{ txdata: {=u16:?}, ubrxat: {=bool:?}, txtriat: {=bool:?}, txbreak: {=bool:?}, txdisat: {=bool:?}, rxenat: {=bool:?} }}",
                self.txdata(),
                self.ubrxat(),
                self.txtriat(),
                self.txbreak(),
                self.txdisat(),
                self.rxenat()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clkpha {
        #[doc = "Data is sampled on the leading edge and set-up on the trailing edge of the bus clock in synchronous mode."]
        Sampleleading = 0x0,
        #[doc = "Data is set-up on the leading edge and sampled on the trailing edge of the bus clock in synchronous mode."]
        Sampletrailing = 0x01,
    }
    impl Clkpha {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clkpha {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clkpha {
        #[inline(always)]
        fn from(val: u8) -> Clkpha {
            Clkpha::from_bits(val)
        }
    }
    impl From<Clkpha> for u8 {
        #[inline(always)]
        fn from(val: Clkpha) -> u8 {
            Clkpha::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clkpol {
        #[doc = "The bus clock used in synchronous mode has a low base value."]
        Idlelow = 0x0,
        #[doc = "The bus clock used in synchronous mode has a high base value."]
        Idlehigh = 0x01,
    }
    impl Clkpol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clkpol {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clkpol {
        #[inline(always)]
        fn from(val: u8) -> Clkpol {
            Clkpol::from_bits(val)
        }
    }
    impl From<Clkpol> for u8 {
        #[inline(always)]
        fn from(val: Clkpol) -> u8 {
            Clkpol::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cshold {
        #[doc = "CS is de-asserted half or 1 baud-time after the end of transmission depending on CLKPHASE equal to 1 or 0 respectively."]
        Zero = 0x0,
        #[doc = "CS is de-asserted 1 additional baud-time after the end of transmission."]
        One = 0x01,
        #[doc = "CS is de-asserted 2 additional baud-times after the end of transmission."]
        Two = 0x02,
        #[doc = "CS is de-asserted 3 additional baud-times after the end of transmission."]
        Three = 0x03,
        #[doc = "CS is de-asserted 4 additional baud-times after the end of transmission."]
        Four = 0x04,
        #[doc = "CS is de-asserted 5 additional baud-times after the end of transmission."]
        Five = 0x05,
        #[doc = "CS is de-asserted 6 additional baud-times after the end of transmission."]
        Six = 0x06,
        #[doc = "CS is de-asserted 7 additional baud-times after the end of transmission."]
        Seven = 0x07,
    }
    impl Cshold {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cshold {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cshold {
        #[inline(always)]
        fn from(val: u8) -> Cshold {
            Cshold::from_bits(val)
        }
    }
    impl From<Cshold> for u8 {
        #[inline(always)]
        fn from(val: Cshold) -> u8 {
            Cshold::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Csinv {
        #[doc = "Chip select is active low."]
        Al = 0x0,
        #[doc = "Chip select is active high."]
        Ah = 0x01,
    }
    impl Csinv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Csinv {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Csinv {
        #[inline(always)]
        fn from(val: u8) -> Csinv {
            Csinv::from_bits(val)
        }
    }
    impl From<Csinv> for u8 {
        #[inline(always)]
        fn from(val: Csinv) -> u8 {
            Csinv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cssetup {
        #[doc = "CS is asserted half or 1 baud-time before the start of transmission depending on CLKPHASE equal to 1 or 0 respectively."]
        Zero = 0x0,
        #[doc = "CS is asserted 1 additional baud-time before start of transmission."]
        One = 0x01,
        #[doc = "CS is asserted 2 additional baud-times before start of transmission."]
        Two = 0x02,
        #[doc = "CS is asserted 3 additional baud-times before start of transmission."]
        Three = 0x03,
        #[doc = "CS is asserted 4 additional baud-times before start of transmission."]
        Four = 0x04,
        #[doc = "CS is asserted 5 additional baud-times before start of transmission."]
        Five = 0x05,
        #[doc = "CS is asserted 6 additional baud-times before start of transmission."]
        Six = 0x06,
        #[doc = "CS is asserted 7 additional baud-times before start of transmission."]
        Seven = 0x07,
    }
    impl Cssetup {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cssetup {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cssetup {
        #[inline(always)]
        fn from(val: u8) -> Cssetup {
            Cssetup::from_bits(val)
        }
    }
    impl From<Cssetup> for u8 {
        #[inline(always)]
        fn from(val: Cssetup) -> u8 {
            Cssetup::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dalirxdatabits {
        #[doc = "Each frame contains 8 data bits."]
        Eight = 0x0,
        #[doc = "Each frame contains 9 data bits."]
        Nine = 0x01,
        #[doc = "Each frame contains 10 data bits."]
        Ten = 0x02,
        #[doc = "Each frame contains 11 data bits."]
        Eleven = 0x03,
        #[doc = "Each frame contains 12 data bits."]
        Twelve = 0x04,
        #[doc = "Each frame contains 13 data bits."]
        Thirteen = 0x05,
        #[doc = "Each frame contains 14 data bits."]
        Fourteen = 0x06,
        #[doc = "Each frame contains 15 data bits."]
        Fifteen = 0x07,
        #[doc = "Each frame contains 16 data bits."]
        Sixteen = 0x08,
        #[doc = "Each frame contains 17 data bits."]
        Seventeen = 0x09,
        #[doc = "Each frame contains 18 data bits."]
        Eighteen = 0x0a,
        #[doc = "Each frame contains 19 data bits."]
        Nineteen = 0x0b,
        #[doc = "Each frame contains 20 data bits."]
        Twenty = 0x0c,
        #[doc = "Each frame contains 21 data bits."]
        Twentyone = 0x0d,
        #[doc = "Each frame contains 22 data bits."]
        Twentytwo = 0x0e,
        #[doc = "Each frame contains 23 data bits."]
        Twentythree = 0x0f,
        #[doc = "Each frame contains 24 data bits."]
        Twentyfour = 0x10,
        #[doc = "Each frame contains 25 data bits."]
        Twentyfive = 0x11,
        #[doc = "Each frame contains 26 data bits."]
        Twentysix = 0x12,
        #[doc = "Each frame contains 27 data bits."]
        Twentyseven = 0x13,
        #[doc = "Each frame contains 28 data bits."]
        Twentyeight = 0x14,
        #[doc = "Each frame contains 29 data bits."]
        Twentynine = 0x15,
        #[doc = "Each frame contains 30 data bits."]
        Thirty = 0x16,
        #[doc = "Each frame contains 31 data bits."]
        Thirtyone = 0x17,
        #[doc = "Each frame contains 32 data bits."]
        Thirtytwo = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
    }
    impl Dalirxdatabits {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dalirxdatabits {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dalirxdatabits {
        #[inline(always)]
        fn from(val: u8) -> Dalirxdatabits {
            Dalirxdatabits::from_bits(val)
        }
    }
    impl From<Dalirxdatabits> for u8 {
        #[inline(always)]
        fn from(val: Dalirxdatabits) -> u8 {
            Dalirxdatabits::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dalitxdatabits {
        #[doc = "Each frame contains 8 data bits."]
        Eight = 0x0,
        #[doc = "Each frame contains 9 data bits."]
        Nine = 0x01,
        #[doc = "Each frame contains 10 data bits."]
        Ten = 0x02,
        #[doc = "Each frame contains 11 data bits."]
        Eleven = 0x03,
        #[doc = "Each frame contains 12 data bits."]
        Twelve = 0x04,
        #[doc = "Each frame contains 13 data bits."]
        Thirteen = 0x05,
        #[doc = "Each frame contains 14 data bits."]
        Fourteen = 0x06,
        #[doc = "Each frame contains 15 data bits."]
        Fifteen = 0x07,
        #[doc = "Each frame contains 16 data bits."]
        Sixteen = 0x08,
        #[doc = "Each frame contains 17 data bits."]
        Seventeen = 0x09,
        #[doc = "Each frame contains 18 data bits."]
        Eighteen = 0x0a,
        #[doc = "Each frame contains 19 data bits."]
        Nineteen = 0x0b,
        #[doc = "Each frame contains 20 data bits."]
        Twenty = 0x0c,
        #[doc = "Each frame contains 21 data bits."]
        Twentyone = 0x0d,
        #[doc = "Each frame contains 22 data bits."]
        Twentytwo = 0x0e,
        #[doc = "Each frame contains 23 data bits."]
        Twentythree = 0x0f,
        #[doc = "Each frame contains 24 data bits."]
        Twentyfour = 0x10,
        #[doc = "Each frame contains 25 data bits."]
        Twentyfive = 0x11,
        #[doc = "Each frame contains 26 data bits."]
        Twentysix = 0x12,
        #[doc = "Each frame contains 27 data bits."]
        Twentyseven = 0x13,
        #[doc = "Each frame contains 28 data bits."]
        Twentyeight = 0x14,
        #[doc = "Each frame contains 29 data bits."]
        Twentynine = 0x15,
        #[doc = "Each frame contains 30 data bits."]
        Thirty = 0x16,
        #[doc = "Each frame contains 31 data bits."]
        Thirtyone = 0x17,
        #[doc = "Each frame contains 32 data bits."]
        Thirtytwo = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
    }
    impl Dalitxdatabits {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dalitxdatabits {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dalitxdatabits {
        #[inline(always)]
        fn from(val: u8) -> Dalitxdatabits {
            Dalitxdatabits::from_bits(val)
        }
    }
    impl From<Dalitxdatabits> for u8 {
        #[inline(always)]
        fn from(val: Dalitxdatabits) -> u8 {
            Dalitxdatabits::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Databits {
        _RESERVED_0 = 0x0,
        #[doc = "Each frame contains 7 data bits."]
        Seven = 0x01,
        #[doc = "Each frame contains 8 data bits."]
        Eight = 0x02,
        #[doc = "Each frame contains 9 data bits."]
        Nine = 0x03,
        #[doc = "Each frame contains 10 data bits."]
        Ten = 0x04,
        #[doc = "Each frame contains 11 data bits."]
        Eleven = 0x05,
        #[doc = "Each frame contains 12 data bits."]
        Twelve = 0x06,
        #[doc = "Each frame contains 13 data bits."]
        Thirteen = 0x07,
        #[doc = "Each frame contains 14 data bits."]
        Fourteen = 0x08,
        #[doc = "Each frame contains 15 data bits."]
        Fifteen = 0x09,
        #[doc = "Each frame contains 16 data bits."]
        Sixteen = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Databits {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Databits {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Databits {
        #[inline(always)]
        fn from(val: u8) -> Databits {
            Databits::from_bits(val)
        }
    }
    impl From<Databits> for u8 {
        #[inline(always)]
        fn from(val: Databits) -> u8 {
            Databits::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ics {
        #[doc = "There is no space between charcters."]
        Zero = 0x0,
        #[doc = "Create a space of 1 baud-times between frames."]
        One = 0x01,
        #[doc = "Create a space of 2 baud-times between frames."]
        Two = 0x02,
        #[doc = "Create a space of 3 baud-times between frames."]
        Three = 0x03,
        #[doc = "Create a space of 4 baud-times between frames."]
        Four = 0x04,
        #[doc = "Create a space of 5 baud-times between frames."]
        Five = 0x05,
        #[doc = "Create a space of 6 baud-times between frames."]
        Six = 0x06,
        #[doc = "Create a space of 7 baud-times between frames."]
        Seven = 0x07,
    }
    impl Ics {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ics {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ics {
        #[inline(always)]
        fn from(val: u8) -> Ics {
            Ics::from_bits(val)
        }
    }
    impl From<Ics> for u8 {
        #[inline(always)]
        fn from(val: Ics) -> u8 {
            Ics::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Irhfpw {
        #[doc = "IrDA pulse width is 1/16 for OVS=0 and 1/8 for OVS=1."]
        One = 0x0,
        #[doc = "IrDA pulse width is 2/16 for OVS=0 and 2/8 for OVS=1."]
        Two = 0x01,
        #[doc = "IrDA pulse width is 3/16 for OVS=0 and 3/8 for OVS=1."]
        Three = 0x02,
        #[doc = "IrDA pulse width is 4/16 for OVS=0 and 4/8 for OVS=1."]
        Four = 0x03,
    }
    impl Irhfpw {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Irhfpw {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Irhfpw {
        #[inline(always)]
        fn from(val: u8) -> Irhfpw {
            Irhfpw::from_bits(val)
        }
    }
    impl From<Irhfpw> for u8 {
        #[inline(always)]
        fn from(val: Irhfpw) -> u8 {
            Irhfpw::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Master {
        #[doc = "Secondary mode."]
        Slave = 0x0,
        #[doc = "Main mode."]
        Master = 0x01,
    }
    impl Master {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Master {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Master {
        #[inline(always)]
        fn from(val: u8) -> Master {
            Master::from_bits(val)
        }
    }
    impl From<Master> for u8 {
        #[inline(always)]
        fn from(val: Master) -> u8 {
            Master::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ovs {
        #[doc = "16X oversampling."]
        X16 = 0x0,
        #[doc = "8X oversampling."]
        X8 = 0x01,
        #[doc = "6X oversampling."]
        X6 = 0x02,
        #[doc = "4X oversampling."]
        X4 = 0x03,
        #[doc = "Disable oversampling (for LF operation)."]
        Disable = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Ovs {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ovs {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ovs {
        #[inline(always)]
        fn from(val: u8) -> Ovs {
            Ovs::from_bits(val)
        }
    }
    impl From<Ovs> for u8 {
        #[inline(always)]
        fn from(val: Ovs) -> u8 {
            Ovs::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Parity {
        #[doc = "Parity bits are not used."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "Even parity are used. Parity bits are automatically generated and checked by hardware."]
        Even = 0x02,
        #[doc = "Odd parity is used. Parity bits are automatically generated and checked by hardware."]
        Odd = 0x03,
    }
    impl Parity {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Parity {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Parity {
        #[inline(always)]
        fn from(val: u8) -> Parity {
            Parity::from_bits(val)
        }
    }
    impl From<Parity> for u8 {
        #[inline(always)]
        fn from(val: Parity) -> u8 {
            Parity::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Rtsrxfw {
        #[doc = "RTS is set if there is space for at least one more frame in the RX FIFO."]
        Oneframe = 0x0,
        #[doc = "RTS is set if there is space for at least two more frames in the RX FIFO."]
        Twoframes = 0x01,
        #[doc = "RTS is set if there is space for at least three more frames in the RX FIFO."]
        Threeframes = 0x02,
        #[doc = "RTS is set if there is space for four more frames in the RX FIFO."]
        Fourframes = 0x03,
        #[doc = "RTS is set if there is space for five more frames in the RX FIFO."]
        Fiveframes = 0x04,
        #[doc = "RTS is set if there is space for six more frames in the RX FIFO."]
        Sixframes = 0x05,
        #[doc = "RTS is set if there is space for seven more frames in the RX FIFO."]
        Sevenframes = 0x06,
        #[doc = "RTS is set if there is space for eight more frames in the RX FIFO."]
        Eightframes = 0x07,
        #[doc = "RTS is set if there is space for nine more frames in the RX FIFO."]
        Nineframes = 0x08,
        #[doc = "RTS is set if there is space for ten more frames in the RX FIFO."]
        Tenframes = 0x09,
        #[doc = "RTS is set if there is space for eleven more frames in the RX FIFO."]
        Elevenframes = 0x0a,
        #[doc = "RTS is set if there is space for twelve more frames in the RX FIFO."]
        Twelveframes = 0x0b,
        #[doc = "RTS is set if there is space for thirteen more frames in the RX FIFO."]
        Thirteenframes = 0x0c,
        #[doc = "RTS is set if there is space for fourteen more frames in the RX FIFO."]
        Fourteenframes = 0x0d,
        #[doc = "RTS is set if there is space for fifteen more frames in the RX FIFO."]
        Fifteenframes = 0x0e,
        #[doc = "RTS is set if there is space for sixteen more frames in the RX FIFO."]
        Sixteenframes = 0x0f,
    }
    impl Rtsrxfw {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Rtsrxfw {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Rtsrxfw {
        #[inline(always)]
        fn from(val: u8) -> Rtsrxfw {
            Rtsrxfw::from_bits(val)
        }
    }
    impl From<Rtsrxfw> for u8 {
        #[inline(always)]
        fn from(val: Rtsrxfw) -> u8 {
            Rtsrxfw::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Rxfiw {
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least one frame in it."]
        Oneframe = 0x0,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least two frames in it."]
        Twoframes = 0x01,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least three frames in it."]
        Threeframes = 0x02,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least four frames in it."]
        Fourframes = 0x03,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least five frames in it."]
        Fiveframes = 0x04,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least six frames in it."]
        Sixframes = 0x05,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least seven frames in it."]
        Sevenframes = 0x06,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least eight frames in it."]
        Eightframes = 0x07,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least nine frames in it."]
        Nineframes = 0x08,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least ten frames in it."]
        Tenframes = 0x09,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least eleven frames in it."]
        Elevenframes = 0x0a,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least twelve frames in it."]
        Twelveframes = 0x0b,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least thriteen frames in it."]
        Thirteenframes = 0x0c,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least fourteen frames in it."]
        Fourteenframes = 0x0d,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least fifteen frames in it."]
        Fifteenframes = 0x0e,
        #[doc = "RXFL status flag and IF are set when the RX FIFO has at least sixteen frames in it."]
        Sixteenframes = 0x0f,
    }
    impl Rxfiw {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Rxfiw {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Rxfiw {
        #[inline(always)]
        fn from(val: u8) -> Rxfiw {
            Rxfiw::from_bits(val)
        }
    }
    impl From<Rxfiw> for u8 {
        #[inline(always)]
        fn from(val: Rxfiw) -> u8 {
            Rxfiw::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Rxtimeout {
        #[doc = "DISABLED."]
        Disabled = 0x0,
        #[doc = "ONEFRAME."]
        Oneframe = 0x01,
        #[doc = "TWOFRAMES."]
        Twoframes = 0x02,
        #[doc = "THREEFRAMES."]
        Threeframes = 0x03,
        #[doc = "FOURFRAMES."]
        Fourframes = 0x04,
        #[doc = "FIVEFRAMES."]
        Fiveframes = 0x05,
        #[doc = "SIXFRAMES."]
        Sixframes = 0x06,
        #[doc = "SEVENFRAMES."]
        Sevenframes = 0x07,
    }
    impl Rxtimeout {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Rxtimeout {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Rxtimeout {
        #[inline(always)]
        fn from(val: u8) -> Rxtimeout {
            Rxtimeout::from_bits(val)
        }
    }
    impl From<Rxtimeout> for u8 {
        #[inline(always)]
        fn from(val: Rxtimeout) -> u8 {
            Rxtimeout::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Stopbits {
        #[doc = "The transmitter generates a half stop bit. Stop-bits are not verified by receiver."]
        Half = 0x0,
        #[doc = "One stop bit is generated and verified."]
        One = 0x01,
        #[doc = "The transmitter generates one and a half stop bit. The receiver verifies the first stop bit."]
        Oneandahalf = 0x02,
        #[doc = "The transmitter generates two stop bits. The receiver checks the first stop-bit only."]
        Two = 0x03,
    }
    impl Stopbits {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Stopbits {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Stopbits {
        #[inline(always)]
        fn from(val: u8) -> Stopbits {
            Stopbits::from_bits(val)
        }
    }
    impl From<Stopbits> for u8 {
        #[inline(always)]
        fn from(val: Stopbits) -> u8 {
            Stopbits::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sync {
        #[doc = "The EUSART operates in asynchronous mode."]
        Async = 0x0,
        #[doc = "The EUSART operates in synchronous mode."]
        Sync = 0x01,
    }
    impl Sync {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sync {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sync {
        #[inline(always)]
        fn from(val: u8) -> Sync {
            Sync::from_bits(val)
        }
    }
    impl From<Sync> for u8 {
        #[inline(always)]
        fn from(val: Sync) -> u8 {
            Sync::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Txdelay {
        #[doc = "Frames are transmitted immediately."]
        None = 0x0,
        #[doc = "Transmission of new frames is delayed by a single bit period."]
        Single = 0x01,
        #[doc = "Transmission of new frames is delayed by a two bit periods."]
        Double = 0x02,
        #[doc = "Transmission of new frames is delayed by a three bit periods."]
        Tripple = 0x03,
    }
    impl Txdelay {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Txdelay {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Txdelay {
        #[inline(always)]
        fn from(val: u8) -> Txdelay {
            Txdelay::from_bits(val)
        }
    }
    impl From<Txdelay> for u8 {
        #[inline(always)]
        fn from(val: Txdelay) -> u8 {
            Txdelay::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Txfiw {
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least one more frame."]
        Oneframe = 0x0,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least two more frames."]
        Twoframes = 0x01,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least three more frames."]
        Threeframes = 0x02,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least four more frames."]
        Fourframes = 0x03,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least five more frames."]
        Fiveframes = 0x04,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least six more frames."]
        Sixframes = 0x05,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least seven more frames."]
        Sevenframes = 0x06,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least eight more frames."]
        Eightframes = 0x07,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least nine more frames."]
        Nineframes = 0x08,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least ten more frames."]
        Tenframes = 0x09,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least eleven more frames."]
        Elevenframes = 0x0a,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least twelve more frames."]
        Twelveframes = 0x0b,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least thriteen more frames."]
        Thirteenframes = 0x0c,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least fourteen more frames."]
        Fourteenframes = 0x0d,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least fifteen more frames."]
        Fifteenframes = 0x0e,
        #[doc = "TXFL status flag and IF are set when the TX FIFO has space for at least sixteen more frames."]
        Sixteenframes = 0x0f,
    }
    impl Txfiw {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Txfiw {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Txfiw {
        #[inline(always)]
        fn from(val: u8) -> Txfiw {
            Txfiw::from_bits(val)
        }
    }
    impl From<Txfiw> for u8 {
        #[inline(always)]
        fn from(val: Txfiw) -> u8 {
            Txfiw::to_bits(val)
        }
    }
}
