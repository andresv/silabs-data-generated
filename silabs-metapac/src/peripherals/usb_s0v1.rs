#[doc = "USB peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb {
    ptr: *mut u8,
}
unsafe impl Send for Usb {}
unsafe impl Sync for Usb {}
impl Usb {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "System Control Register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "System Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "OTG Control and Status Register."]
    #[inline(always)]
    pub const fn gotgctl(self) -> crate::common::Reg<regs::Gotgctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c000usize) as _) }
    }
    #[doc = "OTG Interrupt Register."]
    #[inline(always)]
    pub const fn gotgint(self) -> crate::common::Reg<regs::Gotgint, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c004usize) as _) }
    }
    #[doc = "AHB Configuration Register."]
    #[inline(always)]
    pub const fn gahbcfg(self) -> crate::common::Reg<regs::Gahbcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c008usize) as _) }
    }
    #[doc = "USB Configuration Register."]
    #[inline(always)]
    pub const fn gusbcfg(self) -> crate::common::Reg<regs::Gusbcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c00cusize) as _) }
    }
    #[doc = "Reset Register."]
    #[inline(always)]
    pub const fn grstctl(self) -> crate::common::Reg<regs::Grstctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c010usize) as _) }
    }
    #[doc = "Interrupt Register."]
    #[inline(always)]
    pub const fn gintsts(self) -> crate::common::Reg<regs::Gintsts, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c014usize) as _) }
    }
    #[doc = "Interrupt Mask Register."]
    #[inline(always)]
    pub const fn gintmsk(self) -> crate::common::Reg<regs::Gintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c018usize) as _) }
    }
    #[doc = "Receive Status Debug Read Register."]
    #[inline(always)]
    pub const fn grxstsr(self) -> crate::common::Reg<regs::Grxstsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c01cusize) as _) }
    }
    #[doc = "Receive Status Read and Pop Register."]
    #[inline(always)]
    pub const fn grxstsp(self) -> crate::common::Reg<regs::Grxstsp, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c020usize) as _) }
    }
    #[doc = "Receive FIFO Size Register."]
    #[inline(always)]
    pub const fn grxfsiz(self) -> crate::common::Reg<regs::Grxfsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c024usize) as _) }
    }
    #[doc = "Non-periodic Transmit FIFO Size Register."]
    #[inline(always)]
    pub const fn gnptxfsiz(self) -> crate::common::Reg<regs::Gnptxfsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c028usize) as _) }
    }
    #[doc = "Non-periodic Transmit FIFO/Queue Status Register."]
    #[inline(always)]
    pub const fn gnptxsts(self) -> crate::common::Reg<regs::Gnptxsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c02cusize) as _) }
    }
    #[doc = "Global DFIFO Configuration Register."]
    #[inline(always)]
    pub const fn gdfifocfg(self) -> crate::common::Reg<regs::Gdfifocfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c05cusize) as _) }
    }
    #[doc = "Host Periodic Transmit FIFO Size Register."]
    #[inline(always)]
    pub const fn hptxfsiz(self) -> crate::common::Reg<regs::Hptxfsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c100usize) as _) }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 1 Size Register."]
    #[inline(always)]
    pub const fn dieptxf1(self) -> crate::common::Reg<regs::Dieptxf1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c104usize) as _) }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 2 Size Register."]
    #[inline(always)]
    pub const fn dieptxf2(self) -> crate::common::Reg<regs::Dieptxf2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c108usize) as _) }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 3 Size Register."]
    #[inline(always)]
    pub const fn dieptxf3(self) -> crate::common::Reg<regs::Dieptxf3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c10cusize) as _) }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 4 Size Register."]
    #[inline(always)]
    pub const fn dieptxf4(self) -> crate::common::Reg<regs::Dieptxf4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c110usize) as _) }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 5 Size Register."]
    #[inline(always)]
    pub const fn dieptxf5(self) -> crate::common::Reg<regs::Dieptxf5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c114usize) as _) }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 6 Size Register."]
    #[inline(always)]
    pub const fn dieptxf6(self) -> crate::common::Reg<regs::Dieptxf6, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c118usize) as _) }
    }
    #[doc = "Host Configuration Register."]
    #[inline(always)]
    pub const fn hcfg(self) -> crate::common::Reg<regs::Hcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c400usize) as _) }
    }
    #[doc = "Host Frame Interval Register."]
    #[inline(always)]
    pub const fn hfir(self) -> crate::common::Reg<regs::Hfir, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c404usize) as _) }
    }
    #[doc = "Host Frame Number/Frame Time Remaining Register."]
    #[inline(always)]
    pub const fn hfnum(self) -> crate::common::Reg<regs::Hfnum, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c408usize) as _) }
    }
    #[doc = "Host Periodic Transmit FIFO/Queue Status Register."]
    #[inline(always)]
    pub const fn hptxsts(self) -> crate::common::Reg<regs::Hptxsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c410usize) as _) }
    }
    #[doc = "Host All Channels Interrupt Register."]
    #[inline(always)]
    pub const fn haint(self) -> crate::common::Reg<regs::Haint, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c414usize) as _) }
    }
    #[doc = "Host All Channels Interrupt Mask Register."]
    #[inline(always)]
    pub const fn haintmsk(self) -> crate::common::Reg<regs::Haintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c418usize) as _) }
    }
    #[doc = "Host Port Control and Status Register."]
    #[inline(always)]
    pub const fn hprt(self) -> crate::common::Reg<regs::Hprt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c440usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc0_char(self) -> crate::common::Reg<regs::Hc0Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c500usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc0_int(self) -> crate::common::Reg<regs::Hc0Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c508usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc0_intmsk(self) -> crate::common::Reg<regs::Hc0Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c50cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc0_tsiz(self) -> crate::common::Reg<regs::Hc0Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c510usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc0_dmaaddr(self) -> crate::common::Reg<regs::Hc0Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c514usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc1_char(self) -> crate::common::Reg<regs::Hc1Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c520usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc1_int(self) -> crate::common::Reg<regs::Hc1Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c528usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc1_intmsk(self) -> crate::common::Reg<regs::Hc1Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c52cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc1_tsiz(self) -> crate::common::Reg<regs::Hc1Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c530usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc1_dmaaddr(self) -> crate::common::Reg<regs::Hc1Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c534usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc2_char(self) -> crate::common::Reg<regs::Hc2Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c540usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc2_int(self) -> crate::common::Reg<regs::Hc2Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c548usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc2_intmsk(self) -> crate::common::Reg<regs::Hc2Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c54cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc2_tsiz(self) -> crate::common::Reg<regs::Hc2Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c550usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc2_dmaaddr(self) -> crate::common::Reg<regs::Hc2Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c554usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc3_char(self) -> crate::common::Reg<regs::Hc3Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c560usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc3_int(self) -> crate::common::Reg<regs::Hc3Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c568usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc3_intmsk(self) -> crate::common::Reg<regs::Hc3Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c56cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc3_tsiz(self) -> crate::common::Reg<regs::Hc3Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c570usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc3_dmaaddr(self) -> crate::common::Reg<regs::Hc3Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c574usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc4_char(self) -> crate::common::Reg<regs::Hc4Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c580usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc4_int(self) -> crate::common::Reg<regs::Hc4Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c588usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc4_intmsk(self) -> crate::common::Reg<regs::Hc4Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c58cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc4_tsiz(self) -> crate::common::Reg<regs::Hc4Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c590usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc4_dmaaddr(self) -> crate::common::Reg<regs::Hc4Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c594usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc5_char(self) -> crate::common::Reg<regs::Hc5Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5a0usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc5_int(self) -> crate::common::Reg<regs::Hc5Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5a8usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc5_intmsk(self) -> crate::common::Reg<regs::Hc5Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5acusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc5_tsiz(self) -> crate::common::Reg<regs::Hc5Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5b0usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc5_dmaaddr(self) -> crate::common::Reg<regs::Hc5Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5b4usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc6_char(self) -> crate::common::Reg<regs::Hc6Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5c0usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc6_int(self) -> crate::common::Reg<regs::Hc6Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5c8usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc6_intmsk(self) -> crate::common::Reg<regs::Hc6Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5ccusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc6_tsiz(self) -> crate::common::Reg<regs::Hc6Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5d0usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc6_dmaaddr(self) -> crate::common::Reg<regs::Hc6Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5d4usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc7_char(self) -> crate::common::Reg<regs::Hc7Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5e0usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc7_int(self) -> crate::common::Reg<regs::Hc7Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5e8usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc7_intmsk(self) -> crate::common::Reg<regs::Hc7Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5ecusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc7_tsiz(self) -> crate::common::Reg<regs::Hc7Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5f0usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc7_dmaaddr(self) -> crate::common::Reg<regs::Hc7Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c5f4usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc8_char(self) -> crate::common::Reg<regs::Hc8Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c600usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc8_int(self) -> crate::common::Reg<regs::Hc8Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c608usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc8_intmsk(self) -> crate::common::Reg<regs::Hc8Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c60cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc8_tsiz(self) -> crate::common::Reg<regs::Hc8Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c610usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc8_dmaaddr(self) -> crate::common::Reg<regs::Hc8Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c614usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc9_char(self) -> crate::common::Reg<regs::Hc9Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c620usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc9_int(self) -> crate::common::Reg<regs::Hc9Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c628usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc9_intmsk(self) -> crate::common::Reg<regs::Hc9Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c62cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc9_tsiz(self) -> crate::common::Reg<regs::Hc9Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c630usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc9_dmaaddr(self) -> crate::common::Reg<regs::Hc9Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c634usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc10_char(self) -> crate::common::Reg<regs::Hc10Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c640usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc10_int(self) -> crate::common::Reg<regs::Hc10Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c648usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc10_intmsk(self) -> crate::common::Reg<regs::Hc10Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c64cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc10_tsiz(self) -> crate::common::Reg<regs::Hc10Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c650usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc10_dmaaddr(self) -> crate::common::Reg<regs::Hc10Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c654usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc11_char(self) -> crate::common::Reg<regs::Hc11Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c660usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc11_int(self) -> crate::common::Reg<regs::Hc11Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c668usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc11_intmsk(self) -> crate::common::Reg<regs::Hc11Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c66cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc11_tsiz(self) -> crate::common::Reg<regs::Hc11Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c670usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc11_dmaaddr(self) -> crate::common::Reg<regs::Hc11Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c674usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc12_char(self) -> crate::common::Reg<regs::Hc12Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c680usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc12_int(self) -> crate::common::Reg<regs::Hc12Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c688usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc12_intmsk(self) -> crate::common::Reg<regs::Hc12Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c68cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc12_tsiz(self) -> crate::common::Reg<regs::Hc12Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c690usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc12_dmaaddr(self) -> crate::common::Reg<regs::Hc12Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c694usize) as _) }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn hc13_char(self) -> crate::common::Reg<regs::Hc13Char, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c6a0usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn hc13_int(self) -> crate::common::Reg<regs::Hc13Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c6a8usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn hc13_intmsk(self) -> crate::common::Reg<regs::Hc13Intmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c6acusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn hc13_tsiz(self) -> crate::common::Reg<regs::Hc13Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c6b0usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn hc13_dmaaddr(self) -> crate::common::Reg<regs::Hc13Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c6b4usize) as _) }
    }
    #[doc = "Device Configuration Register."]
    #[inline(always)]
    pub const fn dcfg(self) -> crate::common::Reg<regs::Dcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c800usize) as _) }
    }
    #[doc = "Device Control Register."]
    #[inline(always)]
    pub const fn dctl(self) -> crate::common::Reg<regs::Dctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c804usize) as _) }
    }
    #[doc = "Device Status Register."]
    #[inline(always)]
    pub const fn dsts(self) -> crate::common::Reg<regs::Dsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c808usize) as _) }
    }
    #[doc = "Device IN Endpoint Common Interrupt Mask Register."]
    #[inline(always)]
    pub const fn diepmsk(self) -> crate::common::Reg<regs::Diepmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c810usize) as _) }
    }
    #[doc = "Device OUT Endpoint Common Interrupt Mask Register."]
    #[inline(always)]
    pub const fn doepmsk(self) -> crate::common::Reg<regs::Doepmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c814usize) as _) }
    }
    #[doc = "Device All Endpoints Interrupt Register."]
    #[inline(always)]
    pub const fn daint(self) -> crate::common::Reg<regs::Daint, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c818usize) as _) }
    }
    #[doc = "Device All Endpoints Interrupt Mask Register."]
    #[inline(always)]
    pub const fn daintmsk(self) -> crate::common::Reg<regs::Daintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c81cusize) as _) }
    }
    #[doc = "Device VBUS Discharge Time Register."]
    #[inline(always)]
    pub const fn dvbusdis(self) -> crate::common::Reg<regs::Dvbusdis, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c828usize) as _) }
    }
    #[doc = "Device VBUS Pulsing Time Register."]
    #[inline(always)]
    pub const fn dvbuspulse(self) -> crate::common::Reg<regs::Dvbuspulse, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c82cusize) as _) }
    }
    #[doc = "Device IN Endpoint FIFO Empty Interrupt Mask Register."]
    #[inline(always)]
    pub const fn diepempmsk(self) -> crate::common::Reg<regs::Diepempmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c834usize) as _) }
    }
    #[doc = "Device IN Endpoint 0 Control Register."]
    #[inline(always)]
    pub const fn diep0ctl(self) -> crate::common::Reg<regs::Diep0ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c900usize) as _) }
    }
    #[doc = "Device IN Endpoint 0 Interrupt Register."]
    #[inline(always)]
    pub const fn diep0int(self) -> crate::common::Reg<regs::Diep0int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c908usize) as _) }
    }
    #[doc = "Device IN Endpoint 0 Transfer Size Register."]
    #[inline(always)]
    pub const fn diep0tsiz(self) -> crate::common::Reg<regs::Diep0tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c910usize) as _) }
    }
    #[doc = "Device IN Endpoint 0 DMA Address Register."]
    #[inline(always)]
    pub const fn diep0dmaaddr(self) -> crate::common::Reg<regs::Diep0dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c914usize) as _) }
    }
    #[doc = "Device IN Endpoint 0 Transmit FIFO Status Register."]
    #[inline(always)]
    pub const fn diep0txfsts(self) -> crate::common::Reg<regs::Diep0txfsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c918usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn diep0_ctl(self) -> crate::common::Reg<regs::Diep0Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c920usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn diep0_int(self) -> crate::common::Reg<regs::Diep0Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c928usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn diep0_tsiz(self) -> crate::common::Reg<regs::Diep0Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c930usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn diep0_dmaaddr(self) -> crate::common::Reg<regs::Diep0Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c934usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[inline(always)]
    pub const fn diep0_txfsts(self) -> crate::common::Reg<regs::Diep0Txfsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c938usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn diep1_ctl(self) -> crate::common::Reg<regs::Diep1Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c940usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn diep1_int(self) -> crate::common::Reg<regs::Diep1Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c948usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn diep1_tsiz(self) -> crate::common::Reg<regs::Diep1Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c950usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn diep1_dmaaddr(self) -> crate::common::Reg<regs::Diep1Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c954usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[inline(always)]
    pub const fn diep1_txfsts(self) -> crate::common::Reg<regs::Diep1Txfsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c958usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn diep2_ctl(self) -> crate::common::Reg<regs::Diep2Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c960usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn diep2_int(self) -> crate::common::Reg<regs::Diep2Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c968usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn diep2_tsiz(self) -> crate::common::Reg<regs::Diep2Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c970usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn diep2_dmaaddr(self) -> crate::common::Reg<regs::Diep2Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c974usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[inline(always)]
    pub const fn diep2_txfsts(self) -> crate::common::Reg<regs::Diep2Txfsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c978usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn diep3_ctl(self) -> crate::common::Reg<regs::Diep3Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c980usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn diep3_int(self) -> crate::common::Reg<regs::Diep3Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c988usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn diep3_tsiz(self) -> crate::common::Reg<regs::Diep3Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c990usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn diep3_dmaaddr(self) -> crate::common::Reg<regs::Diep3Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c994usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[inline(always)]
    pub const fn diep3_txfsts(self) -> crate::common::Reg<regs::Diep3Txfsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c998usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn diep4_ctl(self) -> crate::common::Reg<regs::Diep4Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9a0usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn diep4_int(self) -> crate::common::Reg<regs::Diep4Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9a8usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn diep4_tsiz(self) -> crate::common::Reg<regs::Diep4Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9b0usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn diep4_dmaaddr(self) -> crate::common::Reg<regs::Diep4Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9b4usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[inline(always)]
    pub const fn diep4_txfsts(self) -> crate::common::Reg<regs::Diep4Txfsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9b8usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn diep5_ctl(self) -> crate::common::Reg<regs::Diep5Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9c0usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn diep5_int(self) -> crate::common::Reg<regs::Diep5Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9c8usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn diep5_tsiz(self) -> crate::common::Reg<regs::Diep5Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9d0usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn diep5_dmaaddr(self) -> crate::common::Reg<regs::Diep5Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9d4usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[inline(always)]
    pub const fn diep5_txfsts(self) -> crate::common::Reg<regs::Diep5Txfsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_c9d8usize) as _) }
    }
    #[doc = "Device OUT Endpoint 0 Control Register."]
    #[inline(always)]
    pub const fn doep0ctl(self) -> crate::common::Reg<regs::Doep0ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb00usize) as _) }
    }
    #[doc = "Device OUT Endpoint 0 Interrupt Register."]
    #[inline(always)]
    pub const fn doep0int(self) -> crate::common::Reg<regs::Doep0int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb08usize) as _) }
    }
    #[doc = "Device OUT Endpoint 0 Transfer Size Register."]
    #[inline(always)]
    pub const fn doep0tsiz(self) -> crate::common::Reg<regs::Doep0tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb10usize) as _) }
    }
    #[doc = "Device OUT Endpoint 0 DMA Address Register."]
    #[inline(always)]
    pub const fn doep0dmaaddr(self) -> crate::common::Reg<regs::Doep0dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb14usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn doep0_ctl(self) -> crate::common::Reg<regs::Doep0Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb20usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn doep0_int(self) -> crate::common::Reg<regs::Doep0Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb28usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn doep0_tsiz(self) -> crate::common::Reg<regs::Doep0Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb30usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn doep0_dmaaddr(self) -> crate::common::Reg<regs::Doep0Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb34usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn doep1_ctl(self) -> crate::common::Reg<regs::Doep1Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb40usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn doep1_int(self) -> crate::common::Reg<regs::Doep1Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb48usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn doep1_tsiz(self) -> crate::common::Reg<regs::Doep1Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb50usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn doep1_dmaaddr(self) -> crate::common::Reg<regs::Doep1Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb54usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn doep2_ctl(self) -> crate::common::Reg<regs::Doep2Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb60usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn doep2_int(self) -> crate::common::Reg<regs::Doep2Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb68usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn doep2_tsiz(self) -> crate::common::Reg<regs::Doep2Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb70usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn doep2_dmaaddr(self) -> crate::common::Reg<regs::Doep2Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb74usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn doep3_ctl(self) -> crate::common::Reg<regs::Doep3Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb80usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn doep3_int(self) -> crate::common::Reg<regs::Doep3Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb88usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn doep3_tsiz(self) -> crate::common::Reg<regs::Doep3Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb90usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn doep3_dmaaddr(self) -> crate::common::Reg<regs::Doep3Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cb94usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn doep4_ctl(self) -> crate::common::Reg<regs::Doep4Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cba0usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn doep4_int(self) -> crate::common::Reg<regs::Doep4Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cba8usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn doep4_tsiz(self) -> crate::common::Reg<regs::Doep4Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cbb0usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn doep4_dmaaddr(self) -> crate::common::Reg<regs::Doep4Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cbb4usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn doep5_ctl(self) -> crate::common::Reg<regs::Doep5Ctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cbc0usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn doep5_int(self) -> crate::common::Reg<regs::Doep5Int, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cbc8usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn doep5_tsiz(self) -> crate::common::Reg<regs::Doep5Tsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cbd0usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn doep5_dmaaddr(self) -> crate::common::Reg<regs::Doep5Dmaaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_cbd4usize) as _) }
    }
    #[doc = "Power and Clock Gating Control Register."]
    #[inline(always)]
    pub const fn pcgcctl(self) -> crate::common::Reg<regs::Pcgcctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0003_ce00usize) as _) }
    }
}
pub mod regs {
    #[doc = "System Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "VBUSEN Active Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn vbusenap(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VBUSEN Active Polarity."]
        #[inline(always)]
        pub const fn set_vbusenap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DMPU Active Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn dmpuap(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DMPU Active Polarity."]
        #[inline(always)]
        pub const fn set_dmpuap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Voltage Regulator Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn vregdis(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage Regulator Disable."]
        #[inline(always)]
        pub const fn set_vregdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "VREGO Sense Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vregosen(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "VREGO Sense Enable."]
        #[inline(always)]
        pub const fn set_vregosen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Regulator Bias Programming Value in EM0/1."]
        #[must_use]
        #[inline(always)]
        pub const fn biasprogem01(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Regulator Bias Programming Value in EM0/1."]
        #[inline(always)]
        pub const fn set_biasprogem01(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Regulator Bias Programming Value in EM2/3."]
        #[must_use]
        #[inline(always)]
        pub const fn biasprogem23(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x03;
            val as u8
        }
        #[doc = "Regulator Bias Programming Value in EM2/3."]
        #[inline(always)]
        pub const fn set_biasprogem23(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val as u32) & 0x03) << 24usize);
        }
    }
    impl Default for Ctrl {
        #[inline(always)]
        fn default() -> Ctrl {
            Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ctrl")
                .field("vbusenap", &self.vbusenap())
                .field("dmpuap", &self.dmpuap())
                .field("vregdis", &self.vregdis())
                .field("vregosen", &self.vregosen())
                .field("biasprogem01", &self.biasprogem01())
                .field("biasprogem23", &self.biasprogem23())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ vbusenap: {=bool:?}, dmpuap: {=bool:?}, vregdis: {=bool:?}, vregosen: {=bool:?}, biasprogem01: {=u8:?}, biasprogem23: {=u8:?} }}",
                self.vbusenap(),
                self.dmpuap(),
                self.vregdis(),
                self.vregosen(),
                self.biasprogem01(),
                self.biasprogem23()
            )
        }
    }
    #[doc = "Device All Endpoints Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Daint(pub u32);
    impl Daint {
        #[doc = "IN Endpoint 0 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepint0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 0 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_inepint0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "IN Endpoint 1 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepint1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 1 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_inepint1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "IN Endpoint 2 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepint2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 2 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_inepint2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "IN Endpoint 3 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepint3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 3 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_inepint3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Endpoint 4 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepint4(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 4 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_inepint4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint 5 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepint5(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 5 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_inepint5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "IN Endpoint 6 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepint6(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 6 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_inepint6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "OUT Endpoint 0 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepint0(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 0 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_outepint0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "OUT Endpoint 1 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepint1(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 1 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_outepint1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "OUT Endpoint 2 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepint2(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 2 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_outepint2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "OUT Endpoint 3 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepint3(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 3 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_outepint3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "OUT Endpoint 4 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepint4(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 4 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_outepint4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "OUT Endpoint 5 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepint5(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 5 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_outepint5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "OUT Endpoint 6 Interrupt Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepint6(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 6 Interrupt Bit."]
        #[inline(always)]
        pub const fn set_outepint6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Daint {
        #[inline(always)]
        fn default() -> Daint {
            Daint(0)
        }
    }
    impl core::fmt::Debug for Daint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Daint")
                .field("inepint0", &self.inepint0())
                .field("inepint1", &self.inepint1())
                .field("inepint2", &self.inepint2())
                .field("inepint3", &self.inepint3())
                .field("inepint4", &self.inepint4())
                .field("inepint5", &self.inepint5())
                .field("inepint6", &self.inepint6())
                .field("outepint0", &self.outepint0())
                .field("outepint1", &self.outepint1())
                .field("outepint2", &self.outepint2())
                .field("outepint3", &self.outepint3())
                .field("outepint4", &self.outepint4())
                .field("outepint5", &self.outepint5())
                .field("outepint6", &self.outepint6())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Daint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Daint {{ inepint0: {=bool:?}, inepint1: {=bool:?}, inepint2: {=bool:?}, inepint3: {=bool:?}, inepint4: {=bool:?}, inepint5: {=bool:?}, inepint6: {=bool:?}, outepint0: {=bool:?}, outepint1: {=bool:?}, outepint2: {=bool:?}, outepint3: {=bool:?}, outepint4: {=bool:?}, outepint5: {=bool:?}, outepint6: {=bool:?} }}",
                self.inepint0(),
                self.inepint1(),
                self.inepint2(),
                self.inepint3(),
                self.inepint4(),
                self.inepint5(),
                self.inepint6(),
                self.outepint0(),
                self.outepint1(),
                self.outepint2(),
                self.outepint3(),
                self.outepint4(),
                self.outepint5(),
                self.outepint6()
            )
        }
    }
    #[doc = "Device All Endpoints Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Daintmsk(pub u32);
    impl Daintmsk {
        #[doc = "IN Endpoint 0 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepmsk0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 0 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_inepmsk0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "IN Endpoint 1 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepmsk1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 1 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_inepmsk1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "IN Endpoint 2 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepmsk2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 2 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_inepmsk2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "IN Endpoint 3 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepmsk3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 3 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_inepmsk3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Endpoint 4 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepmsk4(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 4 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_inepmsk4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint 5 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepmsk5(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 5 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_inepmsk5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "IN Endpoint 6 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn inepmsk6(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint 6 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_inepmsk6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "OUT Endpoint 0 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepmsk0(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 0 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_outepmsk0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "OUT Endpoint 1 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepmsk1(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 1 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_outepmsk1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "OUT Endpoint 2 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepmsk2(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 2 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_outepmsk2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "OUT Endpoint 3 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepmsk3(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 3 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_outepmsk3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "OUT Endpoint 4 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepmsk4(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 4 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_outepmsk4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "OUT Endpoint 5 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepmsk5(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 5 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_outepmsk5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "OUT Endpoint 6 Interrupt mask Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn outepmsk6(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoint 6 Interrupt mask Bit."]
        #[inline(always)]
        pub const fn set_outepmsk6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Daintmsk {
        #[inline(always)]
        fn default() -> Daintmsk {
            Daintmsk(0)
        }
    }
    impl core::fmt::Debug for Daintmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Daintmsk")
                .field("inepmsk0", &self.inepmsk0())
                .field("inepmsk1", &self.inepmsk1())
                .field("inepmsk2", &self.inepmsk2())
                .field("inepmsk3", &self.inepmsk3())
                .field("inepmsk4", &self.inepmsk4())
                .field("inepmsk5", &self.inepmsk5())
                .field("inepmsk6", &self.inepmsk6())
                .field("outepmsk0", &self.outepmsk0())
                .field("outepmsk1", &self.outepmsk1())
                .field("outepmsk2", &self.outepmsk2())
                .field("outepmsk3", &self.outepmsk3())
                .field("outepmsk4", &self.outepmsk4())
                .field("outepmsk5", &self.outepmsk5())
                .field("outepmsk6", &self.outepmsk6())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Daintmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Daintmsk {{ inepmsk0: {=bool:?}, inepmsk1: {=bool:?}, inepmsk2: {=bool:?}, inepmsk3: {=bool:?}, inepmsk4: {=bool:?}, inepmsk5: {=bool:?}, inepmsk6: {=bool:?}, outepmsk0: {=bool:?}, outepmsk1: {=bool:?}, outepmsk2: {=bool:?}, outepmsk3: {=bool:?}, outepmsk4: {=bool:?}, outepmsk5: {=bool:?}, outepmsk6: {=bool:?} }}",
                self.inepmsk0(),
                self.inepmsk1(),
                self.inepmsk2(),
                self.inepmsk3(),
                self.inepmsk4(),
                self.inepmsk5(),
                self.inepmsk6(),
                self.outepmsk0(),
                self.outepmsk1(),
                self.outepmsk2(),
                self.outepmsk3(),
                self.outepmsk4(),
                self.outepmsk5(),
                self.outepmsk6()
            )
        }
    }
    #[doc = "Device Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dcfg(pub u32);
    impl Dcfg {
        #[doc = "Device Speed."]
        #[must_use]
        #[inline(always)]
        pub const fn devspd(&self) -> super::vals::Devspd {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Devspd::from_bits(val as u8)
        }
        #[doc = "Device Speed."]
        #[inline(always)]
        pub const fn set_devspd(&mut self, val: super::vals::Devspd) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Non-Zero-Length Status OUT Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn nzstsouthshk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Non-Zero-Length Status OUT Handshake."]
        #[inline(always)]
        pub const fn set_nzstsouthshk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enable 32 KHz Suspend mode."]
        #[must_use]
        #[inline(always)]
        pub const fn ena32khzsusp(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Enable 32 KHz Suspend mode."]
        #[inline(always)]
        pub const fn set_ena32khzsusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 4usize)) | (((val as u32) & 0x7f) << 4usize);
        }
        #[doc = "Periodic Frame Interval."]
        #[must_use]
        #[inline(always)]
        pub const fn perfrint(&self) -> super::vals::Perfrint {
            let val = (self.0 >> 11usize) & 0x03;
            super::vals::Perfrint::from_bits(val as u8)
        }
        #[doc = "Periodic Frame Interval."]
        #[inline(always)]
        pub const fn set_perfrint(&mut self, val: super::vals::Perfrint) {
            self.0 = (self.0 & !(0x03 << 11usize)) | (((val.to_bits() as u32) & 0x03) << 11usize);
        }
        #[doc = "Resume Validation Period."]
        #[must_use]
        #[inline(always)]
        pub const fn resvalid(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x3f;
            val as u8
        }
        #[doc = "Resume Validation Period."]
        #[inline(always)]
        pub const fn set_resvalid(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 26usize)) | (((val as u32) & 0x3f) << 26usize);
        }
    }
    impl Default for Dcfg {
        #[inline(always)]
        fn default() -> Dcfg {
            Dcfg(0)
        }
    }
    impl core::fmt::Debug for Dcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dcfg")
                .field("devspd", &self.devspd())
                .field("nzstsouthshk", &self.nzstsouthshk())
                .field("ena32khzsusp", &self.ena32khzsusp())
                .field("devaddr", &self.devaddr())
                .field("perfrint", &self.perfrint())
                .field("resvalid", &self.resvalid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dcfg {{ devspd: {:?}, nzstsouthshk: {=bool:?}, ena32khzsusp: {=bool:?}, devaddr: {=u8:?}, perfrint: {:?}, resvalid: {=u8:?} }}",
                self.devspd(),
                self.nzstsouthshk(),
                self.ena32khzsusp(),
                self.devaddr(),
                self.perfrint(),
                self.resvalid()
            )
        }
    }
    #[doc = "Device Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dctl(pub u32);
    impl Dctl {
        #[doc = "Remote Wakeup Signaling."]
        #[must_use]
        #[inline(always)]
        pub const fn rmtwkupsig(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Remote Wakeup Signaling."]
        #[inline(always)]
        pub const fn set_rmtwkupsig(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Soft Disconnect."]
        #[must_use]
        #[inline(always)]
        pub const fn sftdiscon(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Soft Disconnect."]
        #[inline(always)]
        pub const fn set_sftdiscon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Global Non-periodic IN NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn gnpinnaksts(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Global Non-periodic IN NAK Status."]
        #[inline(always)]
        pub const fn set_gnpinnaksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Global OUT NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn goutnaksts(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Global OUT NAK Status."]
        #[inline(always)]
        pub const fn set_goutnaksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Test Control."]
        #[must_use]
        #[inline(always)]
        pub const fn tstctl(&self) -> super::vals::Tstctl {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Tstctl::from_bits(val as u8)
        }
        #[doc = "Test Control."]
        #[inline(always)]
        pub const fn set_tstctl(&mut self, val: super::vals::Tstctl) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Set Global Non-periodic IN NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn sgnpinnak(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Set Global Non-periodic IN NAK."]
        #[inline(always)]
        pub const fn set_sgnpinnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Clear Global Non-periodic IN NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cgnpinnak(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Global Non-periodic IN NAK."]
        #[inline(always)]
        pub const fn set_cgnpinnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Set Global OUT NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn sgoutnak(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Set Global OUT NAK."]
        #[inline(always)]
        pub const fn set_sgoutnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Clear Global OUT NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cgoutnak(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Global OUT NAK."]
        #[inline(always)]
        pub const fn set_cgoutnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Power-On Programming Done."]
        #[must_use]
        #[inline(always)]
        pub const fn pwronprgdone(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Power-On Programming Done."]
        #[inline(always)]
        pub const fn set_pwronprgdone(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Ignore Frame number For Isochronous End points."]
        #[must_use]
        #[inline(always)]
        pub const fn ignrfrmnum(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Ignore Frame number For Isochronous End points."]
        #[inline(always)]
        pub const fn set_ignrfrmnum(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "NAK on Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn nakonbble(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "NAK on Babble Error."]
        #[inline(always)]
        pub const fn set_nakonbble(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Dctl {
        #[inline(always)]
        fn default() -> Dctl {
            Dctl(0)
        }
    }
    impl core::fmt::Debug for Dctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dctl")
                .field("rmtwkupsig", &self.rmtwkupsig())
                .field("sftdiscon", &self.sftdiscon())
                .field("gnpinnaksts", &self.gnpinnaksts())
                .field("goutnaksts", &self.goutnaksts())
                .field("tstctl", &self.tstctl())
                .field("sgnpinnak", &self.sgnpinnak())
                .field("cgnpinnak", &self.cgnpinnak())
                .field("sgoutnak", &self.sgoutnak())
                .field("cgoutnak", &self.cgoutnak())
                .field("pwronprgdone", &self.pwronprgdone())
                .field("ignrfrmnum", &self.ignrfrmnum())
                .field("nakonbble", &self.nakonbble())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dctl {{ rmtwkupsig: {=bool:?}, sftdiscon: {=bool:?}, gnpinnaksts: {=bool:?}, goutnaksts: {=bool:?}, tstctl: {:?}, sgnpinnak: {=bool:?}, cgnpinnak: {=bool:?}, sgoutnak: {=bool:?}, cgoutnak: {=bool:?}, pwronprgdone: {=bool:?}, ignrfrmnum: {=bool:?}, nakonbble: {=bool:?} }}",
                self.rmtwkupsig(),
                self.sftdiscon(),
                self.gnpinnaksts(),
                self.goutnaksts(),
                self.tstctl(),
                self.sgnpinnak(),
                self.cgnpinnak(),
                self.sgoutnak(),
                self.cgoutnak(),
                self.pwronprgdone(),
                self.ignrfrmnum(),
                self.nakonbble()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0Ctl(pub u32);
    impl Diep0Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Diep0CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Diep0CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Diep0CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "TxFIFO Number."]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "TxFIFO Number."]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Diep0Ctl {
        #[inline(always)]
        fn default() -> Diep0Ctl {
            Diep0Ctl(0)
        }
    }
    impl core::fmt::Debug for Diep0Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("stall", &self.stall())
                .field("txfnum", &self.txfnum())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep0Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, stall: {=bool:?}, txfnum: {=u8:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.stall(),
                self.txfnum(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0Dmaaddr(pub u32);
    impl Diep0Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Diep0Dmaaddr {
        #[inline(always)]
        fn default() -> Diep0Dmaaddr {
            Diep0Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Diep0Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep0Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0Int(pub u32);
    impl Diep0Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timeout Condition."]
        #[must_use]
        #[inline(always)]
        pub const fn timeout(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timeout Condition."]
        #[inline(always)]
        pub const fn set_timeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn intkntxfemp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[inline(always)]
        pub const fn set_intkntxfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[must_use]
        #[inline(always)]
        pub const fn inepnakeff(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[inline(always)]
        pub const fn set_inepnakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transmit FIFO Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn txfemp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO Empty."]
        #[inline(always)]
        pub const fn set_txfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diep0Int {
        #[inline(always)]
        fn default() -> Diep0Int {
            Diep0Int(0)
        }
    }
    impl core::fmt::Debug for Diep0Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("timeout", &self.timeout())
                .field("intkntxfemp", &self.intkntxfemp())
                .field("inepnakeff", &self.inepnakeff())
                .field("txfemp", &self.txfemp())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep0Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, timeout: {=bool:?}, intkntxfemp: {=bool:?}, inepnakeff: {=bool:?}, txfemp: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.timeout(),
                self.intkntxfemp(),
                self.inepnakeff(),
                self.txfemp(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0Tsiz(pub u32);
    impl Diep0Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Diep0Tsiz {
        #[inline(always)]
        fn default() -> Diep0Tsiz {
            Diep0Tsiz(0)
        }
    }
    impl core::fmt::Debug for Diep0Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("mc", &self.mc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep0Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, mc: {=u8:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.mc()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0Txfsts(pub u32);
    impl Diep0Txfsts {
        #[doc = "TxFIFO Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn spcavail(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TxFIFO Space Available."]
        #[inline(always)]
        pub const fn set_spcavail(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Diep0Txfsts {
        #[inline(always)]
        fn default() -> Diep0Txfsts {
            Diep0Txfsts(0)
        }
    }
    impl core::fmt::Debug for Diep0Txfsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0Txfsts")
                .field("spcavail", &self.spcavail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0Txfsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep0Txfsts {{ spcavail: {=u16:?} }}", self.spcavail())
        }
    }
    #[doc = "Device IN Endpoint 0 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0ctl(pub u32);
    impl Diep0ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> super::vals::Diep0ctlMps {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Diep0ctlMps::from_bits(val as u8)
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: super::vals::Diep0ctlMps) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0x03;
            val as u8
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val as u32) & 0x03) << 18usize);
        }
        #[doc = "Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "TxFIFO Number."]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "TxFIFO Number."]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Diep0ctl {
        #[inline(always)]
        fn default() -> Diep0ctl {
            Diep0ctl(0)
        }
    }
    impl core::fmt::Debug for Diep0ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("stall", &self.stall())
                .field("txfnum", &self.txfnum())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep0ctl {{ mps: {:?}, usbactep: {=bool:?}, naksts: {=bool:?}, eptype: {=u8:?}, stall: {=bool:?}, txfnum: {=u8:?}, cnak: {=bool:?}, snak: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.naksts(),
                self.eptype(),
                self.stall(),
                self.txfnum(),
                self.cnak(),
                self.snak(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device IN Endpoint 0 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0dmaaddr(pub u32);
    impl Diep0dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn diep0dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_diep0dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Diep0dmaaddr {
        #[inline(always)]
        fn default() -> Diep0dmaaddr {
            Diep0dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Diep0dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0dmaaddr")
                .field("diep0dmaaddr", &self.diep0dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep0dmaaddr {{ diep0dmaaddr: {=u32:?} }}", self.diep0dmaaddr())
        }
    }
    #[doc = "Device IN Endpoint 0 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0int(pub u32);
    impl Diep0int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timeout Condition."]
        #[must_use]
        #[inline(always)]
        pub const fn timeout(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timeout Condition."]
        #[inline(always)]
        pub const fn set_timeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn intkntxfemp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[inline(always)]
        pub const fn set_intkntxfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[must_use]
        #[inline(always)]
        pub const fn inepnakeff(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[inline(always)]
        pub const fn set_inepnakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transmit FIFO Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn txfemp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO Empty."]
        #[inline(always)]
        pub const fn set_txfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diep0int {
        #[inline(always)]
        fn default() -> Diep0int {
            Diep0int(0)
        }
    }
    impl core::fmt::Debug for Diep0int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("timeout", &self.timeout())
                .field("intkntxfemp", &self.intkntxfemp())
                .field("inepnakeff", &self.inepnakeff())
                .field("txfemp", &self.txfemp())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep0int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, timeout: {=bool:?}, intkntxfemp: {=bool:?}, inepnakeff: {=bool:?}, txfemp: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.timeout(),
                self.intkntxfemp(),
                self.inepnakeff(),
                self.txfemp(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device IN Endpoint 0 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0tsiz(pub u32);
    impl Diep0tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u8 {
            let val = (self.0 >> 19usize) & 0x03;
            val as u8
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 19usize)) | (((val as u32) & 0x03) << 19usize);
        }
    }
    impl Default for Diep0tsiz {
        #[inline(always)]
        fn default() -> Diep0tsiz {
            Diep0tsiz(0)
        }
    }
    impl core::fmt::Debug for Diep0tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep0tsiz {{ xfersize: {=u8:?}, pktcnt: {=u8:?} }}",
                self.xfersize(),
                self.pktcnt()
            )
        }
    }
    #[doc = "Device IN Endpoint 0 Transmit FIFO Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep0txfsts(pub u32);
    impl Diep0txfsts {
        #[doc = "TxFIFO Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn spcavail(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TxFIFO Space Available."]
        #[inline(always)]
        pub const fn set_spcavail(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Diep0txfsts {
        #[inline(always)]
        fn default() -> Diep0txfsts {
            Diep0txfsts(0)
        }
    }
    impl core::fmt::Debug for Diep0txfsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep0txfsts")
                .field("spcavail", &self.spcavail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep0txfsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep0txfsts {{ spcavail: {=u16:?} }}", self.spcavail())
        }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep1Ctl(pub u32);
    impl Diep1Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Diep1CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Diep1CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Diep1CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "TxFIFO Number."]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "TxFIFO Number."]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Diep1Ctl {
        #[inline(always)]
        fn default() -> Diep1Ctl {
            Diep1Ctl(0)
        }
    }
    impl core::fmt::Debug for Diep1Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep1Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("stall", &self.stall())
                .field("txfnum", &self.txfnum())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep1Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep1Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, stall: {=bool:?}, txfnum: {=u8:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.stall(),
                self.txfnum(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep1Dmaaddr(pub u32);
    impl Diep1Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Diep1Dmaaddr {
        #[inline(always)]
        fn default() -> Diep1Dmaaddr {
            Diep1Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Diep1Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep1Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep1Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep1Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep1Int(pub u32);
    impl Diep1Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timeout Condition."]
        #[must_use]
        #[inline(always)]
        pub const fn timeout(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timeout Condition."]
        #[inline(always)]
        pub const fn set_timeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn intkntxfemp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[inline(always)]
        pub const fn set_intkntxfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[must_use]
        #[inline(always)]
        pub const fn inepnakeff(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[inline(always)]
        pub const fn set_inepnakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transmit FIFO Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn txfemp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO Empty."]
        #[inline(always)]
        pub const fn set_txfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diep1Int {
        #[inline(always)]
        fn default() -> Diep1Int {
            Diep1Int(0)
        }
    }
    impl core::fmt::Debug for Diep1Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep1Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("timeout", &self.timeout())
                .field("intkntxfemp", &self.intkntxfemp())
                .field("inepnakeff", &self.inepnakeff())
                .field("txfemp", &self.txfemp())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep1Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep1Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, timeout: {=bool:?}, intkntxfemp: {=bool:?}, inepnakeff: {=bool:?}, txfemp: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.timeout(),
                self.intkntxfemp(),
                self.inepnakeff(),
                self.txfemp(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep1Tsiz(pub u32);
    impl Diep1Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Diep1Tsiz {
        #[inline(always)]
        fn default() -> Diep1Tsiz {
            Diep1Tsiz(0)
        }
    }
    impl core::fmt::Debug for Diep1Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep1Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("mc", &self.mc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep1Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep1Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, mc: {=u8:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.mc()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep1Txfsts(pub u32);
    impl Diep1Txfsts {
        #[doc = "TxFIFO Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn spcavail(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TxFIFO Space Available."]
        #[inline(always)]
        pub const fn set_spcavail(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Diep1Txfsts {
        #[inline(always)]
        fn default() -> Diep1Txfsts {
            Diep1Txfsts(0)
        }
    }
    impl core::fmt::Debug for Diep1Txfsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep1Txfsts")
                .field("spcavail", &self.spcavail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep1Txfsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep1Txfsts {{ spcavail: {=u16:?} }}", self.spcavail())
        }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep2Ctl(pub u32);
    impl Diep2Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Diep2CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Diep2CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Diep2CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "TxFIFO Number."]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "TxFIFO Number."]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Diep2Ctl {
        #[inline(always)]
        fn default() -> Diep2Ctl {
            Diep2Ctl(0)
        }
    }
    impl core::fmt::Debug for Diep2Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep2Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("stall", &self.stall())
                .field("txfnum", &self.txfnum())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep2Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep2Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, stall: {=bool:?}, txfnum: {=u8:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.stall(),
                self.txfnum(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep2Dmaaddr(pub u32);
    impl Diep2Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Diep2Dmaaddr {
        #[inline(always)]
        fn default() -> Diep2Dmaaddr {
            Diep2Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Diep2Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep2Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep2Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep2Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep2Int(pub u32);
    impl Diep2Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timeout Condition."]
        #[must_use]
        #[inline(always)]
        pub const fn timeout(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timeout Condition."]
        #[inline(always)]
        pub const fn set_timeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn intkntxfemp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[inline(always)]
        pub const fn set_intkntxfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[must_use]
        #[inline(always)]
        pub const fn inepnakeff(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[inline(always)]
        pub const fn set_inepnakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transmit FIFO Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn txfemp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO Empty."]
        #[inline(always)]
        pub const fn set_txfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diep2Int {
        #[inline(always)]
        fn default() -> Diep2Int {
            Diep2Int(0)
        }
    }
    impl core::fmt::Debug for Diep2Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep2Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("timeout", &self.timeout())
                .field("intkntxfemp", &self.intkntxfemp())
                .field("inepnakeff", &self.inepnakeff())
                .field("txfemp", &self.txfemp())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep2Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep2Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, timeout: {=bool:?}, intkntxfemp: {=bool:?}, inepnakeff: {=bool:?}, txfemp: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.timeout(),
                self.intkntxfemp(),
                self.inepnakeff(),
                self.txfemp(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep2Tsiz(pub u32);
    impl Diep2Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Diep2Tsiz {
        #[inline(always)]
        fn default() -> Diep2Tsiz {
            Diep2Tsiz(0)
        }
    }
    impl core::fmt::Debug for Diep2Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep2Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("mc", &self.mc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep2Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep2Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, mc: {=u8:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.mc()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep2Txfsts(pub u32);
    impl Diep2Txfsts {
        #[doc = "TxFIFO Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn spcavail(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TxFIFO Space Available."]
        #[inline(always)]
        pub const fn set_spcavail(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Diep2Txfsts {
        #[inline(always)]
        fn default() -> Diep2Txfsts {
            Diep2Txfsts(0)
        }
    }
    impl core::fmt::Debug for Diep2Txfsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep2Txfsts")
                .field("spcavail", &self.spcavail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep2Txfsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep2Txfsts {{ spcavail: {=u16:?} }}", self.spcavail())
        }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep3Ctl(pub u32);
    impl Diep3Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Diep3CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Diep3CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Diep3CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "TxFIFO Number."]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "TxFIFO Number."]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Diep3Ctl {
        #[inline(always)]
        fn default() -> Diep3Ctl {
            Diep3Ctl(0)
        }
    }
    impl core::fmt::Debug for Diep3Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep3Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("stall", &self.stall())
                .field("txfnum", &self.txfnum())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep3Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep3Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, stall: {=bool:?}, txfnum: {=u8:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.stall(),
                self.txfnum(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep3Dmaaddr(pub u32);
    impl Diep3Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Diep3Dmaaddr {
        #[inline(always)]
        fn default() -> Diep3Dmaaddr {
            Diep3Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Diep3Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep3Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep3Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep3Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep3Int(pub u32);
    impl Diep3Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timeout Condition."]
        #[must_use]
        #[inline(always)]
        pub const fn timeout(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timeout Condition."]
        #[inline(always)]
        pub const fn set_timeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn intkntxfemp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[inline(always)]
        pub const fn set_intkntxfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[must_use]
        #[inline(always)]
        pub const fn inepnakeff(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[inline(always)]
        pub const fn set_inepnakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transmit FIFO Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn txfemp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO Empty."]
        #[inline(always)]
        pub const fn set_txfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diep3Int {
        #[inline(always)]
        fn default() -> Diep3Int {
            Diep3Int(0)
        }
    }
    impl core::fmt::Debug for Diep3Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep3Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("timeout", &self.timeout())
                .field("intkntxfemp", &self.intkntxfemp())
                .field("inepnakeff", &self.inepnakeff())
                .field("txfemp", &self.txfemp())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep3Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep3Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, timeout: {=bool:?}, intkntxfemp: {=bool:?}, inepnakeff: {=bool:?}, txfemp: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.timeout(),
                self.intkntxfemp(),
                self.inepnakeff(),
                self.txfemp(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep3Tsiz(pub u32);
    impl Diep3Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Diep3Tsiz {
        #[inline(always)]
        fn default() -> Diep3Tsiz {
            Diep3Tsiz(0)
        }
    }
    impl core::fmt::Debug for Diep3Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep3Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("mc", &self.mc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep3Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep3Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, mc: {=u8:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.mc()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep3Txfsts(pub u32);
    impl Diep3Txfsts {
        #[doc = "TxFIFO Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn spcavail(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TxFIFO Space Available."]
        #[inline(always)]
        pub const fn set_spcavail(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Diep3Txfsts {
        #[inline(always)]
        fn default() -> Diep3Txfsts {
            Diep3Txfsts(0)
        }
    }
    impl core::fmt::Debug for Diep3Txfsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep3Txfsts")
                .field("spcavail", &self.spcavail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep3Txfsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep3Txfsts {{ spcavail: {=u16:?} }}", self.spcavail())
        }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep4Ctl(pub u32);
    impl Diep4Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Diep4CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Diep4CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Diep4CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "TxFIFO Number."]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "TxFIFO Number."]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Diep4Ctl {
        #[inline(always)]
        fn default() -> Diep4Ctl {
            Diep4Ctl(0)
        }
    }
    impl core::fmt::Debug for Diep4Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep4Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("stall", &self.stall())
                .field("txfnum", &self.txfnum())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep4Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep4Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, stall: {=bool:?}, txfnum: {=u8:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.stall(),
                self.txfnum(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep4Dmaaddr(pub u32);
    impl Diep4Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Diep4Dmaaddr {
        #[inline(always)]
        fn default() -> Diep4Dmaaddr {
            Diep4Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Diep4Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep4Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep4Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep4Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep4Int(pub u32);
    impl Diep4Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timeout Condition."]
        #[must_use]
        #[inline(always)]
        pub const fn timeout(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timeout Condition."]
        #[inline(always)]
        pub const fn set_timeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn intkntxfemp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[inline(always)]
        pub const fn set_intkntxfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[must_use]
        #[inline(always)]
        pub const fn inepnakeff(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[inline(always)]
        pub const fn set_inepnakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transmit FIFO Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn txfemp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO Empty."]
        #[inline(always)]
        pub const fn set_txfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diep4Int {
        #[inline(always)]
        fn default() -> Diep4Int {
            Diep4Int(0)
        }
    }
    impl core::fmt::Debug for Diep4Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep4Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("timeout", &self.timeout())
                .field("intkntxfemp", &self.intkntxfemp())
                .field("inepnakeff", &self.inepnakeff())
                .field("txfemp", &self.txfemp())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep4Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep4Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, timeout: {=bool:?}, intkntxfemp: {=bool:?}, inepnakeff: {=bool:?}, txfemp: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.timeout(),
                self.intkntxfemp(),
                self.inepnakeff(),
                self.txfemp(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep4Tsiz(pub u32);
    impl Diep4Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Diep4Tsiz {
        #[inline(always)]
        fn default() -> Diep4Tsiz {
            Diep4Tsiz(0)
        }
    }
    impl core::fmt::Debug for Diep4Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep4Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("mc", &self.mc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep4Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep4Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, mc: {=u8:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.mc()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep4Txfsts(pub u32);
    impl Diep4Txfsts {
        #[doc = "TxFIFO Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn spcavail(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TxFIFO Space Available."]
        #[inline(always)]
        pub const fn set_spcavail(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Diep4Txfsts {
        #[inline(always)]
        fn default() -> Diep4Txfsts {
            Diep4Txfsts(0)
        }
    }
    impl core::fmt::Debug for Diep4Txfsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep4Txfsts")
                .field("spcavail", &self.spcavail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep4Txfsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep4Txfsts {{ spcavail: {=u16:?} }}", self.spcavail())
        }
    }
    #[doc = "Device IN Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep5Ctl(pub u32);
    impl Diep5Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even or Odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Diep5CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Diep5CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Diep5CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "TxFIFO Number."]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "TxFIFO Number."]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Diep5Ctl {
        #[inline(always)]
        fn default() -> Diep5Ctl {
            Diep5Ctl(0)
        }
    }
    impl core::fmt::Debug for Diep5Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep5Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("stall", &self.stall())
                .field("txfnum", &self.txfnum())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep5Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep5Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, stall: {=bool:?}, txfnum: {=u8:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.stall(),
                self.txfnum(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep5Dmaaddr(pub u32);
    impl Diep5Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Diep5Dmaaddr {
        #[inline(always)]
        fn default() -> Diep5Dmaaddr {
            Diep5Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Diep5Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep5Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep5Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep5Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep5Int(pub u32);
    impl Diep5Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timeout Condition."]
        #[must_use]
        #[inline(always)]
        pub const fn timeout(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timeout Condition."]
        #[inline(always)]
        pub const fn set_timeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn intkntxfemp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Token Received When TxFIFO is Empty."]
        #[inline(always)]
        pub const fn set_intkntxfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[must_use]
        #[inline(always)]
        pub const fn inepnakeff(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint NAK Effective."]
        #[inline(always)]
        pub const fn set_inepnakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transmit FIFO Empty."]
        #[must_use]
        #[inline(always)]
        pub const fn txfemp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO Empty."]
        #[inline(always)]
        pub const fn set_txfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diep5Int {
        #[inline(always)]
        fn default() -> Diep5Int {
            Diep5Int(0)
        }
    }
    impl core::fmt::Debug for Diep5Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep5Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("timeout", &self.timeout())
                .field("intkntxfemp", &self.intkntxfemp())
                .field("inepnakeff", &self.inepnakeff())
                .field("txfemp", &self.txfemp())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep5Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep5Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, timeout: {=bool:?}, intkntxfemp: {=bool:?}, inepnakeff: {=bool:?}, txfemp: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.timeout(),
                self.intkntxfemp(),
                self.inepnakeff(),
                self.txfemp(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep5Tsiz(pub u32);
    impl Diep5Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Diep5Tsiz {
        #[inline(always)]
        fn default() -> Diep5Tsiz {
            Diep5Tsiz(0)
        }
    }
    impl core::fmt::Debug for Diep5Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep5Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("mc", &self.mc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep5Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diep5Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, mc: {=u8:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.mc()
            )
        }
    }
    #[doc = "Device IN Endpoint x+1 Transmit FIFO Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diep5Txfsts(pub u32);
    impl Diep5Txfsts {
        #[doc = "TxFIFO Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn spcavail(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TxFIFO Space Available."]
        #[inline(always)]
        pub const fn set_spcavail(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Diep5Txfsts {
        #[inline(always)]
        fn default() -> Diep5Txfsts {
            Diep5Txfsts(0)
        }
    }
    impl core::fmt::Debug for Diep5Txfsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diep5Txfsts")
                .field("spcavail", &self.spcavail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diep5Txfsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diep5Txfsts {{ spcavail: {=u16:?} }}", self.spcavail())
        }
    }
    #[doc = "Device IN Endpoint FIFO Empty Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diepempmsk(pub u32);
    impl Diepempmsk {
        #[doc = "IN EP Tx FIFO Empty Interrupt Mask Bits."]
        #[must_use]
        #[inline(always)]
        pub const fn diepempmsk(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "IN EP Tx FIFO Empty Interrupt Mask Bits."]
        #[inline(always)]
        pub const fn set_diepempmsk(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Diepempmsk {
        #[inline(always)]
        fn default() -> Diepempmsk {
            Diepempmsk(0)
        }
    }
    impl core::fmt::Debug for Diepempmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diepempmsk")
                .field("diepempmsk", &self.diepempmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diepempmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diepempmsk {{ diepempmsk: {=u16:?} }}", self.diepempmsk())
        }
    }
    #[doc = "Device IN Endpoint Common Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diepmsk(pub u32);
    impl Diepmsk {
        #[doc = "Transfer Completed Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbldmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt Mask."]
        #[inline(always)]
        pub const fn set_epdisbldmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timeout Condition Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn timeoutmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timeout Condition Mask."]
        #[inline(always)]
        pub const fn set_timeoutmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN Token Received When TxFIFO Empty Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn intkntxfempmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN Token Received When TxFIFO Empty Mask."]
        #[inline(always)]
        pub const fn set_intkntxfempmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN Endpoint NAK Effective Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn inepnakeffmsk(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoint NAK Effective Mask."]
        #[inline(always)]
        pub const fn set_inepnakeffmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Fifo Underrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn txfifoundrnmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Fifo Underrun Mask."]
        #[inline(always)]
        pub const fn set_txfifoundrnmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "NAK interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diepmsk {
        #[inline(always)]
        fn default() -> Diepmsk {
            Diepmsk(0)
        }
    }
    impl core::fmt::Debug for Diepmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diepmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("epdisbldmsk", &self.epdisbldmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("timeoutmsk", &self.timeoutmsk())
                .field("intkntxfempmsk", &self.intkntxfempmsk())
                .field("inepnakeffmsk", &self.inepnakeffmsk())
                .field("txfifoundrnmsk", &self.txfifoundrnmsk())
                .field("nakmsk", &self.nakmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diepmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diepmsk {{ xfercomplmsk: {=bool:?}, epdisbldmsk: {=bool:?}, ahberrmsk: {=bool:?}, timeoutmsk: {=bool:?}, intkntxfempmsk: {=bool:?}, inepnakeffmsk: {=bool:?}, txfifoundrnmsk: {=bool:?}, nakmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.epdisbldmsk(),
                self.ahberrmsk(),
                self.timeoutmsk(),
                self.intkntxfempmsk(),
                self.inepnakeffmsk(),
                self.txfifoundrnmsk(),
                self.nakmsk()
            )
        }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 1 Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dieptxf1(pub u32);
    impl Dieptxf1 {
        #[doc = "IN Endpoint FIFO 1 Transmit RAM Start Address."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfstaddr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "IN Endpoint FIFO 1 Transmit RAM Start Address."]
        #[inline(always)]
        pub const fn set_inepntxfstaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfdep(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[inline(always)]
        pub const fn set_inepntxfdep(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Dieptxf1 {
        #[inline(always)]
        fn default() -> Dieptxf1 {
            Dieptxf1(0)
        }
    }
    impl core::fmt::Debug for Dieptxf1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dieptxf1")
                .field("inepntxfstaddr", &self.inepntxfstaddr())
                .field("inepntxfdep", &self.inepntxfdep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dieptxf1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dieptxf1 {{ inepntxfstaddr: {=u16:?}, inepntxfdep: {=u16:?} }}",
                self.inepntxfstaddr(),
                self.inepntxfdep()
            )
        }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 2 Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dieptxf2(pub u32);
    impl Dieptxf2 {
        #[doc = "IN Endpoint FIFO 2 Transmit RAM Start Address."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfstaddr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "IN Endpoint FIFO 2 Transmit RAM Start Address."]
        #[inline(always)]
        pub const fn set_inepntxfstaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfdep(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[inline(always)]
        pub const fn set_inepntxfdep(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Dieptxf2 {
        #[inline(always)]
        fn default() -> Dieptxf2 {
            Dieptxf2(0)
        }
    }
    impl core::fmt::Debug for Dieptxf2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dieptxf2")
                .field("inepntxfstaddr", &self.inepntxfstaddr())
                .field("inepntxfdep", &self.inepntxfdep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dieptxf2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dieptxf2 {{ inepntxfstaddr: {=u16:?}, inepntxfdep: {=u16:?} }}",
                self.inepntxfstaddr(),
                self.inepntxfdep()
            )
        }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 3 Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dieptxf3(pub u32);
    impl Dieptxf3 {
        #[doc = "IN Endpoint FIFO 3 Transmit RAM Start Address."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfstaddr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "IN Endpoint FIFO 3 Transmit RAM Start Address."]
        #[inline(always)]
        pub const fn set_inepntxfstaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfdep(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[inline(always)]
        pub const fn set_inepntxfdep(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Dieptxf3 {
        #[inline(always)]
        fn default() -> Dieptxf3 {
            Dieptxf3(0)
        }
    }
    impl core::fmt::Debug for Dieptxf3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dieptxf3")
                .field("inepntxfstaddr", &self.inepntxfstaddr())
                .field("inepntxfdep", &self.inepntxfdep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dieptxf3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dieptxf3 {{ inepntxfstaddr: {=u16:?}, inepntxfdep: {=u16:?} }}",
                self.inepntxfstaddr(),
                self.inepntxfdep()
            )
        }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 4 Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dieptxf4(pub u32);
    impl Dieptxf4 {
        #[doc = "IN Endpoint FIFO 4 Transmit RAM Start Address."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfstaddr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "IN Endpoint FIFO 4 Transmit RAM Start Address."]
        #[inline(always)]
        pub const fn set_inepntxfstaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfdep(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[inline(always)]
        pub const fn set_inepntxfdep(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Dieptxf4 {
        #[inline(always)]
        fn default() -> Dieptxf4 {
            Dieptxf4(0)
        }
    }
    impl core::fmt::Debug for Dieptxf4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dieptxf4")
                .field("inepntxfstaddr", &self.inepntxfstaddr())
                .field("inepntxfdep", &self.inepntxfdep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dieptxf4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dieptxf4 {{ inepntxfstaddr: {=u16:?}, inepntxfdep: {=u16:?} }}",
                self.inepntxfstaddr(),
                self.inepntxfdep()
            )
        }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 5 Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dieptxf5(pub u32);
    impl Dieptxf5 {
        #[doc = "IN Endpoint FIFO 5 Transmit RAM Start Address."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfstaddr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "IN Endpoint FIFO 5 Transmit RAM Start Address."]
        #[inline(always)]
        pub const fn set_inepntxfstaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfdep(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[inline(always)]
        pub const fn set_inepntxfdep(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Dieptxf5 {
        #[inline(always)]
        fn default() -> Dieptxf5 {
            Dieptxf5(0)
        }
    }
    impl core::fmt::Debug for Dieptxf5 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dieptxf5")
                .field("inepntxfstaddr", &self.inepntxfstaddr())
                .field("inepntxfdep", &self.inepntxfdep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dieptxf5 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dieptxf5 {{ inepntxfstaddr: {=u16:?}, inepntxfdep: {=u16:?} }}",
                self.inepntxfstaddr(),
                self.inepntxfdep()
            )
        }
    }
    #[doc = "Device IN Endpoint Transmit FIFO 6 Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dieptxf6(pub u32);
    impl Dieptxf6 {
        #[doc = "IN Endpoint FIFO 6 Transmit RAM Start Address."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfstaddr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "IN Endpoint FIFO 6 Transmit RAM Start Address."]
        #[inline(always)]
        pub const fn set_inepntxfstaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[must_use]
        #[inline(always)]
        pub const fn inepntxfdep(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "IN Endpoint TxFIFO Depth."]
        #[inline(always)]
        pub const fn set_inepntxfdep(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Dieptxf6 {
        #[inline(always)]
        fn default() -> Dieptxf6 {
            Dieptxf6(0)
        }
    }
    impl core::fmt::Debug for Dieptxf6 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dieptxf6")
                .field("inepntxfstaddr", &self.inepntxfstaddr())
                .field("inepntxfdep", &self.inepntxfdep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dieptxf6 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dieptxf6 {{ inepntxfstaddr: {=u16:?}, inepntxfdep: {=u16:?} }}",
                self.inepntxfstaddr(),
                self.inepntxfdep()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep0Ctl(pub u32);
    impl Doep0Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Doep0CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Doep0CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Doep0CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Snoop Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn snp(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Snoop Mode."]
        #[inline(always)]
        pub const fn set_snp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "STALL Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Doep0Ctl {
        #[inline(always)]
        fn default() -> Doep0Ctl {
            Doep0Ctl(0)
        }
    }
    impl core::fmt::Debug for Doep0Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep0Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("snp", &self.snp())
                .field("stall", &self.stall())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep0Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep0Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, snp: {=bool:?}, stall: {=bool:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.snp(),
                self.stall(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep0Dmaaddr(pub u32);
    impl Doep0Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Doep0Dmaaddr {
        #[inline(always)]
        fn default() -> Doep0Dmaaddr {
            Doep0Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Doep0Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep0Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep0Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Doep0Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep0Int(pub u32);
    impl Doep0Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Setup Phase Done."]
        #[must_use]
        #[inline(always)]
        pub const fn setup(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Setup Phase Done."]
        #[inline(always)]
        pub const fn set_setup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[must_use]
        #[inline(always)]
        pub const fn outtknepdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[inline(always)]
        pub const fn set_outtknepdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[must_use]
        #[inline(always)]
        pub const fn back2backsetup(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[inline(always)]
        pub const fn set_back2backsetup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Doep0Int {
        #[inline(always)]
        fn default() -> Doep0Int {
            Doep0Int(0)
        }
    }
    impl core::fmt::Debug for Doep0Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep0Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("setup", &self.setup())
                .field("outtknepdis", &self.outtknepdis())
                .field("back2backsetup", &self.back2backsetup())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep0Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep0Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, setup: {=bool:?}, outtknepdis: {=bool:?}, back2backsetup: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.setup(),
                self.outtknepdis(),
                self.back2backsetup(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep0Tsiz(pub u32);
    impl Doep0Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdpidsupcnt(&self) -> super::vals::Doep0TsizRxdpidsupcnt {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Doep0TsizRxdpidsupcnt::from_bits(val as u8)
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[inline(always)]
        pub const fn set_rxdpidsupcnt(&mut self, val: super::vals::Doep0TsizRxdpidsupcnt) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Doep0Tsiz {
        #[inline(always)]
        fn default() -> Doep0Tsiz {
            Doep0Tsiz(0)
        }
    }
    impl core::fmt::Debug for Doep0Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep0Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("rxdpidsupcnt", &self.rxdpidsupcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep0Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep0Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, rxdpidsupcnt: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.rxdpidsupcnt()
            )
        }
    }
    #[doc = "Device OUT Endpoint 0 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep0ctl(pub u32);
    impl Doep0ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> super::vals::Doep0ctlMps {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Doep0ctlMps::from_bits(val as u8)
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: super::vals::Doep0ctlMps) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0x03;
            val as u8
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val as u32) & 0x03) << 18usize);
        }
        #[doc = "Snoop Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn snp(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Snoop Mode."]
        #[inline(always)]
        pub const fn set_snp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Doep0ctl {
        #[inline(always)]
        fn default() -> Doep0ctl {
            Doep0ctl(0)
        }
    }
    impl core::fmt::Debug for Doep0ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep0ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("snp", &self.snp())
                .field("stall", &self.stall())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep0ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep0ctl {{ mps: {:?}, usbactep: {=bool:?}, naksts: {=bool:?}, eptype: {=u8:?}, snp: {=bool:?}, stall: {=bool:?}, cnak: {=bool:?}, snak: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.naksts(),
                self.eptype(),
                self.snp(),
                self.stall(),
                self.cnak(),
                self.snak(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device OUT Endpoint 0 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep0dmaaddr(pub u32);
    impl Doep0dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn doep0dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_doep0dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Doep0dmaaddr {
        #[inline(always)]
        fn default() -> Doep0dmaaddr {
            Doep0dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Doep0dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep0dmaaddr")
                .field("doep0dmaaddr", &self.doep0dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep0dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Doep0dmaaddr {{ doep0dmaaddr: {=u32:?} }}", self.doep0dmaaddr())
        }
    }
    #[doc = "Device OUT Endpoint 0 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep0int(pub u32);
    impl Doep0int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Setup Phase Done."]
        #[must_use]
        #[inline(always)]
        pub const fn setup(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Setup Phase Done."]
        #[inline(always)]
        pub const fn set_setup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[must_use]
        #[inline(always)]
        pub const fn outtknepdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[inline(always)]
        pub const fn set_outtknepdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[must_use]
        #[inline(always)]
        pub const fn back2backsetup(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[inline(always)]
        pub const fn set_back2backsetup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Doep0int {
        #[inline(always)]
        fn default() -> Doep0int {
            Doep0int(0)
        }
    }
    impl core::fmt::Debug for Doep0int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep0int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("setup", &self.setup())
                .field("outtknepdis", &self.outtknepdis())
                .field("back2backsetup", &self.back2backsetup())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep0int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep0int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, setup: {=bool:?}, outtknepdis: {=bool:?}, back2backsetup: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.setup(),
                self.outtknepdis(),
                self.back2backsetup(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device OUT Endpoint 0 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep0tsiz(pub u32);
    impl Doep0tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "SETUP Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn supcnt(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x03;
            val as u8
        }
        #[doc = "SETUP Packet Count."]
        #[inline(always)]
        pub const fn set_supcnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Doep0tsiz {
        #[inline(always)]
        fn default() -> Doep0tsiz {
            Doep0tsiz(0)
        }
    }
    impl core::fmt::Debug for Doep0tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep0tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("supcnt", &self.supcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep0tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep0tsiz {{ xfersize: {=u8:?}, pktcnt: {=bool:?}, supcnt: {=u8:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.supcnt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep1Ctl(pub u32);
    impl Doep1Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Doep1CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Doep1CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Doep1CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Snoop Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn snp(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Snoop Mode."]
        #[inline(always)]
        pub const fn set_snp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "STALL Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Doep1Ctl {
        #[inline(always)]
        fn default() -> Doep1Ctl {
            Doep1Ctl(0)
        }
    }
    impl core::fmt::Debug for Doep1Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep1Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("snp", &self.snp())
                .field("stall", &self.stall())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep1Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep1Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, snp: {=bool:?}, stall: {=bool:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.snp(),
                self.stall(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep1Dmaaddr(pub u32);
    impl Doep1Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Doep1Dmaaddr {
        #[inline(always)]
        fn default() -> Doep1Dmaaddr {
            Doep1Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Doep1Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep1Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep1Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Doep1Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep1Int(pub u32);
    impl Doep1Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Setup Phase Done."]
        #[must_use]
        #[inline(always)]
        pub const fn setup(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Setup Phase Done."]
        #[inline(always)]
        pub const fn set_setup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[must_use]
        #[inline(always)]
        pub const fn outtknepdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[inline(always)]
        pub const fn set_outtknepdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[must_use]
        #[inline(always)]
        pub const fn back2backsetup(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[inline(always)]
        pub const fn set_back2backsetup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Doep1Int {
        #[inline(always)]
        fn default() -> Doep1Int {
            Doep1Int(0)
        }
    }
    impl core::fmt::Debug for Doep1Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep1Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("setup", &self.setup())
                .field("outtknepdis", &self.outtknepdis())
                .field("back2backsetup", &self.back2backsetup())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep1Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep1Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, setup: {=bool:?}, outtknepdis: {=bool:?}, back2backsetup: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.setup(),
                self.outtknepdis(),
                self.back2backsetup(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep1Tsiz(pub u32);
    impl Doep1Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdpidsupcnt(&self) -> super::vals::Doep1TsizRxdpidsupcnt {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Doep1TsizRxdpidsupcnt::from_bits(val as u8)
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[inline(always)]
        pub const fn set_rxdpidsupcnt(&mut self, val: super::vals::Doep1TsizRxdpidsupcnt) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Doep1Tsiz {
        #[inline(always)]
        fn default() -> Doep1Tsiz {
            Doep1Tsiz(0)
        }
    }
    impl core::fmt::Debug for Doep1Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep1Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("rxdpidsupcnt", &self.rxdpidsupcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep1Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep1Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, rxdpidsupcnt: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.rxdpidsupcnt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep2Ctl(pub u32);
    impl Doep2Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Doep2CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Doep2CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Doep2CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Snoop Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn snp(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Snoop Mode."]
        #[inline(always)]
        pub const fn set_snp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "STALL Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Doep2Ctl {
        #[inline(always)]
        fn default() -> Doep2Ctl {
            Doep2Ctl(0)
        }
    }
    impl core::fmt::Debug for Doep2Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep2Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("snp", &self.snp())
                .field("stall", &self.stall())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep2Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep2Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, snp: {=bool:?}, stall: {=bool:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.snp(),
                self.stall(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep2Dmaaddr(pub u32);
    impl Doep2Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Doep2Dmaaddr {
        #[inline(always)]
        fn default() -> Doep2Dmaaddr {
            Doep2Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Doep2Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep2Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep2Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Doep2Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep2Int(pub u32);
    impl Doep2Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Setup Phase Done."]
        #[must_use]
        #[inline(always)]
        pub const fn setup(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Setup Phase Done."]
        #[inline(always)]
        pub const fn set_setup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[must_use]
        #[inline(always)]
        pub const fn outtknepdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[inline(always)]
        pub const fn set_outtknepdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[must_use]
        #[inline(always)]
        pub const fn back2backsetup(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[inline(always)]
        pub const fn set_back2backsetup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Doep2Int {
        #[inline(always)]
        fn default() -> Doep2Int {
            Doep2Int(0)
        }
    }
    impl core::fmt::Debug for Doep2Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep2Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("setup", &self.setup())
                .field("outtknepdis", &self.outtknepdis())
                .field("back2backsetup", &self.back2backsetup())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep2Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep2Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, setup: {=bool:?}, outtknepdis: {=bool:?}, back2backsetup: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.setup(),
                self.outtknepdis(),
                self.back2backsetup(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep2Tsiz(pub u32);
    impl Doep2Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdpidsupcnt(&self) -> super::vals::Doep2TsizRxdpidsupcnt {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Doep2TsizRxdpidsupcnt::from_bits(val as u8)
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[inline(always)]
        pub const fn set_rxdpidsupcnt(&mut self, val: super::vals::Doep2TsizRxdpidsupcnt) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Doep2Tsiz {
        #[inline(always)]
        fn default() -> Doep2Tsiz {
            Doep2Tsiz(0)
        }
    }
    impl core::fmt::Debug for Doep2Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep2Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("rxdpidsupcnt", &self.rxdpidsupcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep2Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep2Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, rxdpidsupcnt: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.rxdpidsupcnt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep3Ctl(pub u32);
    impl Doep3Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Doep3CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Doep3CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Doep3CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Snoop Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn snp(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Snoop Mode."]
        #[inline(always)]
        pub const fn set_snp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "STALL Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Doep3Ctl {
        #[inline(always)]
        fn default() -> Doep3Ctl {
            Doep3Ctl(0)
        }
    }
    impl core::fmt::Debug for Doep3Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep3Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("snp", &self.snp())
                .field("stall", &self.stall())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep3Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep3Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, snp: {=bool:?}, stall: {=bool:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.snp(),
                self.stall(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep3Dmaaddr(pub u32);
    impl Doep3Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Doep3Dmaaddr {
        #[inline(always)]
        fn default() -> Doep3Dmaaddr {
            Doep3Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Doep3Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep3Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep3Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Doep3Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep3Int(pub u32);
    impl Doep3Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Setup Phase Done."]
        #[must_use]
        #[inline(always)]
        pub const fn setup(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Setup Phase Done."]
        #[inline(always)]
        pub const fn set_setup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[must_use]
        #[inline(always)]
        pub const fn outtknepdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[inline(always)]
        pub const fn set_outtknepdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[must_use]
        #[inline(always)]
        pub const fn back2backsetup(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[inline(always)]
        pub const fn set_back2backsetup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Doep3Int {
        #[inline(always)]
        fn default() -> Doep3Int {
            Doep3Int(0)
        }
    }
    impl core::fmt::Debug for Doep3Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep3Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("setup", &self.setup())
                .field("outtknepdis", &self.outtknepdis())
                .field("back2backsetup", &self.back2backsetup())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep3Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep3Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, setup: {=bool:?}, outtknepdis: {=bool:?}, back2backsetup: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.setup(),
                self.outtknepdis(),
                self.back2backsetup(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep3Tsiz(pub u32);
    impl Doep3Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdpidsupcnt(&self) -> super::vals::Doep3TsizRxdpidsupcnt {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Doep3TsizRxdpidsupcnt::from_bits(val as u8)
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[inline(always)]
        pub const fn set_rxdpidsupcnt(&mut self, val: super::vals::Doep3TsizRxdpidsupcnt) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Doep3Tsiz {
        #[inline(always)]
        fn default() -> Doep3Tsiz {
            Doep3Tsiz(0)
        }
    }
    impl core::fmt::Debug for Doep3Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep3Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("rxdpidsupcnt", &self.rxdpidsupcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep3Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep3Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, rxdpidsupcnt: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.rxdpidsupcnt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep4Ctl(pub u32);
    impl Doep4Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Doep4CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Doep4CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Doep4CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Snoop Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn snp(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Snoop Mode."]
        #[inline(always)]
        pub const fn set_snp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "STALL Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Doep4Ctl {
        #[inline(always)]
        fn default() -> Doep4Ctl {
            Doep4Ctl(0)
        }
    }
    impl core::fmt::Debug for Doep4Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep4Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("snp", &self.snp())
                .field("stall", &self.stall())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep4Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep4Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, snp: {=bool:?}, stall: {=bool:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.snp(),
                self.stall(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep4Dmaaddr(pub u32);
    impl Doep4Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Doep4Dmaaddr {
        #[inline(always)]
        fn default() -> Doep4Dmaaddr {
            Doep4Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Doep4Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep4Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep4Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Doep4Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep4Int(pub u32);
    impl Doep4Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Setup Phase Done."]
        #[must_use]
        #[inline(always)]
        pub const fn setup(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Setup Phase Done."]
        #[inline(always)]
        pub const fn set_setup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[must_use]
        #[inline(always)]
        pub const fn outtknepdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[inline(always)]
        pub const fn set_outtknepdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[must_use]
        #[inline(always)]
        pub const fn back2backsetup(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[inline(always)]
        pub const fn set_back2backsetup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Doep4Int {
        #[inline(always)]
        fn default() -> Doep4Int {
            Doep4Int(0)
        }
    }
    impl core::fmt::Debug for Doep4Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep4Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("setup", &self.setup())
                .field("outtknepdis", &self.outtknepdis())
                .field("back2backsetup", &self.back2backsetup())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep4Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep4Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, setup: {=bool:?}, outtknepdis: {=bool:?}, back2backsetup: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.setup(),
                self.outtknepdis(),
                self.back2backsetup(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep4Tsiz(pub u32);
    impl Doep4Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdpidsupcnt(&self) -> super::vals::Doep4TsizRxdpidsupcnt {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Doep4TsizRxdpidsupcnt::from_bits(val as u8)
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[inline(always)]
        pub const fn set_rxdpidsupcnt(&mut self, val: super::vals::Doep4TsizRxdpidsupcnt) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Doep4Tsiz {
        #[inline(always)]
        fn default() -> Doep4Tsiz {
            Doep4Tsiz(0)
        }
    }
    impl core::fmt::Debug for Doep4Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep4Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("rxdpidsupcnt", &self.rxdpidsupcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep4Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep4Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, rxdpidsupcnt: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.rxdpidsupcnt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep5Ctl(pub u32);
    impl Doep5Ctl {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USB Active Endpoint."]
        #[must_use]
        #[inline(always)]
        pub const fn usbactep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USB Active Endpoint."]
        #[inline(always)]
        pub const fn set_usbactep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn dpideof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Data PID / Even-odd Frame."]
        #[inline(always)]
        pub const fn set_dpideof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAK Status."]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Status."]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Doep5CtlEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Doep5CtlEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Doep5CtlEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Snoop Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn snp(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Snoop Mode."]
        #[inline(always)]
        pub const fn set_snp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "STALL Handshake."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Handshake."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Clear NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear NAK."]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Set NAK."]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Set NAK."]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd0pidef(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA0 PID / Even Frame."]
        #[inline(always)]
        pub const fn set_setd0pidef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn setd1pidof(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Set DATA1 PID / Odd Frame."]
        #[inline(always)]
        pub const fn set_setd1pidof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Endpoint Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disable."]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Endpoint Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Enable."]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Doep5Ctl {
        #[inline(always)]
        fn default() -> Doep5Ctl {
            Doep5Ctl(0)
        }
    }
    impl core::fmt::Debug for Doep5Ctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep5Ctl")
                .field("mps", &self.mps())
                .field("usbactep", &self.usbactep())
                .field("dpideof", &self.dpideof())
                .field("naksts", &self.naksts())
                .field("eptype", &self.eptype())
                .field("snp", &self.snp())
                .field("stall", &self.stall())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("setd0pidef", &self.setd0pidef())
                .field("setd1pidof", &self.setd1pidof())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep5Ctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep5Ctl {{ mps: {=u16:?}, usbactep: {=bool:?}, dpideof: {=bool:?}, naksts: {=bool:?}, eptype: {:?}, snp: {=bool:?}, stall: {=bool:?}, cnak: {=bool:?}, snak: {=bool:?}, setd0pidef: {=bool:?}, setd1pidof: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mps(),
                self.usbactep(),
                self.dpideof(),
                self.naksts(),
                self.eptype(),
                self.snp(),
                self.stall(),
                self.cnak(),
                self.snak(),
                self.setd0pidef(),
                self.setd1pidof(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep5Dmaaddr(pub u32);
    impl Doep5Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Doep5Dmaaddr {
        #[inline(always)]
        fn default() -> Doep5Dmaaddr {
            Doep5Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Doep5Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep5Dmaaddr")
                .field("dmaaddr", &self.dmaaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep5Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Doep5Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep5Int(pub u32);
    impl Doep5Int {
        #[doc = "Transfer Completed Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbld(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt."]
        #[inline(always)]
        pub const fn set_epdisbld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Setup Phase Done."]
        #[must_use]
        #[inline(always)]
        pub const fn setup(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Setup Phase Done."]
        #[inline(always)]
        pub const fn set_setup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[must_use]
        #[inline(always)]
        pub const fn outtknepdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Token Received When Endpoint Disabled."]
        #[inline(always)]
        pub const fn set_outtknepdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[must_use]
        #[inline(always)]
        pub const fn back2backsetup(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Back-to-Back SETUP Packets Received."]
        #[inline(always)]
        pub const fn set_back2backsetup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Packet Drop Status."]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet Drop Status."]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bbleerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nakintrpt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Interrupt."]
        #[inline(always)]
        pub const fn set_nakintrpt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Doep5Int {
        #[inline(always)]
        fn default() -> Doep5Int {
            Doep5Int(0)
        }
    }
    impl core::fmt::Debug for Doep5Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep5Int")
                .field("xfercompl", &self.xfercompl())
                .field("epdisbld", &self.epdisbld())
                .field("ahberr", &self.ahberr())
                .field("setup", &self.setup())
                .field("outtknepdis", &self.outtknepdis())
                .field("back2backsetup", &self.back2backsetup())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("bbleerr", &self.bbleerr())
                .field("nakintrpt", &self.nakintrpt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep5Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep5Int {{ xfercompl: {=bool:?}, epdisbld: {=bool:?}, ahberr: {=bool:?}, setup: {=bool:?}, outtknepdis: {=bool:?}, back2backsetup: {=bool:?}, pktdrpsts: {=bool:?}, bbleerr: {=bool:?}, nakintrpt: {=bool:?} }}",
                self.xfercompl(),
                self.epdisbld(),
                self.ahberr(),
                self.setup(),
                self.outtknepdis(),
                self.back2backsetup(),
                self.pktdrpsts(),
                self.bbleerr(),
                self.nakintrpt()
            )
        }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doep5Tsiz(pub u32);
    impl Doep5Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdpidsupcnt(&self) -> super::vals::Doep5TsizRxdpidsupcnt {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Doep5TsizRxdpidsupcnt::from_bits(val as u8)
        }
        #[doc = "Receive Data PID / SETUP Packet Count."]
        #[inline(always)]
        pub const fn set_rxdpidsupcnt(&mut self, val: super::vals::Doep5TsizRxdpidsupcnt) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Doep5Tsiz {
        #[inline(always)]
        fn default() -> Doep5Tsiz {
            Doep5Tsiz(0)
        }
    }
    impl core::fmt::Debug for Doep5Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doep5Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("rxdpidsupcnt", &self.rxdpidsupcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doep5Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doep5Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, rxdpidsupcnt: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.rxdpidsupcnt()
            )
        }
    }
    #[doc = "Device OUT Endpoint Common Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doepmsk(pub u32);
    impl Doepmsk {
        #[doc = "Transfer Completed Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Interrupt Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint Disabled Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn epdisbldmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Disabled Interrupt Mask."]
        #[inline(always)]
        pub const fn set_epdisbldmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "SETUP Phase Done Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn setupmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "SETUP Phase Done Mask."]
        #[inline(always)]
        pub const fn set_setupmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OUT Token Received when Endpoint Disabled Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn outtknepdismsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Token Received when Endpoint Disabled Mask."]
        #[inline(always)]
        pub const fn set_outtknepdismsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Back-to-Back SETUP Packets Received Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn back2backsetup(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Back-to-Back SETUP Packets Received Mask."]
        #[inline(always)]
        pub const fn set_back2backsetup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "OUT Packet Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn outpkterrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Packet Error Mask."]
        #[inline(always)]
        pub const fn set_outpkterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Babble Error interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bbleerrmsk(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error interrupt Mask."]
        #[inline(always)]
        pub const fn set_bbleerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Doepmsk {
        #[inline(always)]
        fn default() -> Doepmsk {
            Doepmsk(0)
        }
    }
    impl core::fmt::Debug for Doepmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doepmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("epdisbldmsk", &self.epdisbldmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("setupmsk", &self.setupmsk())
                .field("outtknepdismsk", &self.outtknepdismsk())
                .field("back2backsetup", &self.back2backsetup())
                .field("outpkterrmsk", &self.outpkterrmsk())
                .field("bbleerrmsk", &self.bbleerrmsk())
                .field("nakmsk", &self.nakmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doepmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doepmsk {{ xfercomplmsk: {=bool:?}, epdisbldmsk: {=bool:?}, ahberrmsk: {=bool:?}, setupmsk: {=bool:?}, outtknepdismsk: {=bool:?}, back2backsetup: {=bool:?}, outpkterrmsk: {=bool:?}, bbleerrmsk: {=bool:?}, nakmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.epdisbldmsk(),
                self.ahberrmsk(),
                self.setupmsk(),
                self.outtknepdismsk(),
                self.back2backsetup(),
                self.outpkterrmsk(),
                self.bbleerrmsk(),
                self.nakmsk()
            )
        }
    }
    #[doc = "Device Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dsts(pub u32);
    impl Dsts {
        #[doc = "Suspend Status."]
        #[must_use]
        #[inline(always)]
        pub const fn suspsts(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Suspend Status."]
        #[inline(always)]
        pub const fn set_suspsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Enumerated Speed."]
        #[must_use]
        #[inline(always)]
        pub const fn enumspd(&self) -> super::vals::Enumspd {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Enumspd::from_bits(val as u8)
        }
        #[doc = "Enumerated Speed."]
        #[inline(always)]
        pub const fn set_enumspd(&mut self, val: super::vals::Enumspd) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "Erratic Error."]
        #[must_use]
        #[inline(always)]
        pub const fn errticerr(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Erratic Error."]
        #[inline(always)]
        pub const fn set_errticerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Frame Number of the Received SOF."]
        #[must_use]
        #[inline(always)]
        pub const fn soffn(&self) -> u16 {
            let val = (self.0 >> 8usize) & 0x3fff;
            val as u16
        }
        #[doc = "Frame Number of the Received SOF."]
        #[inline(always)]
        pub const fn set_soffn(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 8usize)) | (((val as u32) & 0x3fff) << 8usize);
        }
    }
    impl Default for Dsts {
        #[inline(always)]
        fn default() -> Dsts {
            Dsts(0)
        }
    }
    impl core::fmt::Debug for Dsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dsts")
                .field("suspsts", &self.suspsts())
                .field("enumspd", &self.enumspd())
                .field("errticerr", &self.errticerr())
                .field("soffn", &self.soffn())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dsts {{ suspsts: {=bool:?}, enumspd: {:?}, errticerr: {=bool:?}, soffn: {=u16:?} }}",
                self.suspsts(),
                self.enumspd(),
                self.errticerr(),
                self.soffn()
            )
        }
    }
    #[doc = "Device VBUS Discharge Time Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dvbusdis(pub u32);
    impl Dvbusdis {
        #[doc = "Device VBUS Discharge Time."]
        #[must_use]
        #[inline(always)]
        pub const fn dvbusdis(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Device VBUS Discharge Time."]
        #[inline(always)]
        pub const fn set_dvbusdis(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Dvbusdis {
        #[inline(always)]
        fn default() -> Dvbusdis {
            Dvbusdis(0)
        }
    }
    impl core::fmt::Debug for Dvbusdis {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dvbusdis").field("dvbusdis", &self.dvbusdis()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dvbusdis {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dvbusdis {{ dvbusdis: {=u16:?} }}", self.dvbusdis())
        }
    }
    #[doc = "Device VBUS Pulsing Time Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dvbuspulse(pub u32);
    impl Dvbuspulse {
        #[doc = "Device VBUS Pulsing Time."]
        #[must_use]
        #[inline(always)]
        pub const fn dvbuspulse(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Device VBUS Pulsing Time."]
        #[inline(always)]
        pub const fn set_dvbuspulse(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Dvbuspulse {
        #[inline(always)]
        fn default() -> Dvbuspulse {
            Dvbuspulse(0)
        }
    }
    impl core::fmt::Debug for Dvbuspulse {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dvbuspulse")
                .field("dvbuspulse", &self.dvbuspulse())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dvbuspulse {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dvbuspulse {{ dvbuspulse: {=u16:?} }}", self.dvbuspulse())
        }
    }
    #[doc = "AHB Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gahbcfg(pub u32);
    impl Gahbcfg {
        #[doc = "Global Interrupt Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn glblintrmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Global Interrupt Mask host and device."]
        #[inline(always)]
        pub const fn set_glblintrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Burst Length/Type host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn hbstlen(&self) -> super::vals::Hbstlen {
            let val = (self.0 >> 1usize) & 0x0f;
            super::vals::Hbstlen::from_bits(val as u8)
        }
        #[doc = "Burst Length/Type host and device."]
        #[inline(always)]
        pub const fn set_hbstlen(&mut self, val: super::vals::Hbstlen) {
            self.0 = (self.0 & !(0x0f << 1usize)) | (((val.to_bits() as u32) & 0x0f) << 1usize);
        }
        #[doc = "DMA Enable host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaen(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Enable host and device."]
        #[inline(always)]
        pub const fn set_dmaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Non-Periodic TxFIFO Empty Level host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn nptxfemplvl(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Non-Periodic TxFIFO Empty Level host and device."]
        #[inline(always)]
        pub const fn set_nptxfemplvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Periodic TxFIFO Empty Level host only."]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfemplvl(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Periodic TxFIFO Empty Level host only."]
        #[inline(always)]
        pub const fn set_ptxfemplvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Remote Memory Support."]
        #[must_use]
        #[inline(always)]
        pub const fn remmemsupp(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Remote Memory Support."]
        #[inline(always)]
        pub const fn set_remmemsupp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Notify All DMA Writes."]
        #[must_use]
        #[inline(always)]
        pub const fn notialldmawrit(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Notify All DMA Writes."]
        #[inline(always)]
        pub const fn set_notialldmawrit(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Gahbcfg {
        #[inline(always)]
        fn default() -> Gahbcfg {
            Gahbcfg(0)
        }
    }
    impl core::fmt::Debug for Gahbcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gahbcfg")
                .field("glblintrmsk", &self.glblintrmsk())
                .field("hbstlen", &self.hbstlen())
                .field("dmaen", &self.dmaen())
                .field("nptxfemplvl", &self.nptxfemplvl())
                .field("ptxfemplvl", &self.ptxfemplvl())
                .field("remmemsupp", &self.remmemsupp())
                .field("notialldmawrit", &self.notialldmawrit())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gahbcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gahbcfg {{ glblintrmsk: {=bool:?}, hbstlen: {:?}, dmaen: {=bool:?}, nptxfemplvl: {=bool:?}, ptxfemplvl: {=bool:?}, remmemsupp: {=bool:?}, notialldmawrit: {=bool:?} }}",
                self.glblintrmsk(),
                self.hbstlen(),
                self.dmaen(),
                self.nptxfemplvl(),
                self.ptxfemplvl(),
                self.remmemsupp(),
                self.notialldmawrit()
            )
        }
    }
    #[doc = "Global DFIFO Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gdfifocfg(pub u32);
    impl Gdfifocfg {
        #[doc = "DFIFO Config."]
        #[must_use]
        #[inline(always)]
        pub const fn gdfifocfg(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "DFIFO Config."]
        #[inline(always)]
        pub const fn set_gdfifocfg(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Endpoint Info Base Address."]
        #[must_use]
        #[inline(always)]
        pub const fn epinfobaseaddr(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Endpoint Info Base Address."]
        #[inline(always)]
        pub const fn set_epinfobaseaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Gdfifocfg {
        #[inline(always)]
        fn default() -> Gdfifocfg {
            Gdfifocfg(0)
        }
    }
    impl core::fmt::Debug for Gdfifocfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gdfifocfg")
                .field("gdfifocfg", &self.gdfifocfg())
                .field("epinfobaseaddr", &self.epinfobaseaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gdfifocfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gdfifocfg {{ gdfifocfg: {=u16:?}, epinfobaseaddr: {=u16:?} }}",
                self.gdfifocfg(),
                self.epinfobaseaddr()
            )
        }
    }
    #[doc = "Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gintmsk(pub u32);
    impl Gintmsk {
        #[doc = "Mode Mismatch Interrupt Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn modemismsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Mode Mismatch Interrupt Mask host and device."]
        #[inline(always)]
        pub const fn set_modemismsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "OTG Interrupt Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn otgintmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "OTG Interrupt Mask host and device."]
        #[inline(always)]
        pub const fn set_otgintmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Start of Frame Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn sofmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Start of Frame Mask host and device."]
        #[inline(always)]
        pub const fn set_sofmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Receive FIFO Non-Empty Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn rxflvlmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Receive FIFO Non-Empty Mask host and device."]
        #[inline(always)]
        pub const fn set_rxflvlmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Non-Periodic TxFIFO Empty Mask host only."]
        #[must_use]
        #[inline(always)]
        pub const fn nptxfempmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Non-Periodic TxFIFO Empty Mask host only."]
        #[inline(always)]
        pub const fn set_nptxfempmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Global Non-periodic IN NAK Effective Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn ginnakeffmsk(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Global Non-periodic IN NAK Effective Mask device only."]
        #[inline(always)]
        pub const fn set_ginnakeffmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Global OUT NAK Effective Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn goutnakeffmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Global OUT NAK Effective Mask device only."]
        #[inline(always)]
        pub const fn set_goutnakeffmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Early Suspend Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn erlysuspmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Early Suspend Mask device only."]
        #[inline(always)]
        pub const fn set_erlysuspmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "USB Suspend Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn usbsuspmsk(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "USB Suspend Mask device only."]
        #[inline(always)]
        pub const fn set_usbsuspmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "USB Reset Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn usbrstmsk(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "USB Reset Mask device only."]
        #[inline(always)]
        pub const fn set_usbrstmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enumeration Done Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn enumdonemsk(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Enumeration Done Mask device only."]
        #[inline(always)]
        pub const fn set_enumdonemsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Isochronous OUT Packet Dropped Interrupt Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn isooutdropmsk(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Isochronous OUT Packet Dropped Interrupt Mask device only."]
        #[inline(always)]
        pub const fn set_isooutdropmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "End of Periodic Frame Interrupt Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn eopfmsk(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "End of Periodic Frame Interrupt Mask device only."]
        #[inline(always)]
        pub const fn set_eopfmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "IN Endpoints Interrupt Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn iepintmsk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoints Interrupt Mask device only."]
        #[inline(always)]
        pub const fn set_iepintmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "OUT Endpoints Interrupt Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn oepintmsk(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoints Interrupt Mask device only."]
        #[inline(always)]
        pub const fn set_oepintmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Incomplete Isochronous IN Transfer Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn incompisoinmsk(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Incomplete Isochronous IN Transfer Mask device only."]
        #[inline(always)]
        pub const fn set_incompisoinmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Incomplete Periodic Transfer Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn incomplpmsk(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Incomplete Periodic Transfer Mask host and device."]
        #[inline(always)]
        pub const fn set_incomplpmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Data Fetch Suspended Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn fetsuspmsk(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Data Fetch Suspended Mask device only."]
        #[inline(always)]
        pub const fn set_fetsuspmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Reset detected Interrupt Mask device only."]
        #[must_use]
        #[inline(always)]
        pub const fn resetdetmsk(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Reset detected Interrupt Mask device only."]
        #[inline(always)]
        pub const fn set_resetdetmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Host Port Interrupt Mask host only."]
        #[must_use]
        #[inline(always)]
        pub const fn prtintmsk(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Host Port Interrupt Mask host only."]
        #[inline(always)]
        pub const fn set_prtintmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Host Channels Interrupt Mask host only."]
        #[must_use]
        #[inline(always)]
        pub const fn hchintmsk(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Host Channels Interrupt Mask host only."]
        #[inline(always)]
        pub const fn set_hchintmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Periodic TxFIFO Empty Mask host only."]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfempmsk(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Periodic TxFIFO Empty Mask host only."]
        #[inline(always)]
        pub const fn set_ptxfempmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Connector ID Status Change Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn conidstschngmsk(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Connector ID Status Change Mask host and device."]
        #[inline(always)]
        pub const fn set_conidstschngmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Disconnect Detected Interrupt Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn disconnintmsk(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Disconnect Detected Interrupt Mask host and device."]
        #[inline(always)]
        pub const fn set_disconnintmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Session Request/New Session Detected Interrupt Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn sessreqintmsk(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Session Request/New Session Detected Interrupt Mask host and device."]
        #[inline(always)]
        pub const fn set_sessreqintmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Resume/Remote Wakeup Detected Interrupt Mask host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupintmsk(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Resume/Remote Wakeup Detected Interrupt Mask host and device."]
        #[inline(always)]
        pub const fn set_wkupintmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Gintmsk {
        #[inline(always)]
        fn default() -> Gintmsk {
            Gintmsk(0)
        }
    }
    impl core::fmt::Debug for Gintmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gintmsk")
                .field("modemismsk", &self.modemismsk())
                .field("otgintmsk", &self.otgintmsk())
                .field("sofmsk", &self.sofmsk())
                .field("rxflvlmsk", &self.rxflvlmsk())
                .field("nptxfempmsk", &self.nptxfempmsk())
                .field("ginnakeffmsk", &self.ginnakeffmsk())
                .field("goutnakeffmsk", &self.goutnakeffmsk())
                .field("erlysuspmsk", &self.erlysuspmsk())
                .field("usbsuspmsk", &self.usbsuspmsk())
                .field("usbrstmsk", &self.usbrstmsk())
                .field("enumdonemsk", &self.enumdonemsk())
                .field("isooutdropmsk", &self.isooutdropmsk())
                .field("eopfmsk", &self.eopfmsk())
                .field("iepintmsk", &self.iepintmsk())
                .field("oepintmsk", &self.oepintmsk())
                .field("incompisoinmsk", &self.incompisoinmsk())
                .field("incomplpmsk", &self.incomplpmsk())
                .field("fetsuspmsk", &self.fetsuspmsk())
                .field("resetdetmsk", &self.resetdetmsk())
                .field("prtintmsk", &self.prtintmsk())
                .field("hchintmsk", &self.hchintmsk())
                .field("ptxfempmsk", &self.ptxfempmsk())
                .field("conidstschngmsk", &self.conidstschngmsk())
                .field("disconnintmsk", &self.disconnintmsk())
                .field("sessreqintmsk", &self.sessreqintmsk())
                .field("wkupintmsk", &self.wkupintmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gintmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gintmsk {{ modemismsk: {=bool:?}, otgintmsk: {=bool:?}, sofmsk: {=bool:?}, rxflvlmsk: {=bool:?}, nptxfempmsk: {=bool:?}, ginnakeffmsk: {=bool:?}, goutnakeffmsk: {=bool:?}, erlysuspmsk: {=bool:?}, usbsuspmsk: {=bool:?}, usbrstmsk: {=bool:?}, enumdonemsk: {=bool:?}, isooutdropmsk: {=bool:?}, eopfmsk: {=bool:?}, iepintmsk: {=bool:?}, oepintmsk: {=bool:?}, incompisoinmsk: {=bool:?}, incomplpmsk: {=bool:?}, fetsuspmsk: {=bool:?}, resetdetmsk: {=bool:?}, prtintmsk: {=bool:?}, hchintmsk: {=bool:?}, ptxfempmsk: {=bool:?}, conidstschngmsk: {=bool:?}, disconnintmsk: {=bool:?}, sessreqintmsk: {=bool:?}, wkupintmsk: {=bool:?} }}",
                self.modemismsk(),
                self.otgintmsk(),
                self.sofmsk(),
                self.rxflvlmsk(),
                self.nptxfempmsk(),
                self.ginnakeffmsk(),
                self.goutnakeffmsk(),
                self.erlysuspmsk(),
                self.usbsuspmsk(),
                self.usbrstmsk(),
                self.enumdonemsk(),
                self.isooutdropmsk(),
                self.eopfmsk(),
                self.iepintmsk(),
                self.oepintmsk(),
                self.incompisoinmsk(),
                self.incomplpmsk(),
                self.fetsuspmsk(),
                self.resetdetmsk(),
                self.prtintmsk(),
                self.hchintmsk(),
                self.ptxfempmsk(),
                self.conidstschngmsk(),
                self.disconnintmsk(),
                self.sessreqintmsk(),
                self.wkupintmsk()
            )
        }
    }
    #[doc = "Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gintsts(pub u32);
    impl Gintsts {
        #[doc = "Current Mode of Operation host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn curmod(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Current Mode of Operation host and device."]
        #[inline(always)]
        pub const fn set_curmod(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Mode Mismatch Interrupt host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn modemis(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Mode Mismatch Interrupt host and device."]
        #[inline(always)]
        pub const fn set_modemis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "OTG Interrupt host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn otgint(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "OTG Interrupt host and device."]
        #[inline(always)]
        pub const fn set_otgint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Start of Frame host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn sof(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Start of Frame host and device."]
        #[inline(always)]
        pub const fn set_sof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "RxFIFO Non-Empty host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn rxflvl(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "RxFIFO Non-Empty host and device."]
        #[inline(always)]
        pub const fn set_rxflvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Non-Periodic TxFIFO Empty host only."]
        #[must_use]
        #[inline(always)]
        pub const fn nptxfemp(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Non-Periodic TxFIFO Empty host only."]
        #[inline(always)]
        pub const fn set_nptxfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Global IN Non-periodic NAK Effective device only."]
        #[must_use]
        #[inline(always)]
        pub const fn ginnakeff(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Global IN Non-periodic NAK Effective device only."]
        #[inline(always)]
        pub const fn set_ginnakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Global OUT NAK Effective device only."]
        #[must_use]
        #[inline(always)]
        pub const fn goutnakeff(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Global OUT NAK Effective device only."]
        #[inline(always)]
        pub const fn set_goutnakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Early Suspend device only."]
        #[must_use]
        #[inline(always)]
        pub const fn erlysusp(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Early Suspend device only."]
        #[inline(always)]
        pub const fn set_erlysusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "USB Suspend device only."]
        #[must_use]
        #[inline(always)]
        pub const fn usbsusp(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "USB Suspend device only."]
        #[inline(always)]
        pub const fn set_usbsusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "USB Reset device only."]
        #[must_use]
        #[inline(always)]
        pub const fn usbrst(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "USB Reset device only."]
        #[inline(always)]
        pub const fn set_usbrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enumeration Done device only."]
        #[must_use]
        #[inline(always)]
        pub const fn enumdone(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Enumeration Done device only."]
        #[inline(always)]
        pub const fn set_enumdone(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Isochronous OUT Packet Dropped Interrupt device only."]
        #[must_use]
        #[inline(always)]
        pub const fn isooutdrop(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Isochronous OUT Packet Dropped Interrupt device only."]
        #[inline(always)]
        pub const fn set_isooutdrop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "End of Periodic Frame Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn eopf(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "End of Periodic Frame Interrupt."]
        #[inline(always)]
        pub const fn set_eopf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "IN Endpoints Interrupt device only."]
        #[must_use]
        #[inline(always)]
        pub const fn iepint(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "IN Endpoints Interrupt device only."]
        #[inline(always)]
        pub const fn set_iepint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "OUT Endpoints Interrupt device only."]
        #[must_use]
        #[inline(always)]
        pub const fn oepint(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "OUT Endpoints Interrupt device only."]
        #[inline(always)]
        pub const fn set_oepint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Incomplete Isochronous IN Transfer device only."]
        #[must_use]
        #[inline(always)]
        pub const fn incompisoin(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Incomplete Isochronous IN Transfer device only."]
        #[inline(always)]
        pub const fn set_incompisoin(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Incomplete Periodic Transfer host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn incomplp(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Incomplete Periodic Transfer host and device."]
        #[inline(always)]
        pub const fn set_incomplp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Data Fetch Suspended device only."]
        #[must_use]
        #[inline(always)]
        pub const fn fetsusp(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Data Fetch Suspended device only."]
        #[inline(always)]
        pub const fn set_fetsusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Reset detected Interrupt device only."]
        #[must_use]
        #[inline(always)]
        pub const fn resetdet(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Reset detected Interrupt device only."]
        #[inline(always)]
        pub const fn set_resetdet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Host Port Interrupt host only."]
        #[must_use]
        #[inline(always)]
        pub const fn prtint(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Host Port Interrupt host only."]
        #[inline(always)]
        pub const fn set_prtint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Host Channels Interrupt host only."]
        #[must_use]
        #[inline(always)]
        pub const fn hchint(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Host Channels Interrupt host only."]
        #[inline(always)]
        pub const fn set_hchint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Periodic TxFIFO Empty host only."]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfemp(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Periodic TxFIFO Empty host only."]
        #[inline(always)]
        pub const fn set_ptxfemp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Connector ID Status Change host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn conidstschng(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Connector ID Status Change host and device."]
        #[inline(always)]
        pub const fn set_conidstschng(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Disconnect Detected Interrupt host only."]
        #[must_use]
        #[inline(always)]
        pub const fn disconnint(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Disconnect Detected Interrupt host only."]
        #[inline(always)]
        pub const fn set_disconnint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Session Request/New Session Detected Interrupt host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn sessreqint(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Session Request/New Session Detected Interrupt host and device."]
        #[inline(always)]
        pub const fn set_sessreqint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Resume/Remote Wakeup Detected Interrupt host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupint(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Resume/Remote Wakeup Detected Interrupt host and device."]
        #[inline(always)]
        pub const fn set_wkupint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Gintsts {
        #[inline(always)]
        fn default() -> Gintsts {
            Gintsts(0)
        }
    }
    impl core::fmt::Debug for Gintsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gintsts")
                .field("curmod", &self.curmod())
                .field("modemis", &self.modemis())
                .field("otgint", &self.otgint())
                .field("sof", &self.sof())
                .field("rxflvl", &self.rxflvl())
                .field("nptxfemp", &self.nptxfemp())
                .field("ginnakeff", &self.ginnakeff())
                .field("goutnakeff", &self.goutnakeff())
                .field("erlysusp", &self.erlysusp())
                .field("usbsusp", &self.usbsusp())
                .field("usbrst", &self.usbrst())
                .field("enumdone", &self.enumdone())
                .field("isooutdrop", &self.isooutdrop())
                .field("eopf", &self.eopf())
                .field("iepint", &self.iepint())
                .field("oepint", &self.oepint())
                .field("incompisoin", &self.incompisoin())
                .field("incomplp", &self.incomplp())
                .field("fetsusp", &self.fetsusp())
                .field("resetdet", &self.resetdet())
                .field("prtint", &self.prtint())
                .field("hchint", &self.hchint())
                .field("ptxfemp", &self.ptxfemp())
                .field("conidstschng", &self.conidstschng())
                .field("disconnint", &self.disconnint())
                .field("sessreqint", &self.sessreqint())
                .field("wkupint", &self.wkupint())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gintsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gintsts {{ curmod: {=bool:?}, modemis: {=bool:?}, otgint: {=bool:?}, sof: {=bool:?}, rxflvl: {=bool:?}, nptxfemp: {=bool:?}, ginnakeff: {=bool:?}, goutnakeff: {=bool:?}, erlysusp: {=bool:?}, usbsusp: {=bool:?}, usbrst: {=bool:?}, enumdone: {=bool:?}, isooutdrop: {=bool:?}, eopf: {=bool:?}, iepint: {=bool:?}, oepint: {=bool:?}, incompisoin: {=bool:?}, incomplp: {=bool:?}, fetsusp: {=bool:?}, resetdet: {=bool:?}, prtint: {=bool:?}, hchint: {=bool:?}, ptxfemp: {=bool:?}, conidstschng: {=bool:?}, disconnint: {=bool:?}, sessreqint: {=bool:?}, wkupint: {=bool:?} }}",
                self.curmod(),
                self.modemis(),
                self.otgint(),
                self.sof(),
                self.rxflvl(),
                self.nptxfemp(),
                self.ginnakeff(),
                self.goutnakeff(),
                self.erlysusp(),
                self.usbsusp(),
                self.usbrst(),
                self.enumdone(),
                self.isooutdrop(),
                self.eopf(),
                self.iepint(),
                self.oepint(),
                self.incompisoin(),
                self.incomplp(),
                self.fetsusp(),
                self.resetdet(),
                self.prtint(),
                self.hchint(),
                self.ptxfemp(),
                self.conidstschng(),
                self.disconnint(),
                self.sessreqint(),
                self.wkupint()
            )
        }
    }
    #[doc = "Non-periodic Transmit FIFO Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gnptxfsiz(pub u32);
    impl Gnptxfsiz {
        #[doc = "Non-periodic Transmit RAM Start Address host only."]
        #[must_use]
        #[inline(always)]
        pub const fn nptxfstaddr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Non-periodic Transmit RAM Start Address host only."]
        #[inline(always)]
        pub const fn set_nptxfstaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Non-periodic TxFIFO Depth host only / IN Endpoint TxFIFO 0 Depth device only."]
        #[must_use]
        #[inline(always)]
        pub const fn nptxfineptxf0dep(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Non-periodic TxFIFO Depth host only / IN Endpoint TxFIFO 0 Depth device only."]
        #[inline(always)]
        pub const fn set_nptxfineptxf0dep(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Gnptxfsiz {
        #[inline(always)]
        fn default() -> Gnptxfsiz {
            Gnptxfsiz(0)
        }
    }
    impl core::fmt::Debug for Gnptxfsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gnptxfsiz")
                .field("nptxfstaddr", &self.nptxfstaddr())
                .field("nptxfineptxf0dep", &self.nptxfineptxf0dep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gnptxfsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gnptxfsiz {{ nptxfstaddr: {=u16:?}, nptxfineptxf0dep: {=u16:?} }}",
                self.nptxfstaddr(),
                self.nptxfineptxf0dep()
            )
        }
    }
    #[doc = "Non-periodic Transmit FIFO/Queue Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gnptxsts(pub u32);
    impl Gnptxsts {
        #[doc = "Non-periodic TxFIFO Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn nptxfspcavail(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Non-periodic TxFIFO Space Available."]
        #[inline(always)]
        pub const fn set_nptxfspcavail(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Non-periodic Transmit Request Queue Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn nptxqspcavail(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Non-periodic Transmit Request Queue Space Available."]
        #[inline(always)]
        pub const fn set_nptxqspcavail(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Top of the Non-periodic Transmit Request Queue."]
        #[must_use]
        #[inline(always)]
        pub const fn nptxqtop(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x7f;
            val as u8
        }
        #[doc = "Top of the Non-periodic Transmit Request Queue."]
        #[inline(always)]
        pub const fn set_nptxqtop(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 24usize)) | (((val as u32) & 0x7f) << 24usize);
        }
    }
    impl Default for Gnptxsts {
        #[inline(always)]
        fn default() -> Gnptxsts {
            Gnptxsts(0)
        }
    }
    impl core::fmt::Debug for Gnptxsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gnptxsts")
                .field("nptxfspcavail", &self.nptxfspcavail())
                .field("nptxqspcavail", &self.nptxqspcavail())
                .field("nptxqtop", &self.nptxqtop())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gnptxsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gnptxsts {{ nptxfspcavail: {=u16:?}, nptxqspcavail: {=u8:?}, nptxqtop: {=u8:?} }}",
                self.nptxfspcavail(),
                self.nptxqspcavail(),
                self.nptxqtop()
            )
        }
    }
    #[doc = "OTG Control and Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gotgctl(pub u32);
    impl Gotgctl {
        #[doc = "Session Request Success device only."]
        #[must_use]
        #[inline(always)]
        pub const fn sesreqscs(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Session Request Success device only."]
        #[inline(always)]
        pub const fn set_sesreqscs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Session Request device only."]
        #[must_use]
        #[inline(always)]
        pub const fn sesreq(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Session Request device only."]
        #[inline(always)]
        pub const fn set_sesreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "VBUS-Valid Override Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vbvalidoven(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "VBUS-Valid Override Enable."]
        #[inline(always)]
        pub const fn set_vbvalidoven(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "VBUS Valid Override Value."]
        #[must_use]
        #[inline(always)]
        pub const fn vbvalidovval(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "VBUS Valid Override Value."]
        #[inline(always)]
        pub const fn set_vbvalidovval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "BValid Override Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bvalidoven(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "BValid Override Enable."]
        #[inline(always)]
        pub const fn set_bvalidoven(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Bvalid Override Value."]
        #[must_use]
        #[inline(always)]
        pub const fn bvalidovval(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Bvalid Override Value."]
        #[inline(always)]
        pub const fn set_bvalidovval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "AValid Override Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn avalidoven(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "AValid Override Enable."]
        #[inline(always)]
        pub const fn set_avalidoven(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Avalid Override Value."]
        #[must_use]
        #[inline(always)]
        pub const fn avalidovval(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Avalid Override Value."]
        #[inline(always)]
        pub const fn set_avalidovval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Host Negotiation Success device only."]
        #[must_use]
        #[inline(always)]
        pub const fn hstnegscs(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Host Negotiation Success device only."]
        #[inline(always)]
        pub const fn set_hstnegscs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "HNP Request device only."]
        #[must_use]
        #[inline(always)]
        pub const fn hnpreq(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "HNP Request device only."]
        #[inline(always)]
        pub const fn set_hnpreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Host Set HNP Enable host only."]
        #[must_use]
        #[inline(always)]
        pub const fn hstsethnpen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Host Set HNP Enable host only."]
        #[inline(always)]
        pub const fn set_hstsethnpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Device HNP Enabled device only."]
        #[must_use]
        #[inline(always)]
        pub const fn devhnpen(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Device HNP Enabled device only."]
        #[inline(always)]
        pub const fn set_devhnpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Connector ID Status host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn conidsts(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Connector ID Status host and device."]
        #[inline(always)]
        pub const fn set_conidsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Long/Short Debounce Time host only."]
        #[must_use]
        #[inline(always)]
        pub const fn dbnctime(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Long/Short Debounce Time host only."]
        #[inline(always)]
        pub const fn set_dbnctime(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "A-Session Valid host only."]
        #[must_use]
        #[inline(always)]
        pub const fn asesvld(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "A-Session Valid host only."]
        #[inline(always)]
        pub const fn set_asesvld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "B-Session Valid device only."]
        #[must_use]
        #[inline(always)]
        pub const fn bsesvld(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "B-Session Valid device only."]
        #[inline(always)]
        pub const fn set_bsesvld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "OTG Version."]
        #[must_use]
        #[inline(always)]
        pub const fn otgver(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "OTG Version."]
        #[inline(always)]
        pub const fn set_otgver(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
    }
    impl Default for Gotgctl {
        #[inline(always)]
        fn default() -> Gotgctl {
            Gotgctl(0)
        }
    }
    impl core::fmt::Debug for Gotgctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gotgctl")
                .field("sesreqscs", &self.sesreqscs())
                .field("sesreq", &self.sesreq())
                .field("vbvalidoven", &self.vbvalidoven())
                .field("vbvalidovval", &self.vbvalidovval())
                .field("bvalidoven", &self.bvalidoven())
                .field("bvalidovval", &self.bvalidovval())
                .field("avalidoven", &self.avalidoven())
                .field("avalidovval", &self.avalidovval())
                .field("hstnegscs", &self.hstnegscs())
                .field("hnpreq", &self.hnpreq())
                .field("hstsethnpen", &self.hstsethnpen())
                .field("devhnpen", &self.devhnpen())
                .field("conidsts", &self.conidsts())
                .field("dbnctime", &self.dbnctime())
                .field("asesvld", &self.asesvld())
                .field("bsesvld", &self.bsesvld())
                .field("otgver", &self.otgver())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gotgctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gotgctl {{ sesreqscs: {=bool:?}, sesreq: {=bool:?}, vbvalidoven: {=bool:?}, vbvalidovval: {=bool:?}, bvalidoven: {=bool:?}, bvalidovval: {=bool:?}, avalidoven: {=bool:?}, avalidovval: {=bool:?}, hstnegscs: {=bool:?}, hnpreq: {=bool:?}, hstsethnpen: {=bool:?}, devhnpen: {=bool:?}, conidsts: {=bool:?}, dbnctime: {=bool:?}, asesvld: {=bool:?}, bsesvld: {=bool:?}, otgver: {=bool:?} }}",
                self.sesreqscs(),
                self.sesreq(),
                self.vbvalidoven(),
                self.vbvalidovval(),
                self.bvalidoven(),
                self.bvalidovval(),
                self.avalidoven(),
                self.avalidovval(),
                self.hstnegscs(),
                self.hnpreq(),
                self.hstsethnpen(),
                self.devhnpen(),
                self.conidsts(),
                self.dbnctime(),
                self.asesvld(),
                self.bsesvld(),
                self.otgver()
            )
        }
    }
    #[doc = "OTG Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gotgint(pub u32);
    impl Gotgint {
        #[doc = "Session End Detected host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn sesenddet(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Session End Detected host and device."]
        #[inline(always)]
        pub const fn set_sesenddet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Session Request Success Status Change host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn sesreqsucstschng(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Session Request Success Status Change host and device."]
        #[inline(always)]
        pub const fn set_sesreqsucstschng(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Host Negotiation Success Status Change host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn hstnegsucstschng(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Host Negotiation Success Status Change host and device."]
        #[inline(always)]
        pub const fn set_hstnegsucstschng(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Host Negotiation Detected host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn hstnegdet(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Host Negotiation Detected host and device."]
        #[inline(always)]
        pub const fn set_hstnegdet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "A-Device Timeout Change host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn adevtoutchg(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "A-Device Timeout Change host and device."]
        #[inline(always)]
        pub const fn set_adevtoutchg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Debounce Done host only."]
        #[must_use]
        #[inline(always)]
        pub const fn dbncedone(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Debounce Done host only."]
        #[inline(always)]
        pub const fn set_dbncedone(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Gotgint {
        #[inline(always)]
        fn default() -> Gotgint {
            Gotgint(0)
        }
    }
    impl core::fmt::Debug for Gotgint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gotgint")
                .field("sesenddet", &self.sesenddet())
                .field("sesreqsucstschng", &self.sesreqsucstschng())
                .field("hstnegsucstschng", &self.hstnegsucstschng())
                .field("hstnegdet", &self.hstnegdet())
                .field("adevtoutchg", &self.adevtoutchg())
                .field("dbncedone", &self.dbncedone())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gotgint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gotgint {{ sesenddet: {=bool:?}, sesreqsucstschng: {=bool:?}, hstnegsucstschng: {=bool:?}, hstnegdet: {=bool:?}, adevtoutchg: {=bool:?}, dbncedone: {=bool:?} }}",
                self.sesenddet(),
                self.sesreqsucstschng(),
                self.hstnegsucstschng(),
                self.hstnegdet(),
                self.adevtoutchg(),
                self.dbncedone()
            )
        }
    }
    #[doc = "Reset Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Grstctl(pub u32);
    impl Grstctl {
        #[doc = "Core Soft Reset host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn csftrst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Core Soft Reset host and device."]
        #[inline(always)]
        pub const fn set_csftrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Host Frame Counter Reset host only."]
        #[must_use]
        #[inline(always)]
        pub const fn frmcntrrst(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Host Frame Counter Reset host only."]
        #[inline(always)]
        pub const fn set_frmcntrrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "RxFIFO Flush host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfflsh(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "RxFIFO Flush host and device."]
        #[inline(always)]
        pub const fn set_rxfflsh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "TxFIFO Flush host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn txfflsh(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "TxFIFO Flush host and device."]
        #[inline(always)]
        pub const fn set_txfflsh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TxFIFO Number host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> super::vals::Txfnum {
            let val = (self.0 >> 6usize) & 0x1f;
            super::vals::Txfnum::from_bits(val as u8)
        }
        #[doc = "TxFIFO Number host and device."]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: super::vals::Txfnum) {
            self.0 = (self.0 & !(0x1f << 6usize)) | (((val.to_bits() as u32) & 0x1f) << 6usize);
        }
        #[doc = "DMA Request Signal host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn dmareq(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Request Signal host and device."]
        #[inline(always)]
        pub const fn set_dmareq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "AHB Master Idle host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn ahbidle(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Master Idle host and device."]
        #[inline(always)]
        pub const fn set_ahbidle(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Grstctl {
        #[inline(always)]
        fn default() -> Grstctl {
            Grstctl(0)
        }
    }
    impl core::fmt::Debug for Grstctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Grstctl")
                .field("csftrst", &self.csftrst())
                .field("frmcntrrst", &self.frmcntrrst())
                .field("rxfflsh", &self.rxfflsh())
                .field("txfflsh", &self.txfflsh())
                .field("txfnum", &self.txfnum())
                .field("dmareq", &self.dmareq())
                .field("ahbidle", &self.ahbidle())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Grstctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Grstctl {{ csftrst: {=bool:?}, frmcntrrst: {=bool:?}, rxfflsh: {=bool:?}, txfflsh: {=bool:?}, txfnum: {:?}, dmareq: {=bool:?}, ahbidle: {=bool:?} }}",
                self.csftrst(),
                self.frmcntrrst(),
                self.rxfflsh(),
                self.txfflsh(),
                self.txfnum(),
                self.dmareq(),
                self.ahbidle()
            )
        }
    }
    #[doc = "Receive FIFO Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Grxfsiz(pub u32);
    impl Grxfsiz {
        #[doc = "RxFIFO Depth."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfdep(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "RxFIFO Depth."]
        #[inline(always)]
        pub const fn set_rxfdep(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
    }
    impl Default for Grxfsiz {
        #[inline(always)]
        fn default() -> Grxfsiz {
            Grxfsiz(0)
        }
    }
    impl core::fmt::Debug for Grxfsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Grxfsiz").field("rxfdep", &self.rxfdep()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Grxfsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Grxfsiz {{ rxfdep: {=u16:?} }}", self.rxfdep())
        }
    }
    #[doc = "Receive Status Read and Pop Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Grxstsp(pub u32);
    impl Grxstsp {
        #[doc = "Channel Number host only / Endpoint Number device only."]
        #[must_use]
        #[inline(always)]
        pub const fn chepnum(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Channel Number host only / Endpoint Number device only."]
        #[inline(always)]
        pub const fn set_chepnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Byte Count (host or device)."]
        #[must_use]
        #[inline(always)]
        pub const fn bcnt(&self) -> u16 {
            let val = (self.0 >> 4usize) & 0x07ff;
            val as u16
        }
        #[doc = "Byte Count (host or device)."]
        #[inline(always)]
        pub const fn set_bcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 4usize)) | (((val as u32) & 0x07ff) << 4usize);
        }
        #[doc = "Data PID (host or device)."]
        #[must_use]
        #[inline(always)]
        pub const fn dpid(&self) -> super::vals::GrxstspDpid {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::GrxstspDpid::from_bits(val as u8)
        }
        #[doc = "Data PID (host or device)."]
        #[inline(always)]
        pub const fn set_dpid(&mut self, val: super::vals::GrxstspDpid) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Packet Status (host or device)."]
        #[must_use]
        #[inline(always)]
        pub const fn pktsts(&self) -> super::vals::GrxstspPktsts {
            let val = (self.0 >> 17usize) & 0x0f;
            super::vals::GrxstspPktsts::from_bits(val as u8)
        }
        #[doc = "Packet Status (host or device)."]
        #[inline(always)]
        pub const fn set_pktsts(&mut self, val: super::vals::GrxstspPktsts) {
            self.0 = (self.0 & !(0x0f << 17usize)) | (((val.to_bits() as u32) & 0x0f) << 17usize);
        }
        #[doc = "Frame Number device only."]
        #[must_use]
        #[inline(always)]
        pub const fn fn_(&self) -> u8 {
            let val = (self.0 >> 21usize) & 0x0f;
            val as u8
        }
        #[doc = "Frame Number device only."]
        #[inline(always)]
        pub const fn set_fn_(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 21usize)) | (((val as u32) & 0x0f) << 21usize);
        }
    }
    impl Default for Grxstsp {
        #[inline(always)]
        fn default() -> Grxstsp {
            Grxstsp(0)
        }
    }
    impl core::fmt::Debug for Grxstsp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Grxstsp")
                .field("chepnum", &self.chepnum())
                .field("bcnt", &self.bcnt())
                .field("dpid", &self.dpid())
                .field("pktsts", &self.pktsts())
                .field("fn_", &self.fn_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Grxstsp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Grxstsp {{ chepnum: {=u8:?}, bcnt: {=u16:?}, dpid: {:?}, pktsts: {:?}, fn_: {=u8:?} }}",
                self.chepnum(),
                self.bcnt(),
                self.dpid(),
                self.pktsts(),
                self.fn_()
            )
        }
    }
    #[doc = "Receive Status Debug Read Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Grxstsr(pub u32);
    impl Grxstsr {
        #[doc = "Channel Number host only / Endpoint Number device only."]
        #[must_use]
        #[inline(always)]
        pub const fn chepnum(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Channel Number host only / Endpoint Number device only."]
        #[inline(always)]
        pub const fn set_chepnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Byte Count (host or device)."]
        #[must_use]
        #[inline(always)]
        pub const fn bcnt(&self) -> u16 {
            let val = (self.0 >> 4usize) & 0x07ff;
            val as u16
        }
        #[doc = "Byte Count (host or device)."]
        #[inline(always)]
        pub const fn set_bcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 4usize)) | (((val as u32) & 0x07ff) << 4usize);
        }
        #[doc = "Data PID (host or device)."]
        #[must_use]
        #[inline(always)]
        pub const fn dpid(&self) -> super::vals::GrxstsrDpid {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::GrxstsrDpid::from_bits(val as u8)
        }
        #[doc = "Data PID (host or device)."]
        #[inline(always)]
        pub const fn set_dpid(&mut self, val: super::vals::GrxstsrDpid) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Packet Status (host or device)."]
        #[must_use]
        #[inline(always)]
        pub const fn pktsts(&self) -> super::vals::GrxstsrPktsts {
            let val = (self.0 >> 17usize) & 0x0f;
            super::vals::GrxstsrPktsts::from_bits(val as u8)
        }
        #[doc = "Packet Status (host or device)."]
        #[inline(always)]
        pub const fn set_pktsts(&mut self, val: super::vals::GrxstsrPktsts) {
            self.0 = (self.0 & !(0x0f << 17usize)) | (((val.to_bits() as u32) & 0x0f) << 17usize);
        }
        #[doc = "Frame Number device only."]
        #[must_use]
        #[inline(always)]
        pub const fn fn_(&self) -> u8 {
            let val = (self.0 >> 21usize) & 0x0f;
            val as u8
        }
        #[doc = "Frame Number device only."]
        #[inline(always)]
        pub const fn set_fn_(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 21usize)) | (((val as u32) & 0x0f) << 21usize);
        }
    }
    impl Default for Grxstsr {
        #[inline(always)]
        fn default() -> Grxstsr {
            Grxstsr(0)
        }
    }
    impl core::fmt::Debug for Grxstsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Grxstsr")
                .field("chepnum", &self.chepnum())
                .field("bcnt", &self.bcnt())
                .field("dpid", &self.dpid())
                .field("pktsts", &self.pktsts())
                .field("fn_", &self.fn_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Grxstsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Grxstsr {{ chepnum: {=u8:?}, bcnt: {=u16:?}, dpid: {:?}, pktsts: {:?}, fn_: {=u8:?} }}",
                self.chepnum(),
                self.bcnt(),
                self.dpid(),
                self.pktsts(),
                self.fn_()
            )
        }
    }
    #[doc = "USB Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gusbcfg(pub u32);
    impl Gusbcfg {
        #[doc = "Timeout Calibration host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn toutcal(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Timeout Calibration host and device."]
        #[inline(always)]
        pub const fn set_toutcal(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[doc = "Full-Speed Serial Interface Select host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn fsintf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Full-Speed Serial Interface Select host and device."]
        #[inline(always)]
        pub const fn set_fsintf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "SRP-Capable host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn srpcap(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SRP-Capable host and device."]
        #[inline(always)]
        pub const fn set_srpcap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "HNP-Capable host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn hnpcap(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "HNP-Capable host and device."]
        #[inline(always)]
        pub const fn set_hnpcap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "USB Turnaround Time device only."]
        #[must_use]
        #[inline(always)]
        pub const fn usbtrdtim(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x0f;
            val as u8
        }
        #[doc = "USB Turnaround Time device only."]
        #[inline(always)]
        pub const fn set_usbtrdtim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 10usize)) | (((val as u32) & 0x0f) << 10usize);
        }
        #[doc = "TermSel DLine Pulsing Selection device only."]
        #[must_use]
        #[inline(always)]
        pub const fn termseldlpulse(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "TermSel DLine Pulsing Selection device only."]
        #[inline(always)]
        pub const fn set_termseldlpulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Tx End Delay device only."]
        #[must_use]
        #[inline(always)]
        pub const fn txenddelay(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Tx End Delay device only."]
        #[inline(always)]
        pub const fn set_txenddelay(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Force Host Mode host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn forcehstmode(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Force Host Mode host and device."]
        #[inline(always)]
        pub const fn set_forcehstmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Force Device Mode host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn forcedevmode(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Force Device Mode host and device."]
        #[inline(always)]
        pub const fn set_forcedevmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Corrupt Tx packet host and device."]
        #[must_use]
        #[inline(always)]
        pub const fn corrupttxpkt(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Corrupt Tx packet host and device."]
        #[inline(always)]
        pub const fn set_corrupttxpkt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Gusbcfg {
        #[inline(always)]
        fn default() -> Gusbcfg {
            Gusbcfg(0)
        }
    }
    impl core::fmt::Debug for Gusbcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gusbcfg")
                .field("toutcal", &self.toutcal())
                .field("fsintf", &self.fsintf())
                .field("srpcap", &self.srpcap())
                .field("hnpcap", &self.hnpcap())
                .field("usbtrdtim", &self.usbtrdtim())
                .field("termseldlpulse", &self.termseldlpulse())
                .field("txenddelay", &self.txenddelay())
                .field("forcehstmode", &self.forcehstmode())
                .field("forcedevmode", &self.forcedevmode())
                .field("corrupttxpkt", &self.corrupttxpkt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gusbcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gusbcfg {{ toutcal: {=u8:?}, fsintf: {=bool:?}, srpcap: {=bool:?}, hnpcap: {=bool:?}, usbtrdtim: {=u8:?}, termseldlpulse: {=bool:?}, txenddelay: {=bool:?}, forcehstmode: {=bool:?}, forcedevmode: {=bool:?}, corrupttxpkt: {=bool:?} }}",
                self.toutcal(),
                self.fsintf(),
                self.srpcap(),
                self.hnpcap(),
                self.usbtrdtim(),
                self.termseldlpulse(),
                self.txenddelay(),
                self.forcehstmode(),
                self.forcedevmode(),
                self.corrupttxpkt()
            )
        }
    }
    #[doc = "Host All Channels Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Haint(pub u32);
    impl Haint {
        #[doc = "Channel Interrupt for channel 0 - 13."]
        #[must_use]
        #[inline(always)]
        pub const fn haint(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Channel Interrupt for channel 0 - 13."]
        #[inline(always)]
        pub const fn set_haint(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
    }
    impl Default for Haint {
        #[inline(always)]
        fn default() -> Haint {
            Haint(0)
        }
    }
    impl core::fmt::Debug for Haint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Haint").field("haint", &self.haint()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Haint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Haint {{ haint: {=u16:?} }}", self.haint())
        }
    }
    #[doc = "Host All Channels Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Haintmsk(pub u32);
    impl Haintmsk {
        #[doc = "Channel Interrupt Mask for channel 0 - 13."]
        #[must_use]
        #[inline(always)]
        pub const fn haintmsk(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Channel Interrupt Mask for channel 0 - 13."]
        #[inline(always)]
        pub const fn set_haintmsk(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
    }
    impl Default for Haintmsk {
        #[inline(always)]
        fn default() -> Haintmsk {
            Haintmsk(0)
        }
    }
    impl core::fmt::Debug for Haintmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Haintmsk").field("haintmsk", &self.haintmsk()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Haintmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Haintmsk {{ haintmsk: {=u16:?} }}", self.haintmsk())
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc0Char(pub u32);
    impl Hc0Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc0CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc0CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc0CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc0Char {
        #[inline(always)]
        fn default() -> Hc0Char {
            Hc0Char(0)
        }
    }
    impl core::fmt::Debug for Hc0Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc0Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc0Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc0Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc0Dmaaddr(pub u32);
    impl Hc0Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc0Dmaaddr {
        #[inline(always)]
        fn default() -> Hc0Dmaaddr {
            Hc0Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc0Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc0Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc0Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc0Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc0Int(pub u32);
    impl Hc0Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc0Int {
        #[inline(always)]
        fn default() -> Hc0Int {
            Hc0Int(0)
        }
    }
    impl core::fmt::Debug for Hc0Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc0Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc0Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc0Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc0Intmsk(pub u32);
    impl Hc0Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc0Intmsk {
        #[inline(always)]
        fn default() -> Hc0Intmsk {
            Hc0Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc0Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc0Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc0Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc0Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc0Tsiz(pub u32);
    impl Hc0Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc0TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc0TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc0TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc0Tsiz {
        #[inline(always)]
        fn default() -> Hc0Tsiz {
            Hc0Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc0Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc0Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc0Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc0Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc10Char(pub u32);
    impl Hc10Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc10CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc10CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc10CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc10Char {
        #[inline(always)]
        fn default() -> Hc10Char {
            Hc10Char(0)
        }
    }
    impl core::fmt::Debug for Hc10Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc10Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc10Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc10Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc10Dmaaddr(pub u32);
    impl Hc10Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc10Dmaaddr {
        #[inline(always)]
        fn default() -> Hc10Dmaaddr {
            Hc10Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc10Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc10Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc10Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc10Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc10Int(pub u32);
    impl Hc10Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc10Int {
        #[inline(always)]
        fn default() -> Hc10Int {
            Hc10Int(0)
        }
    }
    impl core::fmt::Debug for Hc10Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc10Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc10Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc10Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc10Intmsk(pub u32);
    impl Hc10Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc10Intmsk {
        #[inline(always)]
        fn default() -> Hc10Intmsk {
            Hc10Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc10Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc10Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc10Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc10Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc10Tsiz(pub u32);
    impl Hc10Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc10TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc10TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc10TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc10Tsiz {
        #[inline(always)]
        fn default() -> Hc10Tsiz {
            Hc10Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc10Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc10Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc10Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc10Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc11Char(pub u32);
    impl Hc11Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc11CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc11CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc11CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc11Char {
        #[inline(always)]
        fn default() -> Hc11Char {
            Hc11Char(0)
        }
    }
    impl core::fmt::Debug for Hc11Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc11Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc11Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc11Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc11Dmaaddr(pub u32);
    impl Hc11Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc11Dmaaddr {
        #[inline(always)]
        fn default() -> Hc11Dmaaddr {
            Hc11Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc11Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc11Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc11Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc11Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc11Int(pub u32);
    impl Hc11Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc11Int {
        #[inline(always)]
        fn default() -> Hc11Int {
            Hc11Int(0)
        }
    }
    impl core::fmt::Debug for Hc11Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc11Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc11Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc11Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc11Intmsk(pub u32);
    impl Hc11Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc11Intmsk {
        #[inline(always)]
        fn default() -> Hc11Intmsk {
            Hc11Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc11Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc11Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc11Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc11Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc11Tsiz(pub u32);
    impl Hc11Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc11TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc11TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc11TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc11Tsiz {
        #[inline(always)]
        fn default() -> Hc11Tsiz {
            Hc11Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc11Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc11Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc11Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc11Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc12Char(pub u32);
    impl Hc12Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc12CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc12CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc12CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc12Char {
        #[inline(always)]
        fn default() -> Hc12Char {
            Hc12Char(0)
        }
    }
    impl core::fmt::Debug for Hc12Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc12Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc12Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc12Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc12Dmaaddr(pub u32);
    impl Hc12Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc12Dmaaddr {
        #[inline(always)]
        fn default() -> Hc12Dmaaddr {
            Hc12Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc12Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc12Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc12Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc12Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc12Int(pub u32);
    impl Hc12Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc12Int {
        #[inline(always)]
        fn default() -> Hc12Int {
            Hc12Int(0)
        }
    }
    impl core::fmt::Debug for Hc12Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc12Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc12Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc12Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc12Intmsk(pub u32);
    impl Hc12Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc12Intmsk {
        #[inline(always)]
        fn default() -> Hc12Intmsk {
            Hc12Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc12Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc12Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc12Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc12Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc12Tsiz(pub u32);
    impl Hc12Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc12TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc12TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc12TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc12Tsiz {
        #[inline(always)]
        fn default() -> Hc12Tsiz {
            Hc12Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc12Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc12Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc12Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc12Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc13Char(pub u32);
    impl Hc13Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc13CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc13CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc13CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc13Char {
        #[inline(always)]
        fn default() -> Hc13Char {
            Hc13Char(0)
        }
    }
    impl core::fmt::Debug for Hc13Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc13Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc13Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc13Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc13Dmaaddr(pub u32);
    impl Hc13Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc13Dmaaddr {
        #[inline(always)]
        fn default() -> Hc13Dmaaddr {
            Hc13Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc13Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc13Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc13Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc13Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc13Int(pub u32);
    impl Hc13Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc13Int {
        #[inline(always)]
        fn default() -> Hc13Int {
            Hc13Int(0)
        }
    }
    impl core::fmt::Debug for Hc13Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc13Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc13Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc13Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc13Intmsk(pub u32);
    impl Hc13Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc13Intmsk {
        #[inline(always)]
        fn default() -> Hc13Intmsk {
            Hc13Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc13Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc13Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc13Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc13Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc13Tsiz(pub u32);
    impl Hc13Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc13TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc13TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc13TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc13Tsiz {
        #[inline(always)]
        fn default() -> Hc13Tsiz {
            Hc13Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc13Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc13Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc13Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc13Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc1Char(pub u32);
    impl Hc1Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc1CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc1CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc1CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc1Char {
        #[inline(always)]
        fn default() -> Hc1Char {
            Hc1Char(0)
        }
    }
    impl core::fmt::Debug for Hc1Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc1Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc1Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc1Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc1Dmaaddr(pub u32);
    impl Hc1Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc1Dmaaddr {
        #[inline(always)]
        fn default() -> Hc1Dmaaddr {
            Hc1Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc1Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc1Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc1Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc1Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc1Int(pub u32);
    impl Hc1Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc1Int {
        #[inline(always)]
        fn default() -> Hc1Int {
            Hc1Int(0)
        }
    }
    impl core::fmt::Debug for Hc1Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc1Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc1Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc1Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc1Intmsk(pub u32);
    impl Hc1Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc1Intmsk {
        #[inline(always)]
        fn default() -> Hc1Intmsk {
            Hc1Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc1Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc1Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc1Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc1Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc1Tsiz(pub u32);
    impl Hc1Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc1TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc1TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc1TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc1Tsiz {
        #[inline(always)]
        fn default() -> Hc1Tsiz {
            Hc1Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc1Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc1Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc1Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc1Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc2Char(pub u32);
    impl Hc2Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc2CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc2CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc2CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc2Char {
        #[inline(always)]
        fn default() -> Hc2Char {
            Hc2Char(0)
        }
    }
    impl core::fmt::Debug for Hc2Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc2Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc2Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc2Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc2Dmaaddr(pub u32);
    impl Hc2Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc2Dmaaddr {
        #[inline(always)]
        fn default() -> Hc2Dmaaddr {
            Hc2Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc2Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc2Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc2Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc2Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc2Int(pub u32);
    impl Hc2Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc2Int {
        #[inline(always)]
        fn default() -> Hc2Int {
            Hc2Int(0)
        }
    }
    impl core::fmt::Debug for Hc2Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc2Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc2Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc2Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc2Intmsk(pub u32);
    impl Hc2Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc2Intmsk {
        #[inline(always)]
        fn default() -> Hc2Intmsk {
            Hc2Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc2Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc2Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc2Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc2Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc2Tsiz(pub u32);
    impl Hc2Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc2TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc2TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc2TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc2Tsiz {
        #[inline(always)]
        fn default() -> Hc2Tsiz {
            Hc2Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc2Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc2Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc2Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc2Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc3Char(pub u32);
    impl Hc3Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc3CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc3CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc3CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc3Char {
        #[inline(always)]
        fn default() -> Hc3Char {
            Hc3Char(0)
        }
    }
    impl core::fmt::Debug for Hc3Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc3Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc3Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc3Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc3Dmaaddr(pub u32);
    impl Hc3Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc3Dmaaddr {
        #[inline(always)]
        fn default() -> Hc3Dmaaddr {
            Hc3Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc3Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc3Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc3Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc3Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc3Int(pub u32);
    impl Hc3Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc3Int {
        #[inline(always)]
        fn default() -> Hc3Int {
            Hc3Int(0)
        }
    }
    impl core::fmt::Debug for Hc3Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc3Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc3Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc3Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc3Intmsk(pub u32);
    impl Hc3Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc3Intmsk {
        #[inline(always)]
        fn default() -> Hc3Intmsk {
            Hc3Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc3Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc3Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc3Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc3Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc3Tsiz(pub u32);
    impl Hc3Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc3TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc3TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc3TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc3Tsiz {
        #[inline(always)]
        fn default() -> Hc3Tsiz {
            Hc3Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc3Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc3Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc3Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc3Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc4Char(pub u32);
    impl Hc4Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc4CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc4CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc4CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc4Char {
        #[inline(always)]
        fn default() -> Hc4Char {
            Hc4Char(0)
        }
    }
    impl core::fmt::Debug for Hc4Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc4Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc4Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc4Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc4Dmaaddr(pub u32);
    impl Hc4Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc4Dmaaddr {
        #[inline(always)]
        fn default() -> Hc4Dmaaddr {
            Hc4Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc4Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc4Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc4Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc4Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc4Int(pub u32);
    impl Hc4Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc4Int {
        #[inline(always)]
        fn default() -> Hc4Int {
            Hc4Int(0)
        }
    }
    impl core::fmt::Debug for Hc4Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc4Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc4Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc4Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc4Intmsk(pub u32);
    impl Hc4Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc4Intmsk {
        #[inline(always)]
        fn default() -> Hc4Intmsk {
            Hc4Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc4Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc4Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc4Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc4Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc4Tsiz(pub u32);
    impl Hc4Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc4TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc4TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc4TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc4Tsiz {
        #[inline(always)]
        fn default() -> Hc4Tsiz {
            Hc4Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc4Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc4Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc4Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc4Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc5Char(pub u32);
    impl Hc5Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc5CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc5CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc5CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc5Char {
        #[inline(always)]
        fn default() -> Hc5Char {
            Hc5Char(0)
        }
    }
    impl core::fmt::Debug for Hc5Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc5Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc5Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc5Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc5Dmaaddr(pub u32);
    impl Hc5Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc5Dmaaddr {
        #[inline(always)]
        fn default() -> Hc5Dmaaddr {
            Hc5Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc5Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc5Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc5Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc5Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc5Int(pub u32);
    impl Hc5Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc5Int {
        #[inline(always)]
        fn default() -> Hc5Int {
            Hc5Int(0)
        }
    }
    impl core::fmt::Debug for Hc5Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc5Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc5Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc5Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc5Intmsk(pub u32);
    impl Hc5Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc5Intmsk {
        #[inline(always)]
        fn default() -> Hc5Intmsk {
            Hc5Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc5Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc5Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc5Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc5Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc5Tsiz(pub u32);
    impl Hc5Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc5TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc5TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc5TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc5Tsiz {
        #[inline(always)]
        fn default() -> Hc5Tsiz {
            Hc5Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc5Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc5Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc5Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc5Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc6Char(pub u32);
    impl Hc6Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc6CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc6CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc6CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc6Char {
        #[inline(always)]
        fn default() -> Hc6Char {
            Hc6Char(0)
        }
    }
    impl core::fmt::Debug for Hc6Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc6Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc6Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc6Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc6Dmaaddr(pub u32);
    impl Hc6Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc6Dmaaddr {
        #[inline(always)]
        fn default() -> Hc6Dmaaddr {
            Hc6Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc6Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc6Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc6Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc6Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc6Int(pub u32);
    impl Hc6Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc6Int {
        #[inline(always)]
        fn default() -> Hc6Int {
            Hc6Int(0)
        }
    }
    impl core::fmt::Debug for Hc6Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc6Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc6Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc6Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc6Intmsk(pub u32);
    impl Hc6Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc6Intmsk {
        #[inline(always)]
        fn default() -> Hc6Intmsk {
            Hc6Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc6Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc6Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc6Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc6Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc6Tsiz(pub u32);
    impl Hc6Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc6TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc6TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc6TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc6Tsiz {
        #[inline(always)]
        fn default() -> Hc6Tsiz {
            Hc6Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc6Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc6Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc6Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc6Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc7Char(pub u32);
    impl Hc7Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc7CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc7CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc7CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc7Char {
        #[inline(always)]
        fn default() -> Hc7Char {
            Hc7Char(0)
        }
    }
    impl core::fmt::Debug for Hc7Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc7Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc7Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc7Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc7Dmaaddr(pub u32);
    impl Hc7Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc7Dmaaddr {
        #[inline(always)]
        fn default() -> Hc7Dmaaddr {
            Hc7Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc7Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc7Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc7Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc7Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc7Int(pub u32);
    impl Hc7Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc7Int {
        #[inline(always)]
        fn default() -> Hc7Int {
            Hc7Int(0)
        }
    }
    impl core::fmt::Debug for Hc7Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc7Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc7Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc7Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc7Intmsk(pub u32);
    impl Hc7Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc7Intmsk {
        #[inline(always)]
        fn default() -> Hc7Intmsk {
            Hc7Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc7Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc7Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc7Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc7Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc7Tsiz(pub u32);
    impl Hc7Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc7TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc7TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc7TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc7Tsiz {
        #[inline(always)]
        fn default() -> Hc7Tsiz {
            Hc7Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc7Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc7Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc7Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc7Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc8Char(pub u32);
    impl Hc8Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc8CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc8CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc8CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc8Char {
        #[inline(always)]
        fn default() -> Hc8Char {
            Hc8Char(0)
        }
    }
    impl core::fmt::Debug for Hc8Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc8Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc8Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc8Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc8Dmaaddr(pub u32);
    impl Hc8Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc8Dmaaddr {
        #[inline(always)]
        fn default() -> Hc8Dmaaddr {
            Hc8Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc8Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc8Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc8Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc8Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc8Int(pub u32);
    impl Hc8Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc8Int {
        #[inline(always)]
        fn default() -> Hc8Int {
            Hc8Int(0)
        }
    }
    impl core::fmt::Debug for Hc8Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc8Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc8Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc8Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc8Intmsk(pub u32);
    impl Hc8Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc8Intmsk {
        #[inline(always)]
        fn default() -> Hc8Intmsk {
            Hc8Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc8Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc8Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc8Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc8Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc8Tsiz(pub u32);
    impl Hc8Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc8TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc8TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc8TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc8Tsiz {
        #[inline(always)]
        fn default() -> Hc8Tsiz {
            Hc8Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc8Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc8Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc8Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc8Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc9Char(pub u32);
    impl Hc9Char {
        #[doc = "Maximum Packet Size."]
        #[must_use]
        #[inline(always)]
        pub const fn mps(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum Packet Size."]
        #[inline(always)]
        pub const fn set_mps(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint Number."]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint Number."]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint Direction."]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-Speed Device."]
        #[must_use]
        #[inline(always)]
        pub const fn lspddev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Speed Device."]
        #[inline(always)]
        pub const fn set_lspddev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint Type."]
        #[must_use]
        #[inline(always)]
        pub const fn eptype(&self) -> super::vals::Hc9CharEptype {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Hc9CharEptype::from_bits(val as u8)
        }
        #[doc = "Endpoint Type."]
        #[inline(always)]
        pub const fn set_eptype(&mut self, val: super::vals::Hc9CharEptype) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multi Count."]
        #[must_use]
        #[inline(always)]
        pub const fn mc(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multi Count."]
        #[inline(always)]
        pub const fn set_mc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device Address."]
        #[must_use]
        #[inline(always)]
        pub const fn devaddr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device Address."]
        #[inline(always)]
        pub const fn set_devaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd Frame."]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd Frame."]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Disable."]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Enable."]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hc9Char {
        #[inline(always)]
        fn default() -> Hc9Char {
            Hc9Char(0)
        }
    }
    impl core::fmt::Debug for Hc9Char {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc9Char")
                .field("mps", &self.mps())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lspddev", &self.lspddev())
                .field("eptype", &self.eptype())
                .field("mc", &self.mc())
                .field("devaddr", &self.devaddr())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc9Char {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc9Char {{ mps: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lspddev: {=bool:?}, eptype: {:?}, mc: {=u8:?}, devaddr: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mps(),
                self.epnum(),
                self.epdir(),
                self.lspddev(),
                self.eptype(),
                self.mc(),
                self.devaddr(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc9Dmaaddr(pub u32);
    impl Hc9Dmaaddr {
        #[doc = "DMA Address."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "DMA Address."]
        #[inline(always)]
        pub const fn set_dmaaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hc9Dmaaddr {
        #[inline(always)]
        fn default() -> Hc9Dmaaddr {
            Hc9Dmaaddr(0)
        }
    }
    impl core::fmt::Debug for Hc9Dmaaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc9Dmaaddr").field("dmaaddr", &self.dmaaddr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc9Dmaaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hc9Dmaaddr {{ dmaaddr: {=u32:?} }}", self.dmaaddr())
        }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc9Int(pub u32);
    impl Hc9Int {
        #[doc = "Transfer Completed."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercompl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed."]
        #[inline(always)]
        pub const fn set_xfercompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted."]
        #[inline(always)]
        pub const fn set_chhltd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error."]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt."]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt."]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error."]
        #[inline(always)]
        pub const fn set_xacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error."]
        #[inline(always)]
        pub const fn set_bblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrun(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun."]
        #[inline(always)]
        pub const fn set_frmovrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error."]
        #[inline(always)]
        pub const fn set_datatglerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc9Int {
        #[inline(always)]
        fn default() -> Hc9Int {
            Hc9Int(0)
        }
    }
    impl core::fmt::Debug for Hc9Int {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc9Int")
                .field("xfercompl", &self.xfercompl())
                .field("chhltd", &self.chhltd())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("xacterr", &self.xacterr())
                .field("bblerr", &self.bblerr())
                .field("frmovrun", &self.frmovrun())
                .field("datatglerr", &self.datatglerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc9Int {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc9Int {{ xfercompl: {=bool:?}, chhltd: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, xacterr: {=bool:?}, bblerr: {=bool:?}, frmovrun: {=bool:?}, datatglerr: {=bool:?} }}",
                self.xfercompl(),
                self.chhltd(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.xacterr(),
                self.bblerr(),
                self.frmovrun(),
                self.datatglerr()
            )
        }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc9Intmsk(pub u32);
    impl Hc9Intmsk {
        #[doc = "Transfer Completed Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xfercomplmsk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer Completed Mask."]
        #[inline(always)]
        pub const fn set_xfercomplmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Halted Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn chhltdmsk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Halted Mask."]
        #[inline(always)]
        pub const fn set_chhltdmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrmsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB Error Mask."]
        #[inline(always)]
        pub const fn set_ahberrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn stallmsk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_stallmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK Response Received Interrupt Mask."]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn ackmsk(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK Response Received/Transmitted Interrupt Mask."]
        #[inline(always)]
        pub const fn set_ackmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Transaction Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn xacterrmsk(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction Error Mask."]
        #[inline(always)]
        pub const fn set_xacterrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn bblerrmsk(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble Error Mask."]
        #[inline(always)]
        pub const fn set_bblerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Overrun Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn frmovrunmsk(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Overrun Mask."]
        #[inline(always)]
        pub const fn set_frmovrunmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data Toggle Error Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn datatglerrmsk(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data Toggle Error Mask."]
        #[inline(always)]
        pub const fn set_datatglerrmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Hc9Intmsk {
        #[inline(always)]
        fn default() -> Hc9Intmsk {
            Hc9Intmsk(0)
        }
    }
    impl core::fmt::Debug for Hc9Intmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc9Intmsk")
                .field("xfercomplmsk", &self.xfercomplmsk())
                .field("chhltdmsk", &self.chhltdmsk())
                .field("ahberrmsk", &self.ahberrmsk())
                .field("stallmsk", &self.stallmsk())
                .field("nakmsk", &self.nakmsk())
                .field("ackmsk", &self.ackmsk())
                .field("xacterrmsk", &self.xacterrmsk())
                .field("bblerrmsk", &self.bblerrmsk())
                .field("frmovrunmsk", &self.frmovrunmsk())
                .field("datatglerrmsk", &self.datatglerrmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc9Intmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc9Intmsk {{ xfercomplmsk: {=bool:?}, chhltdmsk: {=bool:?}, ahberrmsk: {=bool:?}, stallmsk: {=bool:?}, nakmsk: {=bool:?}, ackmsk: {=bool:?}, xacterrmsk: {=bool:?}, bblerrmsk: {=bool:?}, frmovrunmsk: {=bool:?}, datatglerrmsk: {=bool:?} }}",
                self.xfercomplmsk(),
                self.chhltdmsk(),
                self.ahberrmsk(),
                self.stallmsk(),
                self.nakmsk(),
                self.ackmsk(),
                self.xacterrmsk(),
                self.bblerrmsk(),
                self.frmovrunmsk(),
                self.datatglerrmsk()
            )
        }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hc9Tsiz(pub u32);
    impl Hc9Tsiz {
        #[doc = "Transfer Size."]
        #[must_use]
        #[inline(always)]
        pub const fn xfersize(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer Size."]
        #[inline(always)]
        pub const fn set_xfersize(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet Count."]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet Count."]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Packet ID."]
        #[must_use]
        #[inline(always)]
        pub const fn pid(&self) -> super::vals::Hc9TsizPid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Hc9TsizPid::from_bits(val as u8)
        }
        #[doc = "Packet ID."]
        #[inline(always)]
        pub const fn set_pid(&mut self, val: super::vals::Hc9TsizPid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Hc9Tsiz {
        #[inline(always)]
        fn default() -> Hc9Tsiz {
            Hc9Tsiz(0)
        }
    }
    impl core::fmt::Debug for Hc9Tsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hc9Tsiz")
                .field("xfersize", &self.xfersize())
                .field("pktcnt", &self.pktcnt())
                .field("pid", &self.pid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hc9Tsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hc9Tsiz {{ xfersize: {=u32:?}, pktcnt: {=u16:?}, pid: {:?} }}",
                self.xfersize(),
                self.pktcnt(),
                self.pid()
            )
        }
    }
    #[doc = "Host Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hcfg(pub u32);
    impl Hcfg {
        #[doc = "FS/LS PHY Clock Select."]
        #[must_use]
        #[inline(always)]
        pub const fn fslspclksel(&self) -> super::vals::Fslspclksel {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Fslspclksel::from_bits(val as u8)
        }
        #[doc = "FS/LS PHY Clock Select."]
        #[inline(always)]
        pub const fn set_fslspclksel(&mut self, val: super::vals::Fslspclksel) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "FS- and LS-Only Support."]
        #[must_use]
        #[inline(always)]
        pub const fn fslssupp(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "FS- and LS-Only Support."]
        #[inline(always)]
        pub const fn set_fslssupp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enable 32 KHz Suspend mode."]
        #[must_use]
        #[inline(always)]
        pub const fn ena32khzs(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Enable 32 KHz Suspend mode."]
        #[inline(always)]
        pub const fn set_ena32khzs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Resume Validation Period."]
        #[must_use]
        #[inline(always)]
        pub const fn resvalid(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Resume Validation Period."]
        #[inline(always)]
        pub const fn set_resvalid(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Mode Change Time."]
        #[must_use]
        #[inline(always)]
        pub const fn modechtimen(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Mode Change Time."]
        #[inline(always)]
        pub const fn set_modechtimen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hcfg {
        #[inline(always)]
        fn default() -> Hcfg {
            Hcfg(0)
        }
    }
    impl core::fmt::Debug for Hcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hcfg")
                .field("fslspclksel", &self.fslspclksel())
                .field("fslssupp", &self.fslssupp())
                .field("ena32khzs", &self.ena32khzs())
                .field("resvalid", &self.resvalid())
                .field("modechtimen", &self.modechtimen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hcfg {{ fslspclksel: {:?}, fslssupp: {=bool:?}, ena32khzs: {=bool:?}, resvalid: {=u8:?}, modechtimen: {=bool:?} }}",
                self.fslspclksel(),
                self.fslssupp(),
                self.ena32khzs(),
                self.resvalid(),
                self.modechtimen()
            )
        }
    }
    #[doc = "Host Frame Interval Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfir(pub u32);
    impl Hfir {
        #[doc = "Frame Interval."]
        #[must_use]
        #[inline(always)]
        pub const fn frint(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Frame Interval."]
        #[inline(always)]
        pub const fn set_frint(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Reload Control."]
        #[must_use]
        #[inline(always)]
        pub const fn hfirrldctrl(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Reload Control."]
        #[inline(always)]
        pub const fn set_hfirrldctrl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Hfir {
        #[inline(always)]
        fn default() -> Hfir {
            Hfir(0)
        }
    }
    impl core::fmt::Debug for Hfir {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfir")
                .field("frint", &self.frint())
                .field("hfirrldctrl", &self.hfirrldctrl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfir {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfir {{ frint: {=u16:?}, hfirrldctrl: {=bool:?} }}",
                self.frint(),
                self.hfirrldctrl()
            )
        }
    }
    #[doc = "Host Frame Number/Frame Time Remaining Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfnum(pub u32);
    impl Hfnum {
        #[doc = "Frame Number."]
        #[must_use]
        #[inline(always)]
        pub const fn frnum(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Frame Number."]
        #[inline(always)]
        pub const fn set_frnum(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Frame Time Remaining."]
        #[must_use]
        #[inline(always)]
        pub const fn frrem(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Frame Time Remaining."]
        #[inline(always)]
        pub const fn set_frrem(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Hfnum {
        #[inline(always)]
        fn default() -> Hfnum {
            Hfnum(0)
        }
    }
    impl core::fmt::Debug for Hfnum {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfnum")
                .field("frnum", &self.frnum())
                .field("frrem", &self.frrem())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfnum {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfnum {{ frnum: {=u16:?}, frrem: {=u16:?} }}",
                self.frnum(),
                self.frrem()
            )
        }
    }
    #[doc = "Host Port Control and Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hprt(pub u32);
    impl Hprt {
        #[doc = "Port Connect Status."]
        #[must_use]
        #[inline(always)]
        pub const fn prtconnsts(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Port Connect Status."]
        #[inline(always)]
        pub const fn set_prtconnsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Port Connect Detected."]
        #[must_use]
        #[inline(always)]
        pub const fn prtconndet(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Port Connect Detected."]
        #[inline(always)]
        pub const fn set_prtconndet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Port Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prtena(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Port Enable."]
        #[inline(always)]
        pub const fn set_prtena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Port Enable/Disable Change."]
        #[must_use]
        #[inline(always)]
        pub const fn prtenchng(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Port Enable/Disable Change."]
        #[inline(always)]
        pub const fn set_prtenchng(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Port Overcurrent Active."]
        #[must_use]
        #[inline(always)]
        pub const fn prtovrcurract(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Port Overcurrent Active."]
        #[inline(always)]
        pub const fn set_prtovrcurract(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Port Overcurrent Change."]
        #[must_use]
        #[inline(always)]
        pub const fn prtovrcurrchng(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Port Overcurrent Change."]
        #[inline(always)]
        pub const fn set_prtovrcurrchng(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Port Resume."]
        #[must_use]
        #[inline(always)]
        pub const fn prtres(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Port Resume."]
        #[inline(always)]
        pub const fn set_prtres(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Port Suspend."]
        #[must_use]
        #[inline(always)]
        pub const fn prtsusp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Port Suspend."]
        #[inline(always)]
        pub const fn set_prtsusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Port Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn prtrst(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Port Reset."]
        #[inline(always)]
        pub const fn set_prtrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Port Line Status."]
        #[must_use]
        #[inline(always)]
        pub const fn prtlnsts(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x03;
            val as u8
        }
        #[doc = "Port Line Status."]
        #[inline(always)]
        pub const fn set_prtlnsts(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val as u32) & 0x03) << 10usize);
        }
        #[doc = "Port Power."]
        #[must_use]
        #[inline(always)]
        pub const fn prtpwr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Port Power."]
        #[inline(always)]
        pub const fn set_prtpwr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Port Test Control."]
        #[must_use]
        #[inline(always)]
        pub const fn prttstctl(&self) -> super::vals::Prttstctl {
            let val = (self.0 >> 13usize) & 0x0f;
            super::vals::Prttstctl::from_bits(val as u8)
        }
        #[doc = "Port Test Control."]
        #[inline(always)]
        pub const fn set_prttstctl(&mut self, val: super::vals::Prttstctl) {
            self.0 = (self.0 & !(0x0f << 13usize)) | (((val.to_bits() as u32) & 0x0f) << 13usize);
        }
        #[doc = "Port Speed."]
        #[must_use]
        #[inline(always)]
        pub const fn prtspd(&self) -> super::vals::Prtspd {
            let val = (self.0 >> 17usize) & 0x03;
            super::vals::Prtspd::from_bits(val as u8)
        }
        #[doc = "Port Speed."]
        #[inline(always)]
        pub const fn set_prtspd(&mut self, val: super::vals::Prtspd) {
            self.0 = (self.0 & !(0x03 << 17usize)) | (((val.to_bits() as u32) & 0x03) << 17usize);
        }
    }
    impl Default for Hprt {
        #[inline(always)]
        fn default() -> Hprt {
            Hprt(0)
        }
    }
    impl core::fmt::Debug for Hprt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hprt")
                .field("prtconnsts", &self.prtconnsts())
                .field("prtconndet", &self.prtconndet())
                .field("prtena", &self.prtena())
                .field("prtenchng", &self.prtenchng())
                .field("prtovrcurract", &self.prtovrcurract())
                .field("prtovrcurrchng", &self.prtovrcurrchng())
                .field("prtres", &self.prtres())
                .field("prtsusp", &self.prtsusp())
                .field("prtrst", &self.prtrst())
                .field("prtlnsts", &self.prtlnsts())
                .field("prtpwr", &self.prtpwr())
                .field("prttstctl", &self.prttstctl())
                .field("prtspd", &self.prtspd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hprt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hprt {{ prtconnsts: {=bool:?}, prtconndet: {=bool:?}, prtena: {=bool:?}, prtenchng: {=bool:?}, prtovrcurract: {=bool:?}, prtovrcurrchng: {=bool:?}, prtres: {=bool:?}, prtsusp: {=bool:?}, prtrst: {=bool:?}, prtlnsts: {=u8:?}, prtpwr: {=bool:?}, prttstctl: {:?}, prtspd: {:?} }}",
                self.prtconnsts(),
                self.prtconndet(),
                self.prtena(),
                self.prtenchng(),
                self.prtovrcurract(),
                self.prtovrcurrchng(),
                self.prtres(),
                self.prtsusp(),
                self.prtrst(),
                self.prtlnsts(),
                self.prtpwr(),
                self.prttstctl(),
                self.prtspd()
            )
        }
    }
    #[doc = "Host Periodic Transmit FIFO Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hptxfsiz(pub u32);
    impl Hptxfsiz {
        #[doc = "Host Periodic TxFIFO Start Address."]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfstaddr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Host Periodic TxFIFO Start Address."]
        #[inline(always)]
        pub const fn set_ptxfstaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Host Periodic TxFIFO Depth."]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfsize(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Host Periodic TxFIFO Depth."]
        #[inline(always)]
        pub const fn set_ptxfsize(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Hptxfsiz {
        #[inline(always)]
        fn default() -> Hptxfsiz {
            Hptxfsiz(0)
        }
    }
    impl core::fmt::Debug for Hptxfsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hptxfsiz")
                .field("ptxfstaddr", &self.ptxfstaddr())
                .field("ptxfsize", &self.ptxfsize())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hptxfsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hptxfsiz {{ ptxfstaddr: {=u16:?}, ptxfsize: {=u16:?} }}",
                self.ptxfstaddr(),
                self.ptxfsize()
            )
        }
    }
    #[doc = "Host Periodic Transmit FIFO/Queue Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hptxsts(pub u32);
    impl Hptxsts {
        #[doc = "Periodic Transmit Data FIFO Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfspcavail(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Periodic Transmit Data FIFO Space Available."]
        #[inline(always)]
        pub const fn set_ptxfspcavail(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Periodic Transmit Request Queue Space Available."]
        #[must_use]
        #[inline(always)]
        pub const fn ptxqspcavail(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Periodic Transmit Request Queue Space Available."]
        #[inline(always)]
        pub const fn set_ptxqspcavail(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Top of the Periodic Transmit Request Queue."]
        #[must_use]
        #[inline(always)]
        pub const fn ptxqtop(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Top of the Periodic Transmit Request Queue."]
        #[inline(always)]
        pub const fn set_ptxqtop(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Hptxsts {
        #[inline(always)]
        fn default() -> Hptxsts {
            Hptxsts(0)
        }
    }
    impl core::fmt::Debug for Hptxsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hptxsts")
                .field("ptxfspcavail", &self.ptxfspcavail())
                .field("ptxqspcavail", &self.ptxqspcavail())
                .field("ptxqtop", &self.ptxqtop())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hptxsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hptxsts {{ ptxfspcavail: {=u16:?}, ptxqspcavail: {=u8:?}, ptxqtop: {=u8:?} }}",
                self.ptxfspcavail(),
                self.ptxqspcavail(),
                self.ptxqtop()
            )
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "VREGO Sense High Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vregosh(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VREGO Sense High Interrupt Enable."]
        #[inline(always)]
        pub const fn set_vregosh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VREGO Sense Low Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vregosl(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "VREGO Sense Low Interrupt Enable."]
        #[inline(always)]
        pub const fn set_vregosl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("vregosh", &self.vregosh())
                .field("vregosl", &self.vregosl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ vregosh: {=bool:?}, vregosl: {=bool:?} }}",
                self.vregosh(),
                self.vregosl()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "VREGO Sense High Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn vregosh(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VREGO Sense High Interrupt Flag."]
        #[inline(always)]
        pub const fn set_vregosh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VREGO Sense Low Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn vregosl(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "VREGO Sense Low Interrupt Flag."]
        #[inline(always)]
        pub const fn set_vregosl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("vregosh", &self.vregosh())
                .field("vregosl", &self.vregosl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ vregosh: {=bool:?}, vregosl: {=bool:?} }}",
                self.vregosh(),
                self.vregosl()
            )
        }
    }
    #[doc = "Power and Clock Gating Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcgcctl(pub u32);
    impl Pcgcctl {
        #[doc = "Stop PHY clock."]
        #[must_use]
        #[inline(always)]
        pub const fn stoppclk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Stop PHY clock."]
        #[inline(always)]
        pub const fn set_stoppclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Gate HCLK."]
        #[must_use]
        #[inline(always)]
        pub const fn gatehclk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Gate HCLK."]
        #[inline(always)]
        pub const fn set_gatehclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Power Clamp."]
        #[must_use]
        #[inline(always)]
        pub const fn pwrclmp(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Power Clamp."]
        #[inline(always)]
        pub const fn set_pwrclmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Reset Power-Down Modules."]
        #[must_use]
        #[inline(always)]
        pub const fn rstpdwnmodule(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Reset Power-Down Modules."]
        #[inline(always)]
        pub const fn set_rstpdwnmodule(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "PHY In Sleep."]
        #[must_use]
        #[inline(always)]
        pub const fn physleep(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "PHY In Sleep."]
        #[inline(always)]
        pub const fn set_physleep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Reset after suspend."]
        #[must_use]
        #[inline(always)]
        pub const fn resetaftersusp(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Reset after suspend."]
        #[inline(always)]
        pub const fn set_resetaftersusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Pcgcctl {
        #[inline(always)]
        fn default() -> Pcgcctl {
            Pcgcctl(0)
        }
    }
    impl core::fmt::Debug for Pcgcctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pcgcctl")
                .field("stoppclk", &self.stoppclk())
                .field("gatehclk", &self.gatehclk())
                .field("pwrclmp", &self.pwrclmp())
                .field("rstpdwnmodule", &self.rstpdwnmodule())
                .field("physleep", &self.physleep())
                .field("resetaftersusp", &self.resetaftersusp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcgcctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcgcctl {{ stoppclk: {=bool:?}, gatehclk: {=bool:?}, pwrclmp: {=bool:?}, rstpdwnmodule: {=bool:?}, physleep: {=bool:?}, resetaftersusp: {=bool:?} }}",
                self.stoppclk(),
                self.gatehclk(),
                self.pwrclmp(),
                self.rstpdwnmodule(),
                self.physleep(),
                self.resetaftersusp()
            )
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "USB PHY Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn phypen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "USB PHY Pin Enable."]
        #[inline(always)]
        pub const fn set_phypen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VBUSEN Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vbusenpen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "VBUSEN Pin Enable."]
        #[inline(always)]
        pub const fn set_vbusenpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DMPU Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dmpupen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DMPU Pin Enable."]
        #[inline(always)]
        pub const fn set_dmpupen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Route {
        #[inline(always)]
        fn default() -> Route {
            Route(0)
        }
    }
    impl core::fmt::Debug for Route {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Route")
                .field("phypen", &self.phypen())
                .field("vbusenpen", &self.vbusenpen())
                .field("dmpupen", &self.dmpupen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ phypen: {=bool:?}, vbusenpen: {=bool:?}, dmpupen: {=bool:?} }}",
                self.phypen(),
                self.vbusenpen(),
                self.dmpupen()
            )
        }
    }
    #[doc = "System Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "VREGO Sense Output."]
        #[must_use]
        #[inline(always)]
        pub const fn vregos(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VREGO Sense Output."]
        #[inline(always)]
        pub const fn set_vregos(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            f.debug_struct("Status").field("vregos", &self.vregos()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Status {{ vregos: {=bool:?} }}", self.vregos())
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Devspd {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "Low speed (PHY clock is 6 MHz). If you select 6 MHz LS mode, you must do a soft reset."]
        Ls = 0x02,
        #[doc = "Full speed (PHY clock is 48 MHz)."]
        Fs = 0x03,
    }
    impl Devspd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Devspd {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Devspd {
        #[inline(always)]
        fn from(val: u8) -> Devspd {
            Devspd::from_bits(val)
        }
    }
    impl From<Devspd> for u8 {
        #[inline(always)]
        fn from(val: Devspd) -> u8 {
            Devspd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Diep0CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Diep0CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Diep0CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Diep0CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Diep0CtlEptype {
            Diep0CtlEptype::from_bits(val)
        }
    }
    impl From<Diep0CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Diep0CtlEptype) -> u8 {
            Diep0CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Diep0ctlMps {
        #[doc = "64 bytes."]
        _64b = 0x0,
        #[doc = "32 bytes."]
        _32b = 0x01,
        #[doc = "16 bytes."]
        _16b = 0x02,
        #[doc = "8 bytes."]
        _8b = 0x03,
    }
    impl Diep0ctlMps {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Diep0ctlMps {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Diep0ctlMps {
        #[inline(always)]
        fn from(val: u8) -> Diep0ctlMps {
            Diep0ctlMps::from_bits(val)
        }
    }
    impl From<Diep0ctlMps> for u8 {
        #[inline(always)]
        fn from(val: Diep0ctlMps) -> u8 {
            Diep0ctlMps::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Diep1CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Diep1CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Diep1CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Diep1CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Diep1CtlEptype {
            Diep1CtlEptype::from_bits(val)
        }
    }
    impl From<Diep1CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Diep1CtlEptype) -> u8 {
            Diep1CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Diep2CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Diep2CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Diep2CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Diep2CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Diep2CtlEptype {
            Diep2CtlEptype::from_bits(val)
        }
    }
    impl From<Diep2CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Diep2CtlEptype) -> u8 {
            Diep2CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Diep3CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Diep3CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Diep3CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Diep3CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Diep3CtlEptype {
            Diep3CtlEptype::from_bits(val)
        }
    }
    impl From<Diep3CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Diep3CtlEptype) -> u8 {
            Diep3CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Diep4CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Diep4CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Diep4CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Diep4CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Diep4CtlEptype {
            Diep4CtlEptype::from_bits(val)
        }
    }
    impl From<Diep4CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Diep4CtlEptype) -> u8 {
            Diep4CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Diep5CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Diep5CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Diep5CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Diep5CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Diep5CtlEptype {
            Diep5CtlEptype::from_bits(val)
        }
    }
    impl From<Diep5CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Diep5CtlEptype) -> u8 {
            Diep5CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep0CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Doep0CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep0CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep0CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Doep0CtlEptype {
            Doep0CtlEptype::from_bits(val)
        }
    }
    impl From<Doep0CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Doep0CtlEptype) -> u8 {
            Doep0CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep0TsizRxdpidsupcnt {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID / 1 Packet."]
        Data2 = 0x01,
        #[doc = "DATA1 PID / 2 Packets."]
        Data1 = 0x02,
        #[doc = "MDATA PID / 3 Packets."]
        Mdata = 0x03,
    }
    impl Doep0TsizRxdpidsupcnt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep0TsizRxdpidsupcnt {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep0TsizRxdpidsupcnt {
        #[inline(always)]
        fn from(val: u8) -> Doep0TsizRxdpidsupcnt {
            Doep0TsizRxdpidsupcnt::from_bits(val)
        }
    }
    impl From<Doep0TsizRxdpidsupcnt> for u8 {
        #[inline(always)]
        fn from(val: Doep0TsizRxdpidsupcnt) -> u8 {
            Doep0TsizRxdpidsupcnt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep0ctlMps {
        #[doc = "64 bytes."]
        _64b = 0x0,
        #[doc = "32 bytes."]
        _32b = 0x01,
        #[doc = "16 bytes."]
        _16b = 0x02,
        #[doc = "8 bytes."]
        _8b = 0x03,
    }
    impl Doep0ctlMps {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep0ctlMps {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep0ctlMps {
        #[inline(always)]
        fn from(val: u8) -> Doep0ctlMps {
            Doep0ctlMps::from_bits(val)
        }
    }
    impl From<Doep0ctlMps> for u8 {
        #[inline(always)]
        fn from(val: Doep0ctlMps) -> u8 {
            Doep0ctlMps::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep1CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Doep1CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep1CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep1CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Doep1CtlEptype {
            Doep1CtlEptype::from_bits(val)
        }
    }
    impl From<Doep1CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Doep1CtlEptype) -> u8 {
            Doep1CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep1TsizRxdpidsupcnt {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID / 1 Packet."]
        Data2 = 0x01,
        #[doc = "DATA1 PID / 2 Packets."]
        Data1 = 0x02,
        #[doc = "MDATA PID / 3 Packets."]
        Mdata = 0x03,
    }
    impl Doep1TsizRxdpidsupcnt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep1TsizRxdpidsupcnt {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep1TsizRxdpidsupcnt {
        #[inline(always)]
        fn from(val: u8) -> Doep1TsizRxdpidsupcnt {
            Doep1TsizRxdpidsupcnt::from_bits(val)
        }
    }
    impl From<Doep1TsizRxdpidsupcnt> for u8 {
        #[inline(always)]
        fn from(val: Doep1TsizRxdpidsupcnt) -> u8 {
            Doep1TsizRxdpidsupcnt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep2CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Doep2CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep2CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep2CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Doep2CtlEptype {
            Doep2CtlEptype::from_bits(val)
        }
    }
    impl From<Doep2CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Doep2CtlEptype) -> u8 {
            Doep2CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep2TsizRxdpidsupcnt {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID / 1 Packet."]
        Data2 = 0x01,
        #[doc = "DATA1 PID / 2 Packets."]
        Data1 = 0x02,
        #[doc = "MDATA PID / 3 Packets."]
        Mdata = 0x03,
    }
    impl Doep2TsizRxdpidsupcnt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep2TsizRxdpidsupcnt {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep2TsizRxdpidsupcnt {
        #[inline(always)]
        fn from(val: u8) -> Doep2TsizRxdpidsupcnt {
            Doep2TsizRxdpidsupcnt::from_bits(val)
        }
    }
    impl From<Doep2TsizRxdpidsupcnt> for u8 {
        #[inline(always)]
        fn from(val: Doep2TsizRxdpidsupcnt) -> u8 {
            Doep2TsizRxdpidsupcnt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep3CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Doep3CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep3CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep3CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Doep3CtlEptype {
            Doep3CtlEptype::from_bits(val)
        }
    }
    impl From<Doep3CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Doep3CtlEptype) -> u8 {
            Doep3CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep3TsizRxdpidsupcnt {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID / 1 Packet."]
        Data2 = 0x01,
        #[doc = "DATA1 PID / 2 Packets."]
        Data1 = 0x02,
        #[doc = "MDATA PID / 3 Packets."]
        Mdata = 0x03,
    }
    impl Doep3TsizRxdpidsupcnt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep3TsizRxdpidsupcnt {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep3TsizRxdpidsupcnt {
        #[inline(always)]
        fn from(val: u8) -> Doep3TsizRxdpidsupcnt {
            Doep3TsizRxdpidsupcnt::from_bits(val)
        }
    }
    impl From<Doep3TsizRxdpidsupcnt> for u8 {
        #[inline(always)]
        fn from(val: Doep3TsizRxdpidsupcnt) -> u8 {
            Doep3TsizRxdpidsupcnt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep4CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Doep4CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep4CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep4CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Doep4CtlEptype {
            Doep4CtlEptype::from_bits(val)
        }
    }
    impl From<Doep4CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Doep4CtlEptype) -> u8 {
            Doep4CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep4TsizRxdpidsupcnt {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID / 1 Packet."]
        Data2 = 0x01,
        #[doc = "DATA1 PID / 2 Packets."]
        Data1 = 0x02,
        #[doc = "MDATA PID / 3 Packets."]
        Mdata = 0x03,
    }
    impl Doep4TsizRxdpidsupcnt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep4TsizRxdpidsupcnt {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep4TsizRxdpidsupcnt {
        #[inline(always)]
        fn from(val: u8) -> Doep4TsizRxdpidsupcnt {
            Doep4TsizRxdpidsupcnt::from_bits(val)
        }
    }
    impl From<Doep4TsizRxdpidsupcnt> for u8 {
        #[inline(always)]
        fn from(val: Doep4TsizRxdpidsupcnt) -> u8 {
            Doep4TsizRxdpidsupcnt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep5CtlEptype {
        #[doc = "Control Endpoint."]
        Control = 0x0,
        #[doc = "Isochronous Endpoint."]
        Iso = 0x01,
        #[doc = "Bulk Endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt Endpoint."]
        Int = 0x03,
    }
    impl Doep5CtlEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep5CtlEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep5CtlEptype {
        #[inline(always)]
        fn from(val: u8) -> Doep5CtlEptype {
            Doep5CtlEptype::from_bits(val)
        }
    }
    impl From<Doep5CtlEptype> for u8 {
        #[inline(always)]
        fn from(val: Doep5CtlEptype) -> u8 {
            Doep5CtlEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Doep5TsizRxdpidsupcnt {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID / 1 Packet."]
        Data2 = 0x01,
        #[doc = "DATA1 PID / 2 Packets."]
        Data1 = 0x02,
        #[doc = "MDATA PID / 3 Packets."]
        Mdata = 0x03,
    }
    impl Doep5TsizRxdpidsupcnt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Doep5TsizRxdpidsupcnt {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Doep5TsizRxdpidsupcnt {
        #[inline(always)]
        fn from(val: u8) -> Doep5TsizRxdpidsupcnt {
            Doep5TsizRxdpidsupcnt::from_bits(val)
        }
    }
    impl From<Doep5TsizRxdpidsupcnt> for u8 {
        #[inline(always)]
        fn from(val: Doep5TsizRxdpidsupcnt) -> u8 {
            Doep5TsizRxdpidsupcnt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Enumspd {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "Low speed (PHY clock is running at 6 MHz)."]
        Ls = 0x02,
        #[doc = "Full speed (PHY clock is running at 48 MHz)."]
        Fs = 0x03,
    }
    impl Enumspd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Enumspd {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Enumspd {
        #[inline(always)]
        fn from(val: u8) -> Enumspd {
            Enumspd::from_bits(val)
        }
    }
    impl From<Enumspd> for u8 {
        #[inline(always)]
        fn from(val: Enumspd) -> u8 {
            Enumspd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Fslspclksel {
        _RESERVED_0 = 0x0,
        #[doc = "Internal PHY clock is running at 48 MHz (undivided)."]
        Div1 = 0x01,
        #[doc = "Internal PHY clock is running at 6 MHz (48 MHz divided by 8)."]
        Div8 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Fslspclksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Fslspclksel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Fslspclksel {
        #[inline(always)]
        fn from(val: u8) -> Fslspclksel {
            Fslspclksel::from_bits(val)
        }
    }
    impl From<Fslspclksel> for u8 {
        #[inline(always)]
        fn from(val: Fslspclksel) -> u8 {
            Fslspclksel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum GrxstspDpid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA1 PID."]
        Data1 = 0x01,
        #[doc = "DATA2 PID."]
        Data2 = 0x02,
        #[doc = "MDATA PID."]
        Mdata = 0x03,
    }
    impl GrxstspDpid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> GrxstspDpid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for GrxstspDpid {
        #[inline(always)]
        fn from(val: u8) -> GrxstspDpid {
            GrxstspDpid::from_bits(val)
        }
    }
    impl From<GrxstspDpid> for u8 {
        #[inline(always)]
        fn from(val: GrxstspDpid) -> u8 {
            GrxstspDpid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum GrxstspPktsts {
        _RESERVED_0 = 0x0,
        #[doc = "Device mode: Global OUT NAK (triggers an interrupt)."]
        Goutnak = 0x01,
        #[doc = "Host mode: IN data packet received. Device mode: OUT data packet received."]
        Pktrcv = 0x02,
        #[doc = "Host mode: IN transfer completed (triggers an interrupt). Device mode: OUT transfer completed (triggers an interrupt)."]
        Xfercompl = 0x03,
        #[doc = "Device mode: SETUP transaction completed (triggers an interrupt)."]
        Setupcompl = 0x04,
        #[doc = "Host mode: Data toggle error (triggers an interrupt)."]
        Tglerr = 0x05,
        #[doc = "Device mode: SETUP data packet received."]
        Setuprcv = 0x06,
        #[doc = "Host mode: Channel halted (triggers an interrupt)."]
        Chlt = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl GrxstspPktsts {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> GrxstspPktsts {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for GrxstspPktsts {
        #[inline(always)]
        fn from(val: u8) -> GrxstspPktsts {
            GrxstspPktsts::from_bits(val)
        }
    }
    impl From<GrxstspPktsts> for u8 {
        #[inline(always)]
        fn from(val: GrxstspPktsts) -> u8 {
            GrxstspPktsts::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum GrxstsrDpid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA1 PID."]
        Data1 = 0x01,
        #[doc = "DATA2 PID."]
        Data2 = 0x02,
        #[doc = "MDATA PID."]
        Mdata = 0x03,
    }
    impl GrxstsrDpid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> GrxstsrDpid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for GrxstsrDpid {
        #[inline(always)]
        fn from(val: u8) -> GrxstsrDpid {
            GrxstsrDpid::from_bits(val)
        }
    }
    impl From<GrxstsrDpid> for u8 {
        #[inline(always)]
        fn from(val: GrxstsrDpid) -> u8 {
            GrxstsrDpid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum GrxstsrPktsts {
        _RESERVED_0 = 0x0,
        #[doc = "Device mode: Global OUT NAK (triggers an interrupt)."]
        Goutnak = 0x01,
        #[doc = "Host mode: IN data packet received. Device mode: OUT data packet received."]
        Pktrcv = 0x02,
        #[doc = "Host mode: IN transfer completed (triggers an interrupt). Device mode: OUT transfer completed (triggers an interrupt)."]
        Xfercompl = 0x03,
        #[doc = "Device mode: SETUP transaction completed (triggers an interrupt)."]
        Setupcompl = 0x04,
        #[doc = "Host mode: Data toggle error (triggers an interrupt)."]
        Tglerr = 0x05,
        #[doc = "Device mode: SETUP data packet received."]
        Setuprcv = 0x06,
        #[doc = "Host mode: Channel halted (triggers an interrupt)."]
        Chlt = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl GrxstsrPktsts {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> GrxstsrPktsts {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for GrxstsrPktsts {
        #[inline(always)]
        fn from(val: u8) -> GrxstsrPktsts {
            GrxstsrPktsts::from_bits(val)
        }
    }
    impl From<GrxstsrPktsts> for u8 {
        #[inline(always)]
        fn from(val: GrxstsrPktsts) -> u8 {
            GrxstsrPktsts::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hbstlen {
        #[doc = "Single transfer."]
        Single = 0x0,
        #[doc = "Incrementing burst of unspecified length."]
        Incr = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "4-beat incrementing burst."]
        Incr4 = 0x03,
        _RESERVED_4 = 0x04,
        #[doc = "8-beat incrementing burst."]
        Incr8 = 0x05,
        _RESERVED_6 = 0x06,
        #[doc = "16-beat incrementing burst."]
        Incr16 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Hbstlen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hbstlen {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hbstlen {
        #[inline(always)]
        fn from(val: u8) -> Hbstlen {
            Hbstlen::from_bits(val)
        }
    }
    impl From<Hbstlen> for u8 {
        #[inline(always)]
        fn from(val: Hbstlen) -> u8 {
            Hbstlen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc0CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc0CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc0CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc0CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc0CharEptype {
            Hc0CharEptype::from_bits(val)
        }
    }
    impl From<Hc0CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc0CharEptype) -> u8 {
            Hc0CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc0TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc0TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc0TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc0TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc0TsizPid {
            Hc0TsizPid::from_bits(val)
        }
    }
    impl From<Hc0TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc0TsizPid) -> u8 {
            Hc0TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc10CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc10CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc10CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc10CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc10CharEptype {
            Hc10CharEptype::from_bits(val)
        }
    }
    impl From<Hc10CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc10CharEptype) -> u8 {
            Hc10CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc10TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc10TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc10TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc10TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc10TsizPid {
            Hc10TsizPid::from_bits(val)
        }
    }
    impl From<Hc10TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc10TsizPid) -> u8 {
            Hc10TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc11CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc11CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc11CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc11CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc11CharEptype {
            Hc11CharEptype::from_bits(val)
        }
    }
    impl From<Hc11CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc11CharEptype) -> u8 {
            Hc11CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc11TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc11TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc11TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc11TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc11TsizPid {
            Hc11TsizPid::from_bits(val)
        }
    }
    impl From<Hc11TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc11TsizPid) -> u8 {
            Hc11TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc12CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc12CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc12CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc12CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc12CharEptype {
            Hc12CharEptype::from_bits(val)
        }
    }
    impl From<Hc12CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc12CharEptype) -> u8 {
            Hc12CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc12TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc12TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc12TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc12TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc12TsizPid {
            Hc12TsizPid::from_bits(val)
        }
    }
    impl From<Hc12TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc12TsizPid) -> u8 {
            Hc12TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc13CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc13CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc13CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc13CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc13CharEptype {
            Hc13CharEptype::from_bits(val)
        }
    }
    impl From<Hc13CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc13CharEptype) -> u8 {
            Hc13CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc13TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc13TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc13TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc13TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc13TsizPid {
            Hc13TsizPid::from_bits(val)
        }
    }
    impl From<Hc13TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc13TsizPid) -> u8 {
            Hc13TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc1CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc1CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc1CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc1CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc1CharEptype {
            Hc1CharEptype::from_bits(val)
        }
    }
    impl From<Hc1CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc1CharEptype) -> u8 {
            Hc1CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc1TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc1TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc1TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc1TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc1TsizPid {
            Hc1TsizPid::from_bits(val)
        }
    }
    impl From<Hc1TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc1TsizPid) -> u8 {
            Hc1TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc2CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc2CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc2CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc2CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc2CharEptype {
            Hc2CharEptype::from_bits(val)
        }
    }
    impl From<Hc2CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc2CharEptype) -> u8 {
            Hc2CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc2TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc2TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc2TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc2TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc2TsizPid {
            Hc2TsizPid::from_bits(val)
        }
    }
    impl From<Hc2TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc2TsizPid) -> u8 {
            Hc2TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc3CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc3CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc3CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc3CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc3CharEptype {
            Hc3CharEptype::from_bits(val)
        }
    }
    impl From<Hc3CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc3CharEptype) -> u8 {
            Hc3CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc3TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc3TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc3TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc3TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc3TsizPid {
            Hc3TsizPid::from_bits(val)
        }
    }
    impl From<Hc3TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc3TsizPid) -> u8 {
            Hc3TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc4CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc4CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc4CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc4CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc4CharEptype {
            Hc4CharEptype::from_bits(val)
        }
    }
    impl From<Hc4CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc4CharEptype) -> u8 {
            Hc4CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc4TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc4TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc4TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc4TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc4TsizPid {
            Hc4TsizPid::from_bits(val)
        }
    }
    impl From<Hc4TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc4TsizPid) -> u8 {
            Hc4TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc5CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc5CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc5CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc5CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc5CharEptype {
            Hc5CharEptype::from_bits(val)
        }
    }
    impl From<Hc5CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc5CharEptype) -> u8 {
            Hc5CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc5TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc5TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc5TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc5TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc5TsizPid {
            Hc5TsizPid::from_bits(val)
        }
    }
    impl From<Hc5TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc5TsizPid) -> u8 {
            Hc5TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc6CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc6CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc6CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc6CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc6CharEptype {
            Hc6CharEptype::from_bits(val)
        }
    }
    impl From<Hc6CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc6CharEptype) -> u8 {
            Hc6CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc6TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc6TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc6TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc6TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc6TsizPid {
            Hc6TsizPid::from_bits(val)
        }
    }
    impl From<Hc6TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc6TsizPid) -> u8 {
            Hc6TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc7CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc7CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc7CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc7CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc7CharEptype {
            Hc7CharEptype::from_bits(val)
        }
    }
    impl From<Hc7CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc7CharEptype) -> u8 {
            Hc7CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc7TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc7TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc7TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc7TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc7TsizPid {
            Hc7TsizPid::from_bits(val)
        }
    }
    impl From<Hc7TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc7TsizPid) -> u8 {
            Hc7TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc8CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc8CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc8CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc8CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc8CharEptype {
            Hc8CharEptype::from_bits(val)
        }
    }
    impl From<Hc8CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc8CharEptype) -> u8 {
            Hc8CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc8TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc8TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc8TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc8TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc8TsizPid {
            Hc8TsizPid::from_bits(val)
        }
    }
    impl From<Hc8TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc8TsizPid) -> u8 {
            Hc8TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc9CharEptype {
        #[doc = "Control endpoint."]
        Control = 0x0,
        #[doc = "Isochronous endpoint."]
        Iso = 0x01,
        #[doc = "Bulk endpoint."]
        Bulk = 0x02,
        #[doc = "Interrupt endpoint."]
        Int = 0x03,
    }
    impl Hc9CharEptype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc9CharEptype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc9CharEptype {
        #[inline(always)]
        fn from(val: u8) -> Hc9CharEptype {
            Hc9CharEptype::from_bits(val)
        }
    }
    impl From<Hc9CharEptype> for u8 {
        #[inline(always)]
        fn from(val: Hc9CharEptype) -> u8 {
            Hc9CharEptype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hc9TsizPid {
        #[doc = "DATA0 PID."]
        Data0 = 0x0,
        #[doc = "DATA2 PID."]
        Data2 = 0x01,
        #[doc = "DATA1 PID."]
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control) PID."]
        Mdata = 0x03,
    }
    impl Hc9TsizPid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hc9TsizPid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hc9TsizPid {
        #[inline(always)]
        fn from(val: u8) -> Hc9TsizPid {
            Hc9TsizPid::from_bits(val)
        }
    }
    impl From<Hc9TsizPid> for u8 {
        #[inline(always)]
        fn from(val: Hc9TsizPid) -> u8 {
            Hc9TsizPid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Perfrint {
        #[doc = "80% of the frame interval."]
        _80pcnt = 0x0,
        #[doc = "85% of the frame interval."]
        _85pcnt = 0x01,
        #[doc = "90% of the frame interval."]
        _90pcnt = 0x02,
        #[doc = "95% of the frame interval."]
        _95pcnt = 0x03,
    }
    impl Perfrint {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Perfrint {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Perfrint {
        #[inline(always)]
        fn from(val: u8) -> Perfrint {
            Perfrint::from_bits(val)
        }
    }
    impl From<Perfrint> for u8 {
        #[inline(always)]
        fn from(val: Perfrint) -> u8 {
            Perfrint::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Prtspd {
        #[doc = "High speed."]
        Hs = 0x0,
        #[doc = "Full speed."]
        Fs = 0x01,
        #[doc = "Low speed."]
        Ls = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Prtspd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Prtspd {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Prtspd {
        #[inline(always)]
        fn from(val: u8) -> Prtspd {
            Prtspd::from_bits(val)
        }
    }
    impl From<Prtspd> for u8 {
        #[inline(always)]
        fn from(val: Prtspd) -> u8 {
            Prtspd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Prttstctl {
        #[doc = "Test mode disabled."]
        Disable = 0x0,
        #[doc = "Test_J mode."]
        J = 0x01,
        #[doc = "Test_K mode."]
        K = 0x02,
        #[doc = "Test_SE0_NAK mode."]
        Se0nak = 0x03,
        #[doc = "Test_Packet mode."]
        Packet = 0x04,
        #[doc = "Test_Force_Enable."]
        Force = 0x05,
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
    }
    impl Prttstctl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Prttstctl {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Prttstctl {
        #[inline(always)]
        fn from(val: u8) -> Prttstctl {
            Prttstctl::from_bits(val)
        }
    }
    impl From<Prttstctl> for u8 {
        #[inline(always)]
        fn from(val: Prttstctl) -> u8 {
            Prttstctl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Tstctl {
        #[doc = "Test mode disabled."]
        Disable = 0x0,
        #[doc = "Test_J mode."]
        J = 0x01,
        #[doc = "Test_K mode."]
        K = 0x02,
        #[doc = "Test_SE0_NAK mode."]
        Se0nak = 0x03,
        #[doc = "Test_Packet mode."]
        Packet = 0x04,
        #[doc = "Test_Force_Enable."]
        Force = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Tstctl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Tstctl {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Tstctl {
        #[inline(always)]
        fn from(val: u8) -> Tstctl {
            Tstctl::from_bits(val)
        }
    }
    impl From<Tstctl> for u8 {
        #[inline(always)]
        fn from(val: Tstctl) -> u8 {
            Tstctl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Txfnum {
        #[doc = "Host mode: Non-periodic TxFIFO flush. Device: Tx FIFO 0 flush."]
        F0 = 0x0,
        #[doc = "Host mode: Periodic TxFIFO flush. Device: TXFIFO 1 flush."]
        F1 = 0x01,
        #[doc = "Device mode: TXFIFO 2 flush."]
        F2 = 0x02,
        #[doc = "Device mode: TXFIFO 3 flush."]
        F3 = 0x03,
        #[doc = "Device mode: TXFIFO 4 flush."]
        F4 = 0x04,
        #[doc = "Device mode: TXFIFO 5 flush."]
        F5 = 0x05,
        #[doc = "Device mode: TXFIFO 6 flush."]
        F6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Flush all the transmit FIFOs in device or host mode."]
        Fall = 0x10,
        _RESERVED_11 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
    }
    impl Txfnum {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Txfnum {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Txfnum {
        #[inline(always)]
        fn from(val: u8) -> Txfnum {
            Txfnum::from_bits(val)
        }
    }
    impl From<Txfnum> for u8 {
        #[inline(always)]
        fn from(val: Txfnum) -> u8 {
            Txfnum::to_bits(val)
        }
    }
}
