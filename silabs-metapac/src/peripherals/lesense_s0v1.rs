#[doc = "LESENSE peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lesense {
    ptr: *mut u8,
}
unsafe impl Send for Lesense {}
unsafe impl Sync for Lesense {}
impl Lesense {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Control Register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Timing Control Register."]
    #[inline(always)]
    pub const fn timctrl(self) -> crate::common::Reg<regs::Timctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Peripheral Control Register."]
    #[inline(always)]
    pub const fn perctrl(self) -> crate::common::Reg<regs::Perctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Decoder control Register."]
    #[inline(always)]
    pub const fn decctrl(self) -> crate::common::Reg<regs::Decctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Bias Control Register."]
    #[inline(always)]
    pub const fn biasctrl(self) -> crate::common::Reg<regs::Biasctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Channel enable Register."]
    #[inline(always)]
    pub const fn chen(self) -> crate::common::Reg<regs::Chen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Scan result register."]
    #[inline(always)]
    pub const fn scanres(self) -> crate::common::Reg<regs::Scanres, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Result buffer pointers."]
    #[inline(always)]
    pub const fn ptr(self) -> crate::common::Reg<regs::Ptr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Result buffer data register."]
    #[inline(always)]
    pub const fn bufdata(self) -> crate::common::Reg<regs::Bufdata, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Current channel index."]
    #[inline(always)]
    pub const fn curch(self) -> crate::common::Reg<regs::Curch, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Current decoder state."]
    #[inline(always)]
    pub const fn decstate(self) -> crate::common::Reg<regs::Decstate, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Decoder input register."]
    #[inline(always)]
    pub const fn sensorstate(self) -> crate::common::Reg<regs::Sensorstate, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "GPIO Idle phase configuration."]
    #[inline(always)]
    pub const fn idleconf(self) -> crate::common::Reg<regs::Idleconf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Alternative excite pin configuration."]
    #[inline(always)]
    pub const fn altexconf(self) -> crate::common::Reg<regs::Altexconf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Synchronization Busy Register."]
    #[inline(always)]
    pub const fn syncbusy(self) -> crate::common::Reg<regs::Syncbusy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "LESENSE RAM power-down register."]
    #[inline(always)]
    pub const fn powerdown(self) -> crate::common::Reg<regs::Powerdown, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st0_tconfa(self) -> crate::common::Reg<regs::St0Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st0_tconfb(self) -> crate::common::Reg<regs::St0Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st1_tconfa(self) -> crate::common::Reg<regs::St1Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0208usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st1_tconfb(self) -> crate::common::Reg<regs::St1Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x020cusize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st2_tconfa(self) -> crate::common::Reg<regs::St2Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0210usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st2_tconfb(self) -> crate::common::Reg<regs::St2Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0214usize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st3_tconfa(self) -> crate::common::Reg<regs::St3Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0218usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st3_tconfb(self) -> crate::common::Reg<regs::St3Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x021cusize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st4_tconfa(self) -> crate::common::Reg<regs::St4Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0220usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st4_tconfb(self) -> crate::common::Reg<regs::St4Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0224usize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st5_tconfa(self) -> crate::common::Reg<regs::St5Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0228usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st5_tconfb(self) -> crate::common::Reg<regs::St5Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x022cusize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st6_tconfa(self) -> crate::common::Reg<regs::St6Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0230usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st6_tconfb(self) -> crate::common::Reg<regs::St6Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0234usize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st7_tconfa(self) -> crate::common::Reg<regs::St7Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0238usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st7_tconfb(self) -> crate::common::Reg<regs::St7Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x023cusize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st8_tconfa(self) -> crate::common::Reg<regs::St8Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0240usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st8_tconfb(self) -> crate::common::Reg<regs::St8Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0244usize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st9_tconfa(self) -> crate::common::Reg<regs::St9Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0248usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st9_tconfb(self) -> crate::common::Reg<regs::St9Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x024cusize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st10_tconfa(self) -> crate::common::Reg<regs::St10Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0250usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st10_tconfb(self) -> crate::common::Reg<regs::St10Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0254usize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st11_tconfa(self) -> crate::common::Reg<regs::St11Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0258usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st11_tconfb(self) -> crate::common::Reg<regs::St11Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x025cusize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st12_tconfa(self) -> crate::common::Reg<regs::St12Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0260usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st12_tconfb(self) -> crate::common::Reg<regs::St12Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0264usize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st13_tconfa(self) -> crate::common::Reg<regs::St13Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0268usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st13_tconfb(self) -> crate::common::Reg<regs::St13Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x026cusize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st14_tconfa(self) -> crate::common::Reg<regs::St14Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0270usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st14_tconfb(self) -> crate::common::Reg<regs::St14Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0274usize) as _) }
    }
    #[doc = "State transition configuration A."]
    #[inline(always)]
    pub const fn st15_tconfa(self) -> crate::common::Reg<regs::St15Tconfa, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0278usize) as _) }
    }
    #[doc = "State transition configuration B."]
    #[inline(always)]
    pub const fn st15_tconfb(self) -> crate::common::Reg<regs::St15Tconfb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x027cusize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf0_data(self) -> crate::common::Reg<regs::Buf0Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0280usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf1_data(self) -> crate::common::Reg<regs::Buf1Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0284usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf2_data(self) -> crate::common::Reg<regs::Buf2Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0288usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf3_data(self) -> crate::common::Reg<regs::Buf3Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x028cusize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf4_data(self) -> crate::common::Reg<regs::Buf4Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0290usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf5_data(self) -> crate::common::Reg<regs::Buf5Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0294usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf6_data(self) -> crate::common::Reg<regs::Buf6Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0298usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf7_data(self) -> crate::common::Reg<regs::Buf7Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x029cusize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf8_data(self) -> crate::common::Reg<regs::Buf8Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a0usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf9_data(self) -> crate::common::Reg<regs::Buf9Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a4usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf10_data(self) -> crate::common::Reg<regs::Buf10Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a8usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf11_data(self) -> crate::common::Reg<regs::Buf11Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02acusize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf12_data(self) -> crate::common::Reg<regs::Buf12Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b0usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf13_data(self) -> crate::common::Reg<regs::Buf13Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b4usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf14_data(self) -> crate::common::Reg<regs::Buf14Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b8usize) as _) }
    }
    #[doc = "Scan results."]
    #[inline(always)]
    pub const fn buf15_data(self) -> crate::common::Reg<regs::Buf15Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02bcusize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch0_timing(self) -> crate::common::Reg<regs::Ch0Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02c0usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch0_interact(self) -> crate::common::Reg<regs::Ch0Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02c4usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch0_eval(self) -> crate::common::Reg<regs::Ch0Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02c8usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch1_timing(self) -> crate::common::Reg<regs::Ch1Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02d0usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch1_interact(self) -> crate::common::Reg<regs::Ch1Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02d4usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch1_eval(self) -> crate::common::Reg<regs::Ch1Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02d8usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch2_timing(self) -> crate::common::Reg<regs::Ch2Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e0usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch2_interact(self) -> crate::common::Reg<regs::Ch2Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e4usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch2_eval(self) -> crate::common::Reg<regs::Ch2Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e8usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch3_timing(self) -> crate::common::Reg<regs::Ch3Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f0usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch3_interact(self) -> crate::common::Reg<regs::Ch3Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f4usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch3_eval(self) -> crate::common::Reg<regs::Ch3Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f8usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch4_timing(self) -> crate::common::Reg<regs::Ch4Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0300usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch4_interact(self) -> crate::common::Reg<regs::Ch4Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0304usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch4_eval(self) -> crate::common::Reg<regs::Ch4Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0308usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch5_timing(self) -> crate::common::Reg<regs::Ch5Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0310usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch5_interact(self) -> crate::common::Reg<regs::Ch5Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0314usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch5_eval(self) -> crate::common::Reg<regs::Ch5Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0318usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch6_timing(self) -> crate::common::Reg<regs::Ch6Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0320usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch6_interact(self) -> crate::common::Reg<regs::Ch6Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0324usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch6_eval(self) -> crate::common::Reg<regs::Ch6Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0328usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch7_timing(self) -> crate::common::Reg<regs::Ch7Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0330usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch7_interact(self) -> crate::common::Reg<regs::Ch7Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0334usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch7_eval(self) -> crate::common::Reg<regs::Ch7Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0338usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch8_timing(self) -> crate::common::Reg<regs::Ch8Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0340usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch8_interact(self) -> crate::common::Reg<regs::Ch8Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0344usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch8_eval(self) -> crate::common::Reg<regs::Ch8Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0348usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch9_timing(self) -> crate::common::Reg<regs::Ch9Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0350usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch9_interact(self) -> crate::common::Reg<regs::Ch9Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0354usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch9_eval(self) -> crate::common::Reg<regs::Ch9Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0358usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch10_timing(self) -> crate::common::Reg<regs::Ch10Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0360usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch10_interact(self) -> crate::common::Reg<regs::Ch10Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0364usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch10_eval(self) -> crate::common::Reg<regs::Ch10Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0368usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch11_timing(self) -> crate::common::Reg<regs::Ch11Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0370usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch11_interact(self) -> crate::common::Reg<regs::Ch11Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0374usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch11_eval(self) -> crate::common::Reg<regs::Ch11Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0378usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch12_timing(self) -> crate::common::Reg<regs::Ch12Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0380usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch12_interact(self) -> crate::common::Reg<regs::Ch12Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0384usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch12_eval(self) -> crate::common::Reg<regs::Ch12Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0388usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch13_timing(self) -> crate::common::Reg<regs::Ch13Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0390usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch13_interact(self) -> crate::common::Reg<regs::Ch13Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0394usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch13_eval(self) -> crate::common::Reg<regs::Ch13Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0398usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch14_timing(self) -> crate::common::Reg<regs::Ch14Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a0usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch14_interact(self) -> crate::common::Reg<regs::Ch14Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a4usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch14_eval(self) -> crate::common::Reg<regs::Ch14Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a8usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch15_timing(self) -> crate::common::Reg<regs::Ch15Timing, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b0usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch15_interact(self) -> crate::common::Reg<regs::Ch15Interact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b4usize) as _) }
    }
    #[doc = "Scan configuration."]
    #[inline(always)]
    pub const fn ch15_eval(self) -> crate::common::Reg<regs::Ch15Eval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b8usize) as _) }
    }
}
pub mod regs {
    #[doc = "Alternative excite pin configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Altexconf(pub u32);
    impl Altexconf {
        #[doc = "ALTEX0 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn idleconf0(&self) -> super::vals::Idleconf0 {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Idleconf0::from_bits(val as u8)
        }
        #[doc = "ALTEX0 idle phase configuration."]
        #[inline(always)]
        pub const fn set_idleconf0(&mut self, val: super::vals::Idleconf0) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "ALTEX1 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn idleconf1(&self) -> super::vals::Idleconf1 {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Idleconf1::from_bits(val as u8)
        }
        #[doc = "ALTEX1 idle phase configuration."]
        #[inline(always)]
        pub const fn set_idleconf1(&mut self, val: super::vals::Idleconf1) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "ALTEX2 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn idleconf2(&self) -> super::vals::Idleconf2 {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Idleconf2::from_bits(val as u8)
        }
        #[doc = "ALTEX2 idle phase configuration."]
        #[inline(always)]
        pub const fn set_idleconf2(&mut self, val: super::vals::Idleconf2) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "ALTEX3 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn idleconf3(&self) -> super::vals::Idleconf3 {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Idleconf3::from_bits(val as u8)
        }
        #[doc = "ALTEX3 idle phase configuration."]
        #[inline(always)]
        pub const fn set_idleconf3(&mut self, val: super::vals::Idleconf3) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "ALTEX4 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn idleconf4(&self) -> super::vals::Idleconf4 {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Idleconf4::from_bits(val as u8)
        }
        #[doc = "ALTEX4 idle phase configuration."]
        #[inline(always)]
        pub const fn set_idleconf4(&mut self, val: super::vals::Idleconf4) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "ALTEX5 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn idleconf5(&self) -> super::vals::Idleconf5 {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Idleconf5::from_bits(val as u8)
        }
        #[doc = "ALTEX5 idle phase configuration."]
        #[inline(always)]
        pub const fn set_idleconf5(&mut self, val: super::vals::Idleconf5) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "ALTEX6 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn idleconf6(&self) -> super::vals::Idleconf6 {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Idleconf6::from_bits(val as u8)
        }
        #[doc = "ALTEX6 idle phase configuration."]
        #[inline(always)]
        pub const fn set_idleconf6(&mut self, val: super::vals::Idleconf6) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "ALTEX7 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn idleconf7(&self) -> super::vals::Idleconf7 {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Idleconf7::from_bits(val as u8)
        }
        #[doc = "ALTEX7 idle phase configuration."]
        #[inline(always)]
        pub const fn set_idleconf7(&mut self, val: super::vals::Idleconf7) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "ALTEX0 always excite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aex0(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX0 always excite enable."]
        #[inline(always)]
        pub const fn set_aex0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "ALTEX1 always excite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aex1(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX1 always excite enable."]
        #[inline(always)]
        pub const fn set_aex1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "ALTEX2 always excite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aex2(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX2 always excite enable."]
        #[inline(always)]
        pub const fn set_aex2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ALTEX3 always excite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aex3(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX3 always excite enable."]
        #[inline(always)]
        pub const fn set_aex3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "ALTEX4 always excite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aex4(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX4 always excite enable."]
        #[inline(always)]
        pub const fn set_aex4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "ALTEX5 always excite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aex5(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX5 always excite enable."]
        #[inline(always)]
        pub const fn set_aex5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "ALTEX6 always excite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aex6(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX6 always excite enable."]
        #[inline(always)]
        pub const fn set_aex6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "ALTEX7 always excite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aex7(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX7 always excite enable."]
        #[inline(always)]
        pub const fn set_aex7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Altexconf {
        #[inline(always)]
        fn default() -> Altexconf {
            Altexconf(0)
        }
    }
    impl core::fmt::Debug for Altexconf {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Altexconf")
                .field("idleconf0", &self.idleconf0())
                .field("idleconf1", &self.idleconf1())
                .field("idleconf2", &self.idleconf2())
                .field("idleconf3", &self.idleconf3())
                .field("idleconf4", &self.idleconf4())
                .field("idleconf5", &self.idleconf5())
                .field("idleconf6", &self.idleconf6())
                .field("idleconf7", &self.idleconf7())
                .field("aex0", &self.aex0())
                .field("aex1", &self.aex1())
                .field("aex2", &self.aex2())
                .field("aex3", &self.aex3())
                .field("aex4", &self.aex4())
                .field("aex5", &self.aex5())
                .field("aex6", &self.aex6())
                .field("aex7", &self.aex7())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Altexconf {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Altexconf {{ idleconf0: {:?}, idleconf1: {:?}, idleconf2: {:?}, idleconf3: {:?}, idleconf4: {:?}, idleconf5: {:?}, idleconf6: {:?}, idleconf7: {:?}, aex0: {=bool:?}, aex1: {=bool:?}, aex2: {=bool:?}, aex3: {=bool:?}, aex4: {=bool:?}, aex5: {=bool:?}, aex6: {=bool:?}, aex7: {=bool:?} }}",
                self.idleconf0(),
                self.idleconf1(),
                self.idleconf2(),
                self.idleconf3(),
                self.idleconf4(),
                self.idleconf5(),
                self.idleconf6(),
                self.idleconf7(),
                self.aex0(),
                self.aex1(),
                self.aex2(),
                self.aex3(),
                self.aex4(),
                self.aex5(),
                self.aex6(),
                self.aex7()
            )
        }
    }
    #[doc = "Bias Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Biasctrl(pub u32);
    impl Biasctrl {
        #[doc = "Select bias mode."]
        #[must_use]
        #[inline(always)]
        pub const fn biasmode(&self) -> super::vals::Biasmode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Biasmode::from_bits(val as u8)
        }
        #[doc = "Select bias mode."]
        #[inline(always)]
        pub const fn set_biasmode(&mut self, val: super::vals::Biasmode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
    }
    impl Default for Biasctrl {
        #[inline(always)]
        fn default() -> Biasctrl {
            Biasctrl(0)
        }
    }
    impl core::fmt::Debug for Biasctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Biasctrl").field("biasmode", &self.biasmode()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Biasctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Biasctrl {{ biasmode: {:?} }}", self.biasmode())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf0Data(pub u32);
    impl Buf0Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf0Data {
        #[inline(always)]
        fn default() -> Buf0Data {
            Buf0Data(0)
        }
    }
    impl core::fmt::Debug for Buf0Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf0Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf0Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf0Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf10Data(pub u32);
    impl Buf10Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf10Data {
        #[inline(always)]
        fn default() -> Buf10Data {
            Buf10Data(0)
        }
    }
    impl core::fmt::Debug for Buf10Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf10Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf10Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf10Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf11Data(pub u32);
    impl Buf11Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf11Data {
        #[inline(always)]
        fn default() -> Buf11Data {
            Buf11Data(0)
        }
    }
    impl core::fmt::Debug for Buf11Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf11Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf11Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf11Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf12Data(pub u32);
    impl Buf12Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf12Data {
        #[inline(always)]
        fn default() -> Buf12Data {
            Buf12Data(0)
        }
    }
    impl core::fmt::Debug for Buf12Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf12Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf12Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf12Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf13Data(pub u32);
    impl Buf13Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf13Data {
        #[inline(always)]
        fn default() -> Buf13Data {
            Buf13Data(0)
        }
    }
    impl core::fmt::Debug for Buf13Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf13Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf13Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf13Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf14Data(pub u32);
    impl Buf14Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf14Data {
        #[inline(always)]
        fn default() -> Buf14Data {
            Buf14Data(0)
        }
    }
    impl core::fmt::Debug for Buf14Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf14Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf14Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf14Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf15Data(pub u32);
    impl Buf15Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf15Data {
        #[inline(always)]
        fn default() -> Buf15Data {
            Buf15Data(0)
        }
    }
    impl core::fmt::Debug for Buf15Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf15Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf15Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf15Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf1Data(pub u32);
    impl Buf1Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf1Data {
        #[inline(always)]
        fn default() -> Buf1Data {
            Buf1Data(0)
        }
    }
    impl core::fmt::Debug for Buf1Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf1Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf1Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf1Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf2Data(pub u32);
    impl Buf2Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf2Data {
        #[inline(always)]
        fn default() -> Buf2Data {
            Buf2Data(0)
        }
    }
    impl core::fmt::Debug for Buf2Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf2Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf2Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf2Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf3Data(pub u32);
    impl Buf3Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf3Data {
        #[inline(always)]
        fn default() -> Buf3Data {
            Buf3Data(0)
        }
    }
    impl core::fmt::Debug for Buf3Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf3Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf3Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf3Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf4Data(pub u32);
    impl Buf4Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf4Data {
        #[inline(always)]
        fn default() -> Buf4Data {
            Buf4Data(0)
        }
    }
    impl core::fmt::Debug for Buf4Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf4Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf4Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf4Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf5Data(pub u32);
    impl Buf5Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf5Data {
        #[inline(always)]
        fn default() -> Buf5Data {
            Buf5Data(0)
        }
    }
    impl core::fmt::Debug for Buf5Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf5Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf5Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf5Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf6Data(pub u32);
    impl Buf6Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf6Data {
        #[inline(always)]
        fn default() -> Buf6Data {
            Buf6Data(0)
        }
    }
    impl core::fmt::Debug for Buf6Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf6Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf6Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf6Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf7Data(pub u32);
    impl Buf7Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf7Data {
        #[inline(always)]
        fn default() -> Buf7Data {
            Buf7Data(0)
        }
    }
    impl core::fmt::Debug for Buf7Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf7Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf7Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf7Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf8Data(pub u32);
    impl Buf8Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf8Data {
        #[inline(always)]
        fn default() -> Buf8Data {
            Buf8Data(0)
        }
    }
    impl core::fmt::Debug for Buf8Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf8Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf8Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf8Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Scan results."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf9Data(pub u32);
    impl Buf9Data {
        #[doc = "Scan result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan result buffer."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Buf9Data {
        #[inline(always)]
        fn default() -> Buf9Data {
            Buf9Data(0)
        }
    }
    impl core::fmt::Debug for Buf9Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buf9Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buf9Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Buf9Data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Result buffer data register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bufdata(pub u32);
    impl Bufdata {
        #[doc = "Result data."]
        #[must_use]
        #[inline(always)]
        pub const fn bufdata(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Result data."]
        #[inline(always)]
        pub const fn set_bufdata(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Bufdata {
        #[inline(always)]
        fn default() -> Bufdata {
            Bufdata(0)
        }
    }
    impl core::fmt::Debug for Bufdata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bufdata").field("bufdata", &self.bufdata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bufdata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Bufdata {{ bufdata: {=u16:?} }}", self.bufdata())
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch0Eval(pub u32);
    impl Ch0Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch0Eval {
        #[inline(always)]
        fn default() -> Ch0Eval {
            Ch0Eval(0)
        }
    }
    impl core::fmt::Debug for Ch0Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch0Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch0Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch0Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch0Interact(pub u32);
    impl Ch0Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch0InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch0InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch0InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch0InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch0InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch0InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch0Interact {
        #[inline(always)]
        fn default() -> Ch0Interact {
            Ch0Interact(0)
        }
    }
    impl core::fmt::Debug for Ch0Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch0Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch0Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch0Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch0Timing(pub u32);
    impl Ch0Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch0Timing {
        #[inline(always)]
        fn default() -> Ch0Timing {
            Ch0Timing(0)
        }
    }
    impl core::fmt::Debug for Ch0Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch0Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch0Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch0Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch10Eval(pub u32);
    impl Ch10Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch10Eval {
        #[inline(always)]
        fn default() -> Ch10Eval {
            Ch10Eval(0)
        }
    }
    impl core::fmt::Debug for Ch10Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch10Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch10Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch10Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch10Interact(pub u32);
    impl Ch10Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch10InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch10InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch10InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch10InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch10InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch10InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch10Interact {
        #[inline(always)]
        fn default() -> Ch10Interact {
            Ch10Interact(0)
        }
    }
    impl core::fmt::Debug for Ch10Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch10Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch10Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch10Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch10Timing(pub u32);
    impl Ch10Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch10Timing {
        #[inline(always)]
        fn default() -> Ch10Timing {
            Ch10Timing(0)
        }
    }
    impl core::fmt::Debug for Ch10Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch10Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch10Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch10Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch11Eval(pub u32);
    impl Ch11Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch11Eval {
        #[inline(always)]
        fn default() -> Ch11Eval {
            Ch11Eval(0)
        }
    }
    impl core::fmt::Debug for Ch11Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch11Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch11Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch11Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch11Interact(pub u32);
    impl Ch11Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch11InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch11InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch11InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch11InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch11InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch11InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch11Interact {
        #[inline(always)]
        fn default() -> Ch11Interact {
            Ch11Interact(0)
        }
    }
    impl core::fmt::Debug for Ch11Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch11Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch11Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch11Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch11Timing(pub u32);
    impl Ch11Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch11Timing {
        #[inline(always)]
        fn default() -> Ch11Timing {
            Ch11Timing(0)
        }
    }
    impl core::fmt::Debug for Ch11Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch11Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch11Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch11Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch12Eval(pub u32);
    impl Ch12Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch12Eval {
        #[inline(always)]
        fn default() -> Ch12Eval {
            Ch12Eval(0)
        }
    }
    impl core::fmt::Debug for Ch12Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch12Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch12Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch12Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch12Interact(pub u32);
    impl Ch12Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch12InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch12InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch12InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch12InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch12InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch12InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch12Interact {
        #[inline(always)]
        fn default() -> Ch12Interact {
            Ch12Interact(0)
        }
    }
    impl core::fmt::Debug for Ch12Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch12Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch12Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch12Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch12Timing(pub u32);
    impl Ch12Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch12Timing {
        #[inline(always)]
        fn default() -> Ch12Timing {
            Ch12Timing(0)
        }
    }
    impl core::fmt::Debug for Ch12Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch12Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch12Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch12Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch13Eval(pub u32);
    impl Ch13Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch13Eval {
        #[inline(always)]
        fn default() -> Ch13Eval {
            Ch13Eval(0)
        }
    }
    impl core::fmt::Debug for Ch13Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch13Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch13Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch13Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch13Interact(pub u32);
    impl Ch13Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch13InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch13InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch13InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch13InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch13InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch13InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch13Interact {
        #[inline(always)]
        fn default() -> Ch13Interact {
            Ch13Interact(0)
        }
    }
    impl core::fmt::Debug for Ch13Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch13Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch13Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch13Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch13Timing(pub u32);
    impl Ch13Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch13Timing {
        #[inline(always)]
        fn default() -> Ch13Timing {
            Ch13Timing(0)
        }
    }
    impl core::fmt::Debug for Ch13Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch13Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch13Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch13Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch14Eval(pub u32);
    impl Ch14Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch14Eval {
        #[inline(always)]
        fn default() -> Ch14Eval {
            Ch14Eval(0)
        }
    }
    impl core::fmt::Debug for Ch14Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch14Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch14Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch14Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch14Interact(pub u32);
    impl Ch14Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch14InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch14InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch14InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch14InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch14InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch14InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch14Interact {
        #[inline(always)]
        fn default() -> Ch14Interact {
            Ch14Interact(0)
        }
    }
    impl core::fmt::Debug for Ch14Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch14Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch14Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch14Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch14Timing(pub u32);
    impl Ch14Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch14Timing {
        #[inline(always)]
        fn default() -> Ch14Timing {
            Ch14Timing(0)
        }
    }
    impl core::fmt::Debug for Ch14Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch14Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch14Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch14Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch15Eval(pub u32);
    impl Ch15Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch15Eval {
        #[inline(always)]
        fn default() -> Ch15Eval {
            Ch15Eval(0)
        }
    }
    impl core::fmt::Debug for Ch15Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch15Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch15Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch15Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch15Interact(pub u32);
    impl Ch15Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch15InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch15InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch15InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch15InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch15InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch15InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch15Interact {
        #[inline(always)]
        fn default() -> Ch15Interact {
            Ch15Interact(0)
        }
    }
    impl core::fmt::Debug for Ch15Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch15Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch15Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch15Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch15Timing(pub u32);
    impl Ch15Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch15Timing {
        #[inline(always)]
        fn default() -> Ch15Timing {
            Ch15Timing(0)
        }
    }
    impl core::fmt::Debug for Ch15Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch15Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch15Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch15Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch1Eval(pub u32);
    impl Ch1Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch1Eval {
        #[inline(always)]
        fn default() -> Ch1Eval {
            Ch1Eval(0)
        }
    }
    impl core::fmt::Debug for Ch1Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch1Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch1Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch1Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch1Interact(pub u32);
    impl Ch1Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch1InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch1InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch1InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch1InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch1InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch1InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch1Interact {
        #[inline(always)]
        fn default() -> Ch1Interact {
            Ch1Interact(0)
        }
    }
    impl core::fmt::Debug for Ch1Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch1Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch1Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch1Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch1Timing(pub u32);
    impl Ch1Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch1Timing {
        #[inline(always)]
        fn default() -> Ch1Timing {
            Ch1Timing(0)
        }
    }
    impl core::fmt::Debug for Ch1Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch1Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch1Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch1Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch2Eval(pub u32);
    impl Ch2Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch2Eval {
        #[inline(always)]
        fn default() -> Ch2Eval {
            Ch2Eval(0)
        }
    }
    impl core::fmt::Debug for Ch2Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch2Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch2Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch2Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch2Interact(pub u32);
    impl Ch2Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch2InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch2InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch2InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch2InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch2InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch2InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch2Interact {
        #[inline(always)]
        fn default() -> Ch2Interact {
            Ch2Interact(0)
        }
    }
    impl core::fmt::Debug for Ch2Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch2Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch2Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch2Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch2Timing(pub u32);
    impl Ch2Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch2Timing {
        #[inline(always)]
        fn default() -> Ch2Timing {
            Ch2Timing(0)
        }
    }
    impl core::fmt::Debug for Ch2Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch2Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch2Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch2Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch3Eval(pub u32);
    impl Ch3Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch3Eval {
        #[inline(always)]
        fn default() -> Ch3Eval {
            Ch3Eval(0)
        }
    }
    impl core::fmt::Debug for Ch3Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch3Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch3Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch3Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch3Interact(pub u32);
    impl Ch3Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch3InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch3InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch3InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch3InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch3InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch3InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch3Interact {
        #[inline(always)]
        fn default() -> Ch3Interact {
            Ch3Interact(0)
        }
    }
    impl core::fmt::Debug for Ch3Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch3Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch3Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch3Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch3Timing(pub u32);
    impl Ch3Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch3Timing {
        #[inline(always)]
        fn default() -> Ch3Timing {
            Ch3Timing(0)
        }
    }
    impl core::fmt::Debug for Ch3Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch3Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch3Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch3Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch4Eval(pub u32);
    impl Ch4Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch4Eval {
        #[inline(always)]
        fn default() -> Ch4Eval {
            Ch4Eval(0)
        }
    }
    impl core::fmt::Debug for Ch4Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch4Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch4Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch4Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch4Interact(pub u32);
    impl Ch4Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch4InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch4InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch4InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch4InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch4InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch4InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch4Interact {
        #[inline(always)]
        fn default() -> Ch4Interact {
            Ch4Interact(0)
        }
    }
    impl core::fmt::Debug for Ch4Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch4Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch4Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch4Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch4Timing(pub u32);
    impl Ch4Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch4Timing {
        #[inline(always)]
        fn default() -> Ch4Timing {
            Ch4Timing(0)
        }
    }
    impl core::fmt::Debug for Ch4Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch4Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch4Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch4Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch5Eval(pub u32);
    impl Ch5Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch5Eval {
        #[inline(always)]
        fn default() -> Ch5Eval {
            Ch5Eval(0)
        }
    }
    impl core::fmt::Debug for Ch5Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch5Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch5Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch5Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch5Interact(pub u32);
    impl Ch5Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch5InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch5InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch5InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch5InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch5InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch5InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch5Interact {
        #[inline(always)]
        fn default() -> Ch5Interact {
            Ch5Interact(0)
        }
    }
    impl core::fmt::Debug for Ch5Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch5Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch5Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch5Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch5Timing(pub u32);
    impl Ch5Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch5Timing {
        #[inline(always)]
        fn default() -> Ch5Timing {
            Ch5Timing(0)
        }
    }
    impl core::fmt::Debug for Ch5Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch5Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch5Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch5Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch6Eval(pub u32);
    impl Ch6Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch6Eval {
        #[inline(always)]
        fn default() -> Ch6Eval {
            Ch6Eval(0)
        }
    }
    impl core::fmt::Debug for Ch6Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch6Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch6Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch6Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch6Interact(pub u32);
    impl Ch6Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch6InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch6InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch6InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch6InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch6InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch6InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch6Interact {
        #[inline(always)]
        fn default() -> Ch6Interact {
            Ch6Interact(0)
        }
    }
    impl core::fmt::Debug for Ch6Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch6Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch6Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch6Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch6Timing(pub u32);
    impl Ch6Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch6Timing {
        #[inline(always)]
        fn default() -> Ch6Timing {
            Ch6Timing(0)
        }
    }
    impl core::fmt::Debug for Ch6Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch6Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch6Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch6Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch7Eval(pub u32);
    impl Ch7Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch7Eval {
        #[inline(always)]
        fn default() -> Ch7Eval {
            Ch7Eval(0)
        }
    }
    impl core::fmt::Debug for Ch7Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch7Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch7Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch7Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch7Interact(pub u32);
    impl Ch7Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch7InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch7InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch7InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch7InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch7InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch7InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch7Interact {
        #[inline(always)]
        fn default() -> Ch7Interact {
            Ch7Interact(0)
        }
    }
    impl core::fmt::Debug for Ch7Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch7Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch7Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch7Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch7Timing(pub u32);
    impl Ch7Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch7Timing {
        #[inline(always)]
        fn default() -> Ch7Timing {
            Ch7Timing(0)
        }
    }
    impl core::fmt::Debug for Ch7Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch7Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch7Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch7Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch8Eval(pub u32);
    impl Ch8Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch8Eval {
        #[inline(always)]
        fn default() -> Ch8Eval {
            Ch8Eval(0)
        }
    }
    impl core::fmt::Debug for Ch8Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch8Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch8Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch8Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch8Interact(pub u32);
    impl Ch8Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch8InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch8InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch8InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch8InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch8InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch8InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch8Interact {
        #[inline(always)]
        fn default() -> Ch8Interact {
            Ch8Interact(0)
        }
    }
    impl core::fmt::Debug for Ch8Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch8Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch8Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch8Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch8Timing(pub u32);
    impl Ch8Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch8Timing {
        #[inline(always)]
        fn default() -> Ch8Timing {
            Ch8Timing(0)
        }
    }
    impl core::fmt::Debug for Ch8Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch8Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch8Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch8Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch9Eval(pub u32);
    impl Ch9Eval {
        #[doc = "Decision threshold for counter."]
        #[must_use]
        #[inline(always)]
        pub const fn compthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Decision threshold for counter."]
        #[inline(always)]
        pub const fn set_compthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Select mode for counter comparison."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Select mode for counter comparison."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Send result to decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Send result to decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select if counter result should be stored."]
        #[must_use]
        #[inline(always)]
        pub const fn strsample(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select if counter result should be stored."]
        #[inline(always)]
        pub const fn set_strsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable inversion of result."]
        #[must_use]
        #[inline(always)]
        pub const fn scanresinv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable inversion of result."]
        #[inline(always)]
        pub const fn set_scanresinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch9Eval {
        #[inline(always)]
        fn default() -> Ch9Eval {
            Ch9Eval(0)
        }
    }
    impl core::fmt::Debug for Ch9Eval {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch9Eval")
                .field("compthres", &self.compthres())
                .field("comp", &self.comp())
                .field("decode", &self.decode())
                .field("strsample", &self.strsample())
                .field("scanresinv", &self.scanresinv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch9Eval {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch9Eval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {=bool:?}, scanresinv: {=bool:?} }}",
                self.compthres(),
                self.comp(),
                self.decode(),
                self.strsample(),
                self.scanresinv()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch9Interact(pub u32);
    impl Ch9Interact {
        #[doc = "Set ACMP threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpthres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Set ACMP threshold."]
        #[inline(always)]
        pub const fn set_acmpthres(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Select sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sample(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Select sample mode."]
        #[inline(always)]
        pub const fn set_sample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enable interrupt generation."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> super::vals::Ch9InteractSetif {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Ch9InteractSetif::from_bits(val as u8)
        }
        #[doc = "Enable interrupt generation."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: super::vals::Ch9InteractSetif) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Set GPIO mode."]
        #[must_use]
        #[inline(always)]
        pub const fn exmode(&self) -> super::vals::Ch9InteractExmode {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Ch9InteractExmode::from_bits(val as u8)
        }
        #[doc = "Set GPIO mode."]
        #[inline(always)]
        pub const fn set_exmode(&mut self, val: super::vals::Ch9InteractExmode) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Select clock used for excitation timing."]
        #[must_use]
        #[inline(always)]
        pub const fn exclk(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for excitation timing."]
        #[inline(always)]
        pub const fn set_exclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampleclk(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Select clock used for timing of sample delay."]
        #[inline(always)]
        pub const fn set_sampleclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Use alternative excite pin."]
        #[must_use]
        #[inline(always)]
        pub const fn altex(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Use alternative excite pin."]
        #[inline(always)]
        pub const fn set_altex(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Ch9Interact {
        #[inline(always)]
        fn default() -> Ch9Interact {
            Ch9Interact(0)
        }
    }
    impl core::fmt::Debug for Ch9Interact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch9Interact")
                .field("acmpthres", &self.acmpthres())
                .field("sample", &self.sample())
                .field("setif", &self.setif())
                .field("exmode", &self.exmode())
                .field("exclk", &self.exclk())
                .field("sampleclk", &self.sampleclk())
                .field("altex", &self.altex())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch9Interact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch9Interact {{ acmpthres: {=u16:?}, sample: {=bool:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
                self.acmpthres(),
                self.sample(),
                self.setif(),
                self.exmode(),
                self.exclk(),
                self.sampleclk(),
                self.altex()
            )
        }
    }
    #[doc = "Scan configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch9Timing(pub u32);
    impl Ch9Timing {
        #[doc = "Set excitation time."]
        #[must_use]
        #[inline(always)]
        pub const fn extime(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Set excitation time."]
        #[inline(always)]
        pub const fn set_extime(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Set sample delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sampledly(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Set sample delay."]
        #[inline(always)]
        pub const fn set_sampledly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Set measure delay."]
        #[must_use]
        #[inline(always)]
        pub const fn measuredly(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x7f;
            val as u8
        }
        #[doc = "Set measure delay."]
        #[inline(always)]
        pub const fn set_measuredly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 13usize)) | (((val as u32) & 0x7f) << 13usize);
        }
    }
    impl Default for Ch9Timing {
        #[inline(always)]
        fn default() -> Ch9Timing {
            Ch9Timing(0)
        }
    }
    impl core::fmt::Debug for Ch9Timing {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch9Timing")
                .field("extime", &self.extime())
                .field("sampledly", &self.sampledly())
                .field("measuredly", &self.measuredly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch9Timing {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch9Timing {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u8:?} }}",
                self.extime(),
                self.sampledly(),
                self.measuredly()
            )
        }
    }
    #[doc = "Channel enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chen(pub u32);
    impl Chen {
        #[doc = "Enable scan channel."]
        #[must_use]
        #[inline(always)]
        pub const fn chen(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Enable scan channel."]
        #[inline(always)]
        pub const fn set_chen(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Chen {
        #[inline(always)]
        fn default() -> Chen {
            Chen(0)
        }
    }
    impl core::fmt::Debug for Chen {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chen").field("chen", &self.chen()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chen {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Chen {{ chen: {=u16:?} }}", self.chen())
        }
    }
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Start scanning of sensors."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Start scanning of sensors."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Stop scanning of sensors."]
        #[must_use]
        #[inline(always)]
        pub const fn stop(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Stop scanning of sensors."]
        #[inline(always)]
        pub const fn set_stop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Start decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn decode(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Start decoder."]
        #[inline(always)]
        pub const fn set_decode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Clear result buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn clearbuf(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Clear result buffer."]
        #[inline(always)]
        pub const fn set_clearbuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
                .field("start", &self.start())
                .field("stop", &self.stop())
                .field("decode", &self.decode())
                .field("clearbuf", &self.clearbuf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ start: {=bool:?}, stop: {=bool:?}, decode: {=bool:?}, clearbuf: {=bool:?} }}",
                self.start(),
                self.stop(),
                self.decode(),
                self.clearbuf()
            )
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Configure scan mode."]
        #[must_use]
        #[inline(always)]
        pub const fn scanmode(&self) -> super::vals::Scanmode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Scanmode::from_bits(val as u8)
        }
        #[doc = "Configure scan mode."]
        #[inline(always)]
        pub const fn set_scanmode(&mut self, val: super::vals::Scanmode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Scan start PRS select."]
        #[must_use]
        #[inline(always)]
        pub const fn prssel(&self) -> super::vals::Prssel {
            let val = (self.0 >> 2usize) & 0x0f;
            super::vals::Prssel::from_bits(val as u8)
        }
        #[doc = "Scan start PRS select."]
        #[inline(always)]
        pub const fn set_prssel(&mut self, val: super::vals::Prssel) {
            self.0 = (self.0 & !(0x0f << 2usize)) | (((val.to_bits() as u32) & 0x0f) << 2usize);
        }
        #[doc = "Select scan configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn scanconf(&self) -> super::vals::Scanconf {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Scanconf::from_bits(val as u8)
        }
        #[doc = "Select scan configuration."]
        #[inline(always)]
        pub const fn set_scanconf(&mut self, val: super::vals::Scanconf) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "Invert analog comparator 0 output."]
        #[must_use]
        #[inline(always)]
        pub const fn acmp0inv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Invert analog comparator 0 output."]
        #[inline(always)]
        pub const fn set_acmp0inv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Invert analog comparator 1 output."]
        #[must_use]
        #[inline(always)]
        pub const fn acmp1inv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Invert analog comparator 1 output."]
        #[inline(always)]
        pub const fn set_acmp1inv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Alternative excitation map."]
        #[must_use]
        #[inline(always)]
        pub const fn altexmap(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Alternative excitation map."]
        #[inline(always)]
        pub const fn set_altexmap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Enable dual sample mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dualsample(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Enable dual sample mode."]
        #[inline(always)]
        pub const fn set_dualsample(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Result buffer overwrite."]
        #[must_use]
        #[inline(always)]
        pub const fn bufow(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Result buffer overwrite."]
        #[inline(always)]
        pub const fn set_bufow(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable storing of SCANRES."]
        #[must_use]
        #[inline(always)]
        pub const fn strscanres(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Enable storing of SCANRES."]
        #[inline(always)]
        pub const fn set_strscanres(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Result buffer interrupt and DMA trigger level."]
        #[must_use]
        #[inline(always)]
        pub const fn bufidl(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Result buffer interrupt and DMA trigger level."]
        #[inline(always)]
        pub const fn set_bufidl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "DMA wake-up from EM2."]
        #[must_use]
        #[inline(always)]
        pub const fn dmawu(&self) -> super::vals::Dmawu {
            let val = (self.0 >> 20usize) & 0x03;
            super::vals::Dmawu::from_bits(val as u8)
        }
        #[doc = "DMA wake-up from EM2."]
        #[inline(always)]
        pub const fn set_dmawu(&mut self, val: super::vals::Dmawu) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
        }
        #[doc = "Debug Mode Run Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn debugrun(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Debug Mode Run Enable."]
        #[inline(always)]
        pub const fn set_debugrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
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
                .field("scanmode", &self.scanmode())
                .field("prssel", &self.prssel())
                .field("scanconf", &self.scanconf())
                .field("acmp0inv", &self.acmp0inv())
                .field("acmp1inv", &self.acmp1inv())
                .field("altexmap", &self.altexmap())
                .field("dualsample", &self.dualsample())
                .field("bufow", &self.bufow())
                .field("strscanres", &self.strscanres())
                .field("bufidl", &self.bufidl())
                .field("dmawu", &self.dmawu())
                .field("debugrun", &self.debugrun())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ scanmode: {:?}, prssel: {:?}, scanconf: {:?}, acmp0inv: {=bool:?}, acmp1inv: {=bool:?}, altexmap: {=bool:?}, dualsample: {=bool:?}, bufow: {=bool:?}, strscanres: {=bool:?}, bufidl: {=bool:?}, dmawu: {:?}, debugrun: {=bool:?} }}",
                self.scanmode(),
                self.prssel(),
                self.scanconf(),
                self.acmp0inv(),
                self.acmp1inv(),
                self.altexmap(),
                self.dualsample(),
                self.bufow(),
                self.strscanres(),
                self.bufidl(),
                self.dmawu(),
                self.debugrun()
            )
        }
    }
    #[doc = "Current channel index."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Curch(pub u32);
    impl Curch {
        #[doc = "Shows the index of the current channel."]
        #[must_use]
        #[inline(always)]
        pub const fn curch(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Shows the index of the current channel."]
        #[inline(always)]
        pub const fn set_curch(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for Curch {
        #[inline(always)]
        fn default() -> Curch {
            Curch(0)
        }
    }
    impl core::fmt::Debug for Curch {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Curch").field("curch", &self.curch()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Curch {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Curch {{ curch: {=u8:?} }}", self.curch())
        }
    }
    #[doc = "Decoder control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Decctrl(pub u32);
    impl Decctrl {
        #[doc = "Disable the decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn disable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Disable the decoder."]
        #[inline(always)]
        pub const fn set_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Enable check of current state."]
        #[must_use]
        #[inline(always)]
        pub const fn errchk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Enable check of current state."]
        #[inline(always)]
        pub const fn set_errchk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Enable decoder to channel interrupt mapping."]
        #[must_use]
        #[inline(always)]
        pub const fn intmap(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Enable decoder to channel interrupt mapping."]
        #[inline(always)]
        pub const fn set_intmap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enable decoder hysteresis on PRS0 output."]
        #[must_use]
        #[inline(always)]
        pub const fn hystprs0(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Enable decoder hysteresis on PRS0 output."]
        #[inline(always)]
        pub const fn set_hystprs0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Enable decoder hysteresis on PRS1 output."]
        #[must_use]
        #[inline(always)]
        pub const fn hystprs1(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Enable decoder hysteresis on PRS1 output."]
        #[inline(always)]
        pub const fn set_hystprs1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Enable decoder hysteresis on PRS2 output."]
        #[must_use]
        #[inline(always)]
        pub const fn hystprs2(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Enable decoder hysteresis on PRS2 output."]
        #[inline(always)]
        pub const fn set_hystprs2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Enable decoder hysteresis on interrupt requests."]
        #[must_use]
        #[inline(always)]
        pub const fn hystirq(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Enable decoder hysteresis on interrupt requests."]
        #[inline(always)]
        pub const fn set_hystirq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Enable count mode on decoder PRS channels 0 and 1."]
        #[must_use]
        #[inline(always)]
        pub const fn prscnt(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Enable count mode on decoder PRS channels 0 and 1."]
        #[inline(always)]
        pub const fn set_prscnt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn input(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_input(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn prssel0(&self) -> super::vals::Prssel0 {
            let val = (self.0 >> 10usize) & 0x0f;
            super::vals::Prssel0::from_bits(val as u8)
        }
        #[inline(always)]
        pub const fn set_prssel0(&mut self, val: super::vals::Prssel0) {
            self.0 = (self.0 & !(0x0f << 10usize)) | (((val.to_bits() as u32) & 0x0f) << 10usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn prssel1(&self) -> super::vals::Prssel1 {
            let val = (self.0 >> 14usize) & 0x0f;
            super::vals::Prssel1::from_bits(val as u8)
        }
        #[inline(always)]
        pub const fn set_prssel1(&mut self, val: super::vals::Prssel1) {
            self.0 = (self.0 & !(0x0f << 14usize)) | (((val.to_bits() as u32) & 0x0f) << 14usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn prssel2(&self) -> super::vals::Prssel2 {
            let val = (self.0 >> 18usize) & 0x0f;
            super::vals::Prssel2::from_bits(val as u8)
        }
        #[inline(always)]
        pub const fn set_prssel2(&mut self, val: super::vals::Prssel2) {
            self.0 = (self.0 & !(0x0f << 18usize)) | (((val.to_bits() as u32) & 0x0f) << 18usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn prssel3(&self) -> super::vals::Prssel3 {
            let val = (self.0 >> 22usize) & 0x0f;
            super::vals::Prssel3::from_bits(val as u8)
        }
        #[inline(always)]
        pub const fn set_prssel3(&mut self, val: super::vals::Prssel3) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val.to_bits() as u32) & 0x0f) << 22usize);
        }
    }
    impl Default for Decctrl {
        #[inline(always)]
        fn default() -> Decctrl {
            Decctrl(0)
        }
    }
    impl core::fmt::Debug for Decctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Decctrl")
                .field("disable", &self.disable())
                .field("errchk", &self.errchk())
                .field("intmap", &self.intmap())
                .field("hystprs0", &self.hystprs0())
                .field("hystprs1", &self.hystprs1())
                .field("hystprs2", &self.hystprs2())
                .field("hystirq", &self.hystirq())
                .field("prscnt", &self.prscnt())
                .field("input", &self.input())
                .field("prssel0", &self.prssel0())
                .field("prssel1", &self.prssel1())
                .field("prssel2", &self.prssel2())
                .field("prssel3", &self.prssel3())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Decctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Decctrl {{ disable: {=bool:?}, errchk: {=bool:?}, intmap: {=bool:?}, hystprs0: {=bool:?}, hystprs1: {=bool:?}, hystprs2: {=bool:?}, hystirq: {=bool:?}, prscnt: {=bool:?}, input: {=bool:?}, prssel0: {:?}, prssel1: {:?}, prssel2: {:?}, prssel3: {:?} }}",
                self.disable(),
                self.errchk(),
                self.intmap(),
                self.hystprs0(),
                self.hystprs1(),
                self.hystprs2(),
                self.hystirq(),
                self.prscnt(),
                self.input(),
                self.prssel0(),
                self.prssel1(),
                self.prssel2(),
                self.prssel3()
            )
        }
    }
    #[doc = "Current decoder state."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Decstate(pub u32);
    impl Decstate {
        #[doc = "Shows the current decoder state."]
        #[must_use]
        #[inline(always)]
        pub const fn decstate(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Shows the current decoder state."]
        #[inline(always)]
        pub const fn set_decstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for Decstate {
        #[inline(always)]
        fn default() -> Decstate {
            Decstate(0)
        }
    }
    impl core::fmt::Debug for Decstate {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Decstate").field("decstate", &self.decstate()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Decstate {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Decstate {{ decstate: {=u8:?} }}", self.decstate())
        }
    }
    #[doc = "GPIO Idle phase configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Idleconf(pub u32);
    impl Idleconf {
        #[doc = "Channel 0 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0(&self) -> super::vals::Ch0 {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Ch0::from_bits(val as u8)
        }
        #[doc = "Channel 0 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch0(&mut self, val: super::vals::Ch0) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Channel 1 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1(&self) -> super::vals::Ch1 {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Ch1::from_bits(val as u8)
        }
        #[doc = "Channel 1 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch1(&mut self, val: super::vals::Ch1) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Channel 2 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2(&self) -> super::vals::Ch2 {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Ch2::from_bits(val as u8)
        }
        #[doc = "Channel 2 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch2(&mut self, val: super::vals::Ch2) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Channel 3 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3(&self) -> super::vals::Ch3 {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Ch3::from_bits(val as u8)
        }
        #[doc = "Channel 3 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch3(&mut self, val: super::vals::Ch3) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "Channel 4 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4(&self) -> super::vals::Ch4 {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Ch4::from_bits(val as u8)
        }
        #[doc = "Channel 4 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch4(&mut self, val: super::vals::Ch4) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Channel 5 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5(&self) -> super::vals::Ch5 {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Ch5::from_bits(val as u8)
        }
        #[doc = "Channel 5 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch5(&mut self, val: super::vals::Ch5) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "Channel 6 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6(&self) -> super::vals::Ch6 {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Ch6::from_bits(val as u8)
        }
        #[doc = "Channel 6 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch6(&mut self, val: super::vals::Ch6) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Channel 7 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7(&self) -> super::vals::Ch7 {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Ch7::from_bits(val as u8)
        }
        #[doc = "Channel 7 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch7(&mut self, val: super::vals::Ch7) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "Channel 8 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8(&self) -> super::vals::Ch8 {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Ch8::from_bits(val as u8)
        }
        #[doc = "Channel 8 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch8(&mut self, val: super::vals::Ch8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Channel 9 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9(&self) -> super::vals::Ch9 {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Ch9::from_bits(val as u8)
        }
        #[doc = "Channel 9 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch9(&mut self, val: super::vals::Ch9) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Channel 10 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10(&self) -> super::vals::Ch10 {
            let val = (self.0 >> 20usize) & 0x03;
            super::vals::Ch10::from_bits(val as u8)
        }
        #[doc = "Channel 10 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch10(&mut self, val: super::vals::Ch10) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
        }
        #[doc = "Channel 11 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11(&self) -> super::vals::Ch11 {
            let val = (self.0 >> 22usize) & 0x03;
            super::vals::Ch11::from_bits(val as u8)
        }
        #[doc = "Channel 11 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch11(&mut self, val: super::vals::Ch11) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
        }
        #[doc = "Channel 12 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch12(&self) -> super::vals::Ch12 {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch12::from_bits(val as u8)
        }
        #[doc = "Channel 12 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch12(&mut self, val: super::vals::Ch12) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Channel 13 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch13(&self) -> super::vals::Ch13 {
            let val = (self.0 >> 26usize) & 0x03;
            super::vals::Ch13::from_bits(val as u8)
        }
        #[doc = "Channel 13 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch13(&mut self, val: super::vals::Ch13) {
            self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
        }
        #[doc = "Channel 14 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch14(&self) -> super::vals::Ch14 {
            let val = (self.0 >> 28usize) & 0x03;
            super::vals::Ch14::from_bits(val as u8)
        }
        #[doc = "Channel 14 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch14(&mut self, val: super::vals::Ch14) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val.to_bits() as u32) & 0x03) << 28usize);
        }
        #[doc = "Channel 15 idle phase configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn ch15(&self) -> super::vals::Ch15 {
            let val = (self.0 >> 30usize) & 0x03;
            super::vals::Ch15::from_bits(val as u8)
        }
        #[doc = "Channel 15 idle phase configuration."]
        #[inline(always)]
        pub const fn set_ch15(&mut self, val: super::vals::Ch15) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val.to_bits() as u32) & 0x03) << 30usize);
        }
    }
    impl Default for Idleconf {
        #[inline(always)]
        fn default() -> Idleconf {
            Idleconf(0)
        }
    }
    impl core::fmt::Debug for Idleconf {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Idleconf")
                .field("ch0", &self.ch0())
                .field("ch1", &self.ch1())
                .field("ch2", &self.ch2())
                .field("ch3", &self.ch3())
                .field("ch4", &self.ch4())
                .field("ch5", &self.ch5())
                .field("ch6", &self.ch6())
                .field("ch7", &self.ch7())
                .field("ch8", &self.ch8())
                .field("ch9", &self.ch9())
                .field("ch10", &self.ch10())
                .field("ch11", &self.ch11())
                .field("ch12", &self.ch12())
                .field("ch13", &self.ch13())
                .field("ch14", &self.ch14())
                .field("ch15", &self.ch15())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Idleconf {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Idleconf {{ ch0: {:?}, ch1: {:?}, ch2: {:?}, ch3: {:?}, ch4: {:?}, ch5: {:?}, ch6: {:?}, ch7: {:?}, ch8: {:?}, ch9: {:?}, ch10: {:?}, ch11: {:?}, ch12: {:?}, ch13: {:?}, ch14: {:?}, ch15: {:?} }}",
                self.ch0(),
                self.ch1(),
                self.ch2(),
                self.ch3(),
                self.ch4(),
                self.ch5(),
                self.ch6(),
                self.ch7(),
                self.ch8(),
                self.ch9(),
                self.ch10(),
                self.ch11(),
                self.ch12(),
                self.ch13(),
                self.ch14(),
                self.ch15()
            )
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[must_use]
        #[inline(always)]
        pub const fn ch0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch4(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch5(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch6(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch7(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch8(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch9(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch9(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch10(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch10(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch11(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch11(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch12(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch12(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch13(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch13(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch14(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch14(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch15(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch15(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn scancomplete(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_scancomplete(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn dec(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_dec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn decerr(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_decerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn bufdatav(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_bufdatav(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn buflevel(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_buflevel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn bufof(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_bufof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn cntof(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_cntof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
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
                .field("ch0", &self.ch0())
                .field("ch1", &self.ch1())
                .field("ch2", &self.ch2())
                .field("ch3", &self.ch3())
                .field("ch4", &self.ch4())
                .field("ch5", &self.ch5())
                .field("ch6", &self.ch6())
                .field("ch7", &self.ch7())
                .field("ch8", &self.ch8())
                .field("ch9", &self.ch9())
                .field("ch10", &self.ch10())
                .field("ch11", &self.ch11())
                .field("ch12", &self.ch12())
                .field("ch13", &self.ch13())
                .field("ch14", &self.ch14())
                .field("ch15", &self.ch15())
                .field("scancomplete", &self.scancomplete())
                .field("dec", &self.dec())
                .field("decerr", &self.decerr())
                .field("bufdatav", &self.bufdatav())
                .field("buflevel", &self.buflevel())
                .field("bufof", &self.bufof())
                .field("cntof", &self.cntof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ ch0: {=bool:?}, ch1: {=bool:?}, ch2: {=bool:?}, ch3: {=bool:?}, ch4: {=bool:?}, ch5: {=bool:?}, ch6: {=bool:?}, ch7: {=bool:?}, ch8: {=bool:?}, ch9: {=bool:?}, ch10: {=bool:?}, ch11: {=bool:?}, ch12: {=bool:?}, ch13: {=bool:?}, ch14: {=bool:?}, ch15: {=bool:?}, scancomplete: {=bool:?}, dec: {=bool:?}, decerr: {=bool:?}, bufdatav: {=bool:?}, buflevel: {=bool:?}, bufof: {=bool:?}, cntof: {=bool:?} }}",
                self.ch0(),
                self.ch1(),
                self.ch2(),
                self.ch3(),
                self.ch4(),
                self.ch5(),
                self.ch6(),
                self.ch7(),
                self.ch8(),
                self.ch9(),
                self.ch10(),
                self.ch11(),
                self.ch12(),
                self.ch13(),
                self.ch14(),
                self.ch15(),
                self.scancomplete(),
                self.dec(),
                self.decerr(),
                self.bufdatav(),
                self.buflevel(),
                self.bufof(),
                self.cntof()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[must_use]
        #[inline(always)]
        pub const fn ch0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch4(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch5(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch6(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch7(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch8(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch9(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch9(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch10(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch10(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch11(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch11(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch12(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch12(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch13(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch13(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch14(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch14(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn ch15(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_ch15(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn scancomplete(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_scancomplete(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn dec(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_dec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn decerr(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_decerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn bufdatav(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_bufdatav(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn buflevel(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_buflevel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn bufof(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_bufof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn cntof(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[inline(always)]
        pub const fn set_cntof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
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
                .field("ch0", &self.ch0())
                .field("ch1", &self.ch1())
                .field("ch2", &self.ch2())
                .field("ch3", &self.ch3())
                .field("ch4", &self.ch4())
                .field("ch5", &self.ch5())
                .field("ch6", &self.ch6())
                .field("ch7", &self.ch7())
                .field("ch8", &self.ch8())
                .field("ch9", &self.ch9())
                .field("ch10", &self.ch10())
                .field("ch11", &self.ch11())
                .field("ch12", &self.ch12())
                .field("ch13", &self.ch13())
                .field("ch14", &self.ch14())
                .field("ch15", &self.ch15())
                .field("scancomplete", &self.scancomplete())
                .field("dec", &self.dec())
                .field("decerr", &self.decerr())
                .field("bufdatav", &self.bufdatav())
                .field("buflevel", &self.buflevel())
                .field("bufof", &self.bufof())
                .field("cntof", &self.cntof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ ch0: {=bool:?}, ch1: {=bool:?}, ch2: {=bool:?}, ch3: {=bool:?}, ch4: {=bool:?}, ch5: {=bool:?}, ch6: {=bool:?}, ch7: {=bool:?}, ch8: {=bool:?}, ch9: {=bool:?}, ch10: {=bool:?}, ch11: {=bool:?}, ch12: {=bool:?}, ch13: {=bool:?}, ch14: {=bool:?}, ch15: {=bool:?}, scancomplete: {=bool:?}, dec: {=bool:?}, decerr: {=bool:?}, bufdatav: {=bool:?}, buflevel: {=bool:?}, bufof: {=bool:?}, cntof: {=bool:?} }}",
                self.ch0(),
                self.ch1(),
                self.ch2(),
                self.ch3(),
                self.ch4(),
                self.ch5(),
                self.ch6(),
                self.ch7(),
                self.ch8(),
                self.ch9(),
                self.ch10(),
                self.ch11(),
                self.ch12(),
                self.ch13(),
                self.ch14(),
                self.ch15(),
                self.scancomplete(),
                self.dec(),
                self.decerr(),
                self.bufdatav(),
                self.buflevel(),
                self.bufof(),
                self.cntof()
            )
        }
    }
    #[doc = "Peripheral Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Perctrl(pub u32);
    impl Perctrl {
        #[doc = "DAC CH0 data selection."]
        #[must_use]
        #[inline(always)]
        pub const fn dacch0data(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DAC CH0 data selection."]
        #[inline(always)]
        pub const fn set_dacch0data(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DAC CH1 data selection."]
        #[must_use]
        #[inline(always)]
        pub const fn dacch1data(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DAC CH1 data selection."]
        #[inline(always)]
        pub const fn set_dacch1data(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DAC channel 0 conversion mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dacch0conv(&self) -> super::vals::Dacch0conv {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Dacch0conv::from_bits(val as u8)
        }
        #[doc = "DAC channel 0 conversion mode."]
        #[inline(always)]
        pub const fn set_dacch0conv(&mut self, val: super::vals::Dacch0conv) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "DAC channel 1 conversion mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dacch1conv(&self) -> super::vals::Dacch1conv {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Dacch1conv::from_bits(val as u8)
        }
        #[doc = "DAC channel 1 conversion mode."]
        #[inline(always)]
        pub const fn set_dacch1conv(&mut self, val: super::vals::Dacch1conv) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "DAC channel 0 output mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dacch0out(&self) -> super::vals::Dacch0out {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Dacch0out::from_bits(val as u8)
        }
        #[doc = "DAC channel 0 output mode."]
        #[inline(always)]
        pub const fn set_dacch0out(&mut self, val: super::vals::Dacch0out) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "DAC channel 1 output mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dacch1out(&self) -> super::vals::Dacch1out {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Dacch1out::from_bits(val as u8)
        }
        #[doc = "DAC channel 1 output mode."]
        #[inline(always)]
        pub const fn set_dacch1out(&mut self, val: super::vals::Dacch1out) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "DAC prescaler configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn dacpresc(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x1f;
            val as u8
        }
        #[doc = "DAC prescaler configuration."]
        #[inline(always)]
        pub const fn set_dacpresc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 10usize)) | (((val as u32) & 0x1f) << 10usize);
        }
        #[doc = "DAC bandgap reference used."]
        #[must_use]
        #[inline(always)]
        pub const fn dacref(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "DAC bandgap reference used."]
        #[inline(always)]
        pub const fn set_dacref(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ACMP0 mode."]
        #[must_use]
        #[inline(always)]
        pub const fn acmp0mode(&self) -> super::vals::Acmp0mode {
            let val = (self.0 >> 20usize) & 0x03;
            super::vals::Acmp0mode::from_bits(val as u8)
        }
        #[doc = "ACMP0 mode."]
        #[inline(always)]
        pub const fn set_acmp0mode(&mut self, val: super::vals::Acmp0mode) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
        }
        #[doc = "ACMP1 mode."]
        #[must_use]
        #[inline(always)]
        pub const fn acmp1mode(&self) -> super::vals::Acmp1mode {
            let val = (self.0 >> 22usize) & 0x03;
            super::vals::Acmp1mode::from_bits(val as u8)
        }
        #[doc = "ACMP1 mode."]
        #[inline(always)]
        pub const fn set_acmp1mode(&mut self, val: super::vals::Acmp1mode) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
        }
        #[doc = "ACMP and DAC duty cycle mode."]
        #[must_use]
        #[inline(always)]
        pub const fn warmupmode(&self) -> super::vals::Warmupmode {
            let val = (self.0 >> 26usize) & 0x03;
            super::vals::Warmupmode::from_bits(val as u8)
        }
        #[doc = "ACMP and DAC duty cycle mode."]
        #[inline(always)]
        pub const fn set_warmupmode(&mut self, val: super::vals::Warmupmode) {
            self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
        }
    }
    impl Default for Perctrl {
        #[inline(always)]
        fn default() -> Perctrl {
            Perctrl(0)
        }
    }
    impl core::fmt::Debug for Perctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Perctrl")
                .field("dacch0data", &self.dacch0data())
                .field("dacch1data", &self.dacch1data())
                .field("dacch0conv", &self.dacch0conv())
                .field("dacch1conv", &self.dacch1conv())
                .field("dacch0out", &self.dacch0out())
                .field("dacch1out", &self.dacch1out())
                .field("dacpresc", &self.dacpresc())
                .field("dacref", &self.dacref())
                .field("acmp0mode", &self.acmp0mode())
                .field("acmp1mode", &self.acmp1mode())
                .field("warmupmode", &self.warmupmode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Perctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Perctrl {{ dacch0data: {=bool:?}, dacch1data: {=bool:?}, dacch0conv: {:?}, dacch1conv: {:?}, dacch0out: {:?}, dacch1out: {:?}, dacpresc: {=u8:?}, dacref: {=bool:?}, acmp0mode: {:?}, acmp1mode: {:?}, warmupmode: {:?} }}",
                self.dacch0data(),
                self.dacch1data(),
                self.dacch0conv(),
                self.dacch1conv(),
                self.dacch0out(),
                self.dacch1out(),
                self.dacpresc(),
                self.dacref(),
                self.acmp0mode(),
                self.acmp1mode(),
                self.warmupmode()
            )
        }
    }
    #[doc = "LESENSE RAM power-down register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Powerdown(pub u32);
    impl Powerdown {
        #[doc = "LESENSE RAM power-down."]
        #[must_use]
        #[inline(always)]
        pub const fn ram(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE RAM power-down."]
        #[inline(always)]
        pub const fn set_ram(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Powerdown {
        #[inline(always)]
        fn default() -> Powerdown {
            Powerdown(0)
        }
    }
    impl core::fmt::Debug for Powerdown {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Powerdown").field("ram", &self.ram()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Powerdown {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Powerdown {{ ram: {=bool:?} }}", self.ram())
        }
    }
    #[doc = "Result buffer pointers."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ptr(pub u32);
    impl Ptr {
        #[doc = "Result buffer read pointer."]
        #[must_use]
        #[inline(always)]
        pub const fn rd(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Result buffer read pointer."]
        #[inline(always)]
        pub const fn set_rd(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Result buffer write pointer."]
        #[must_use]
        #[inline(always)]
        pub const fn wr(&self) -> u8 {
            let val = (self.0 >> 5usize) & 0x0f;
            val as u8
        }
        #[doc = "Result buffer write pointer."]
        #[inline(always)]
        pub const fn set_wr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 5usize)) | (((val as u32) & 0x0f) << 5usize);
        }
    }
    impl Default for Ptr {
        #[inline(always)]
        fn default() -> Ptr {
            Ptr(0)
        }
    }
    impl core::fmt::Debug for Ptr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ptr")
                .field("rd", &self.rd())
                .field("wr", &self.wr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ptr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ptr {{ rd: {=u8:?}, wr: {=u8:?} }}", self.rd(), self.wr())
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "CH0 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0pen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch0pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CH0 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1pen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CH0 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch1pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CH2 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2pen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "CH2 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch2pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "CH3 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3pen(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "CH3 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch3pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "CH4 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4pen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "CH4 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch4pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "CH5 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5pen(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "CH5 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch5pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CH6 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6pen(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "CH6 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch6pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "CH7 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7pen(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "CH7 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch7pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "CH8 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8pen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CH8 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch8pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CH9 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9pen(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CH9 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch9pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "CH10 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10pen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "CH10 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch10pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "CH11 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11pen(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "CH11 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch11pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "CH12 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch12pen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "CH12 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch12pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "CH13 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch13pen(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "CH13 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch13pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "CH14 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch14pen(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "CH14 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch14pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "CH15 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch15pen(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "CH15 Pin Enable."]
        #[inline(always)]
        pub const fn set_ch15pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "ALTEX0 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn altex0pen(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX0 Pin Enable."]
        #[inline(always)]
        pub const fn set_altex0pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "ALTEX1 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn altex1pen(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX1 Pin Enable."]
        #[inline(always)]
        pub const fn set_altex1pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "ALTEX2 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn altex2pen(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX2 Pin Enable."]
        #[inline(always)]
        pub const fn set_altex2pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ALTEX3 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn altex3pen(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX3 Pin Enable."]
        #[inline(always)]
        pub const fn set_altex3pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "ALTEX4 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn altex4pen(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX4 Pin Enable."]
        #[inline(always)]
        pub const fn set_altex4pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "ALTEX5 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn altex5pen(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX5 Pin Enable."]
        #[inline(always)]
        pub const fn set_altex5pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "ALTEX6 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn altex6pen(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX6 Pin Enable."]
        #[inline(always)]
        pub const fn set_altex6pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "ALTEX7 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn altex7pen(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "ALTEX7 Pin Enable."]
        #[inline(always)]
        pub const fn set_altex7pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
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
                .field("ch0pen", &self.ch0pen())
                .field("ch1pen", &self.ch1pen())
                .field("ch2pen", &self.ch2pen())
                .field("ch3pen", &self.ch3pen())
                .field("ch4pen", &self.ch4pen())
                .field("ch5pen", &self.ch5pen())
                .field("ch6pen", &self.ch6pen())
                .field("ch7pen", &self.ch7pen())
                .field("ch8pen", &self.ch8pen())
                .field("ch9pen", &self.ch9pen())
                .field("ch10pen", &self.ch10pen())
                .field("ch11pen", &self.ch11pen())
                .field("ch12pen", &self.ch12pen())
                .field("ch13pen", &self.ch13pen())
                .field("ch14pen", &self.ch14pen())
                .field("ch15pen", &self.ch15pen())
                .field("altex0pen", &self.altex0pen())
                .field("altex1pen", &self.altex1pen())
                .field("altex2pen", &self.altex2pen())
                .field("altex3pen", &self.altex3pen())
                .field("altex4pen", &self.altex4pen())
                .field("altex5pen", &self.altex5pen())
                .field("altex6pen", &self.altex6pen())
                .field("altex7pen", &self.altex7pen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ ch0pen: {=bool:?}, ch1pen: {=bool:?}, ch2pen: {=bool:?}, ch3pen: {=bool:?}, ch4pen: {=bool:?}, ch5pen: {=bool:?}, ch6pen: {=bool:?}, ch7pen: {=bool:?}, ch8pen: {=bool:?}, ch9pen: {=bool:?}, ch10pen: {=bool:?}, ch11pen: {=bool:?}, ch12pen: {=bool:?}, ch13pen: {=bool:?}, ch14pen: {=bool:?}, ch15pen: {=bool:?}, altex0pen: {=bool:?}, altex1pen: {=bool:?}, altex2pen: {=bool:?}, altex3pen: {=bool:?}, altex4pen: {=bool:?}, altex5pen: {=bool:?}, altex6pen: {=bool:?}, altex7pen: {=bool:?} }}",
                self.ch0pen(),
                self.ch1pen(),
                self.ch2pen(),
                self.ch3pen(),
                self.ch4pen(),
                self.ch5pen(),
                self.ch6pen(),
                self.ch7pen(),
                self.ch8pen(),
                self.ch9pen(),
                self.ch10pen(),
                self.ch11pen(),
                self.ch12pen(),
                self.ch13pen(),
                self.ch14pen(),
                self.ch15pen(),
                self.altex0pen(),
                self.altex1pen(),
                self.altex2pen(),
                self.altex3pen(),
                self.altex4pen(),
                self.altex5pen(),
                self.altex6pen(),
                self.altex7pen()
            )
        }
    }
    #[doc = "Scan result register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Scanres(pub u32);
    impl Scanres {
        #[doc = "Scan results."]
        #[must_use]
        #[inline(always)]
        pub const fn scanres(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Scan results."]
        #[inline(always)]
        pub const fn set_scanres(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Scanres {
        #[inline(always)]
        fn default() -> Scanres {
            Scanres(0)
        }
    }
    impl core::fmt::Debug for Scanres {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Scanres").field("scanres", &self.scanres()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Scanres {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Scanres {{ scanres: {=u16:?} }}", self.scanres())
        }
    }
    #[doc = "Decoder input register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sensorstate(pub u32);
    impl Sensorstate {
        #[doc = "Shows the status of sensors chosen as input to the decoder."]
        #[must_use]
        #[inline(always)]
        pub const fn sensorstate(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Shows the status of sensors chosen as input to the decoder."]
        #[inline(always)]
        pub const fn set_sensorstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for Sensorstate {
        #[inline(always)]
        fn default() -> Sensorstate {
            Sensorstate(0)
        }
    }
    impl core::fmt::Debug for Sensorstate {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sensorstate")
                .field("sensorstate", &self.sensorstate())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sensorstate {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Sensorstate {{ sensorstate: {=u8:?} }}", self.sensorstate())
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St0Tconfa(pub u32);
    impl St0Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St0Tconfa {
        #[inline(always)]
        fn default() -> St0Tconfa {
            St0Tconfa(0)
        }
    }
    impl core::fmt::Debug for St0Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St0Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St0Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St0Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St0Tconfb(pub u32);
    impl St0Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St0Tconfb {
        #[inline(always)]
        fn default() -> St0Tconfb {
            St0Tconfb(0)
        }
    }
    impl core::fmt::Debug for St0Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St0Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St0Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St0Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St10Tconfa(pub u32);
    impl St10Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St10Tconfa {
        #[inline(always)]
        fn default() -> St10Tconfa {
            St10Tconfa(0)
        }
    }
    impl core::fmt::Debug for St10Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St10Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St10Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St10Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St10Tconfb(pub u32);
    impl St10Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St10Tconfb {
        #[inline(always)]
        fn default() -> St10Tconfb {
            St10Tconfb(0)
        }
    }
    impl core::fmt::Debug for St10Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St10Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St10Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St10Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St11Tconfa(pub u32);
    impl St11Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St11Tconfa {
        #[inline(always)]
        fn default() -> St11Tconfa {
            St11Tconfa(0)
        }
    }
    impl core::fmt::Debug for St11Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St11Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St11Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St11Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St11Tconfb(pub u32);
    impl St11Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St11Tconfb {
        #[inline(always)]
        fn default() -> St11Tconfb {
            St11Tconfb(0)
        }
    }
    impl core::fmt::Debug for St11Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St11Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St11Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St11Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St12Tconfa(pub u32);
    impl St12Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St12Tconfa {
        #[inline(always)]
        fn default() -> St12Tconfa {
            St12Tconfa(0)
        }
    }
    impl core::fmt::Debug for St12Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St12Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St12Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St12Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St12Tconfb(pub u32);
    impl St12Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St12Tconfb {
        #[inline(always)]
        fn default() -> St12Tconfb {
            St12Tconfb(0)
        }
    }
    impl core::fmt::Debug for St12Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St12Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St12Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St12Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St13Tconfa(pub u32);
    impl St13Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St13Tconfa {
        #[inline(always)]
        fn default() -> St13Tconfa {
            St13Tconfa(0)
        }
    }
    impl core::fmt::Debug for St13Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St13Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St13Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St13Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St13Tconfb(pub u32);
    impl St13Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St13Tconfb {
        #[inline(always)]
        fn default() -> St13Tconfb {
            St13Tconfb(0)
        }
    }
    impl core::fmt::Debug for St13Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St13Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St13Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St13Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St14Tconfa(pub u32);
    impl St14Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St14Tconfa {
        #[inline(always)]
        fn default() -> St14Tconfa {
            St14Tconfa(0)
        }
    }
    impl core::fmt::Debug for St14Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St14Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St14Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St14Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St14Tconfb(pub u32);
    impl St14Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St14Tconfb {
        #[inline(always)]
        fn default() -> St14Tconfb {
            St14Tconfb(0)
        }
    }
    impl core::fmt::Debug for St14Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St14Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St14Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St14Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St15Tconfa(pub u32);
    impl St15Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St15Tconfa {
        #[inline(always)]
        fn default() -> St15Tconfa {
            St15Tconfa(0)
        }
    }
    impl core::fmt::Debug for St15Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St15Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St15Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St15Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St15Tconfb(pub u32);
    impl St15Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St15Tconfb {
        #[inline(always)]
        fn default() -> St15Tconfb {
            St15Tconfb(0)
        }
    }
    impl core::fmt::Debug for St15Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St15Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St15Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St15Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St1Tconfa(pub u32);
    impl St1Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St1Tconfa {
        #[inline(always)]
        fn default() -> St1Tconfa {
            St1Tconfa(0)
        }
    }
    impl core::fmt::Debug for St1Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St1Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St1Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St1Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St1Tconfb(pub u32);
    impl St1Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St1Tconfb {
        #[inline(always)]
        fn default() -> St1Tconfb {
            St1Tconfb(0)
        }
    }
    impl core::fmt::Debug for St1Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St1Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St1Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St1Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St2Tconfa(pub u32);
    impl St2Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St2Tconfa {
        #[inline(always)]
        fn default() -> St2Tconfa {
            St2Tconfa(0)
        }
    }
    impl core::fmt::Debug for St2Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St2Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St2Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St2Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St2Tconfb(pub u32);
    impl St2Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St2Tconfb {
        #[inline(always)]
        fn default() -> St2Tconfb {
            St2Tconfb(0)
        }
    }
    impl core::fmt::Debug for St2Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St2Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St2Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St2Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St3Tconfa(pub u32);
    impl St3Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St3Tconfa {
        #[inline(always)]
        fn default() -> St3Tconfa {
            St3Tconfa(0)
        }
    }
    impl core::fmt::Debug for St3Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St3Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St3Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St3Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St3Tconfb(pub u32);
    impl St3Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St3Tconfb {
        #[inline(always)]
        fn default() -> St3Tconfb {
            St3Tconfb(0)
        }
    }
    impl core::fmt::Debug for St3Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St3Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St3Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St3Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St4Tconfa(pub u32);
    impl St4Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St4Tconfa {
        #[inline(always)]
        fn default() -> St4Tconfa {
            St4Tconfa(0)
        }
    }
    impl core::fmt::Debug for St4Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St4Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St4Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St4Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St4Tconfb(pub u32);
    impl St4Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St4Tconfb {
        #[inline(always)]
        fn default() -> St4Tconfb {
            St4Tconfb(0)
        }
    }
    impl core::fmt::Debug for St4Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St4Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St4Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St4Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St5Tconfa(pub u32);
    impl St5Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St5Tconfa {
        #[inline(always)]
        fn default() -> St5Tconfa {
            St5Tconfa(0)
        }
    }
    impl core::fmt::Debug for St5Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St5Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St5Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St5Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St5Tconfb(pub u32);
    impl St5Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St5Tconfb {
        #[inline(always)]
        fn default() -> St5Tconfb {
            St5Tconfb(0)
        }
    }
    impl core::fmt::Debug for St5Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St5Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St5Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St5Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St6Tconfa(pub u32);
    impl St6Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St6Tconfa {
        #[inline(always)]
        fn default() -> St6Tconfa {
            St6Tconfa(0)
        }
    }
    impl core::fmt::Debug for St6Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St6Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St6Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St6Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St6Tconfb(pub u32);
    impl St6Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St6Tconfb {
        #[inline(always)]
        fn default() -> St6Tconfb {
            St6Tconfb(0)
        }
    }
    impl core::fmt::Debug for St6Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St6Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St6Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St6Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St7Tconfa(pub u32);
    impl St7Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St7Tconfa {
        #[inline(always)]
        fn default() -> St7Tconfa {
            St7Tconfa(0)
        }
    }
    impl core::fmt::Debug for St7Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St7Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St7Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St7Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St7Tconfb(pub u32);
    impl St7Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St7Tconfb {
        #[inline(always)]
        fn default() -> St7Tconfb {
            St7Tconfb(0)
        }
    }
    impl core::fmt::Debug for St7Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St7Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St7Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St7Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St8Tconfa(pub u32);
    impl St8Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St8Tconfa {
        #[inline(always)]
        fn default() -> St8Tconfa {
            St8Tconfa(0)
        }
    }
    impl core::fmt::Debug for St8Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St8Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St8Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St8Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St8Tconfb(pub u32);
    impl St8Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St8Tconfb {
        #[inline(always)]
        fn default() -> St8Tconfb {
            St8Tconfb(0)
        }
    }
    impl core::fmt::Debug for St8Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St8Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St8Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St8Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "State transition configuration A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St9Tconfa(pub u32);
    impl St9Tconfa {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag enable."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag enable."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable state descriptor chaining."]
        #[must_use]
        #[inline(always)]
        pub const fn chain(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable state descriptor chaining."]
        #[inline(always)]
        pub const fn set_chain(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for St9Tconfa {
        #[inline(always)]
        fn default() -> St9Tconfa {
            St9Tconfa(0)
        }
    }
    impl core::fmt::Debug for St9Tconfa {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St9Tconfa")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .field("chain", &self.chain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St9Tconfa {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St9Tconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?}, chain: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif(),
                self.chain()
            )
        }
    }
    #[doc = "State transition configuration B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct St9Tconfb(pub u32);
    impl St9Tconfb {
        #[doc = "Sensor compare value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor compare value."]
        #[inline(always)]
        pub const fn set_comp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Sensor mask."]
        #[must_use]
        #[inline(always)]
        pub const fn mask(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Sensor mask."]
        #[inline(always)]
        pub const fn set_mask(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Next state index."]
        #[must_use]
        #[inline(always)]
        pub const fn nextstate(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Next state index."]
        #[inline(always)]
        pub const fn set_nextstate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Configure transition action."]
        #[must_use]
        #[inline(always)]
        pub const fn prsact(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x07;
            val as u8
        }
        #[doc = "Configure transition action."]
        #[inline(always)]
        pub const fn set_prsact(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
        }
        #[doc = "Set interrupt flag."]
        #[must_use]
        #[inline(always)]
        pub const fn setif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Set interrupt flag."]
        #[inline(always)]
        pub const fn set_setif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for St9Tconfb {
        #[inline(always)]
        fn default() -> St9Tconfb {
            St9Tconfb(0)
        }
    }
    impl core::fmt::Debug for St9Tconfb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("St9Tconfb")
                .field("comp", &self.comp())
                .field("mask", &self.mask())
                .field("nextstate", &self.nextstate())
                .field("prsact", &self.prsact())
                .field("setif", &self.setif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for St9Tconfb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "St9Tconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, prsact: {=u8:?}, setif: {=bool:?} }}",
                self.comp(),
                self.mask(),
                self.nextstate(),
                self.prsact(),
                self.setif()
            )
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Result data valid."]
        #[must_use]
        #[inline(always)]
        pub const fn bufdatav(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Result data valid."]
        #[inline(always)]
        pub const fn set_bufdatav(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Result buffer half full."]
        #[must_use]
        #[inline(always)]
        pub const fn bufhalffull(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Result buffer half full."]
        #[inline(always)]
        pub const fn set_bufhalffull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Result buffer full."]
        #[must_use]
        #[inline(always)]
        pub const fn buffull(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Result buffer full."]
        #[inline(always)]
        pub const fn set_buffull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "LESENSE is active."]
        #[must_use]
        #[inline(always)]
        pub const fn running(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE is active."]
        #[inline(always)]
        pub const fn set_running(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "LESENSE is currently interfacing sensors."]
        #[must_use]
        #[inline(always)]
        pub const fn scanactive(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE is currently interfacing sensors."]
        #[inline(always)]
        pub const fn set_scanactive(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "LESENSE DAC interface is active."]
        #[must_use]
        #[inline(always)]
        pub const fn dacactive(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE DAC interface is active."]
        #[inline(always)]
        pub const fn set_dacactive(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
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
                .field("bufdatav", &self.bufdatav())
                .field("bufhalffull", &self.bufhalffull())
                .field("buffull", &self.buffull())
                .field("running", &self.running())
                .field("scanactive", &self.scanactive())
                .field("dacactive", &self.dacactive())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ bufdatav: {=bool:?}, bufhalffull: {=bool:?}, buffull: {=bool:?}, running: {=bool:?}, scanactive: {=bool:?}, dacactive: {=bool:?} }}",
                self.bufdatav(),
                self.bufhalffull(),
                self.buffull(),
                self.running(),
                self.scanactive(),
                self.dacactive()
            )
        }
    }
    #[doc = "Synchronization Busy Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Syncbusy(pub u32);
    impl Syncbusy {
        #[doc = "LESENSE_CTRL Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn ctrl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_CTRL Register Busy."]
        #[inline(always)]
        pub const fn set_ctrl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "LESENSE_TIMCTRL Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn timctrl(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_TIMCTRL Register Busy."]
        #[inline(always)]
        pub const fn set_timctrl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "LESENSE_PERCTRL Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn perctrl(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_PERCTRL Register Busy."]
        #[inline(always)]
        pub const fn set_perctrl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "LESENSE_DECCTRL Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn decctrl(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_DECCTRL Register Busy."]
        #[inline(always)]
        pub const fn set_decctrl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "LESENSE_BIASCTRL Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn biasctrl(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_BIASCTRL Register Busy."]
        #[inline(always)]
        pub const fn set_biasctrl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "LESENSE_CMD Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn cmd(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_CMD Register Busy."]
        #[inline(always)]
        pub const fn set_cmd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "LESENSE_CHEN Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn chen(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_CHEN Register Busy."]
        #[inline(always)]
        pub const fn set_chen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "LESENSE_SCANRES Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn scanres(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_SCANRES Register Busy."]
        #[inline(always)]
        pub const fn set_scanres(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "LESENSE_STATUS Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn status(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_STATUS Register Busy."]
        #[inline(always)]
        pub const fn set_status(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LESENSE_PTR Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn ptr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_PTR Register Busy."]
        #[inline(always)]
        pub const fn set_ptr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "LESENSE_BUFDATA Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn bufdata(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_BUFDATA Register Busy."]
        #[inline(always)]
        pub const fn set_bufdata(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "LESENSE_CURCH Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn curch(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_CURCH Register Busy."]
        #[inline(always)]
        pub const fn set_curch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "LESENSE_DECSTATE Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn decstate(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_DECSTATE Register Busy."]
        #[inline(always)]
        pub const fn set_decstate(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "LESENSE_SENSORSTATE Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn sensorstate(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_SENSORSTATE Register Busy."]
        #[inline(always)]
        pub const fn set_sensorstate(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "LESENSE_IDLECONF Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn idleconf(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_IDLECONF Register Busy."]
        #[inline(always)]
        pub const fn set_idleconf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "LESENSE_ALTEXCONF Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn altexconf(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_ALTEXCONF Register Busy."]
        #[inline(always)]
        pub const fn set_altexconf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "LESENSE_ROUTE Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn route(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_ROUTE Register Busy."]
        #[inline(always)]
        pub const fn set_route(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "LESENSE_POWERDOWN Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn powerdown(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_POWERDOWN Register Busy."]
        #[inline(always)]
        pub const fn set_powerdown(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "LESENSE_STx_TCONFA Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn tconfa(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_STx_TCONFA Register Busy."]
        #[inline(always)]
        pub const fn set_tconfa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "LESENSE_STx_TCONFB Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn tconfb(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_STx_TCONFB Register Busy."]
        #[inline(always)]
        pub const fn set_tconfb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "LESENSE_BUFx_DATA Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_BUFx_DATA Register Busy."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "LESENSE_CHx_TIMING Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn timing(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_CHx_TIMING Register Busy."]
        #[inline(always)]
        pub const fn set_timing(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "LESENSE_CHx_INTERACT Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn interact(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_CHx_INTERACT Register Busy."]
        #[inline(always)]
        pub const fn set_interact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "LESENSE_CHx_EVAL Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn eval(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "LESENSE_CHx_EVAL Register Busy."]
        #[inline(always)]
        pub const fn set_eval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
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
                .field("ctrl", &self.ctrl())
                .field("timctrl", &self.timctrl())
                .field("perctrl", &self.perctrl())
                .field("decctrl", &self.decctrl())
                .field("biasctrl", &self.biasctrl())
                .field("cmd", &self.cmd())
                .field("chen", &self.chen())
                .field("scanres", &self.scanres())
                .field("status", &self.status())
                .field("ptr", &self.ptr())
                .field("bufdata", &self.bufdata())
                .field("curch", &self.curch())
                .field("decstate", &self.decstate())
                .field("sensorstate", &self.sensorstate())
                .field("idleconf", &self.idleconf())
                .field("altexconf", &self.altexconf())
                .field("route", &self.route())
                .field("powerdown", &self.powerdown())
                .field("tconfa", &self.tconfa())
                .field("tconfb", &self.tconfb())
                .field("data", &self.data())
                .field("timing", &self.timing())
                .field("interact", &self.interact())
                .field("eval", &self.eval())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Syncbusy {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Syncbusy {{ ctrl: {=bool:?}, timctrl: {=bool:?}, perctrl: {=bool:?}, decctrl: {=bool:?}, biasctrl: {=bool:?}, cmd: {=bool:?}, chen: {=bool:?}, scanres: {=bool:?}, status: {=bool:?}, ptr: {=bool:?}, bufdata: {=bool:?}, curch: {=bool:?}, decstate: {=bool:?}, sensorstate: {=bool:?}, idleconf: {=bool:?}, altexconf: {=bool:?}, route: {=bool:?}, powerdown: {=bool:?}, tconfa: {=bool:?}, tconfb: {=bool:?}, data: {=bool:?}, timing: {=bool:?}, interact: {=bool:?}, eval: {=bool:?} }}",
                self.ctrl(),
                self.timctrl(),
                self.perctrl(),
                self.decctrl(),
                self.biasctrl(),
                self.cmd(),
                self.chen(),
                self.scanres(),
                self.status(),
                self.ptr(),
                self.bufdata(),
                self.curch(),
                self.decstate(),
                self.sensorstate(),
                self.idleconf(),
                self.altexconf(),
                self.route(),
                self.powerdown(),
                self.tconfa(),
                self.tconfb(),
                self.data(),
                self.timing(),
                self.interact(),
                self.eval()
            )
        }
    }
    #[doc = "Timing Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timctrl(pub u32);
    impl Timctrl {
        #[doc = "Prescaling factor for high frequency timer."]
        #[must_use]
        #[inline(always)]
        pub const fn auxpresc(&self) -> super::vals::Auxpresc {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Auxpresc::from_bits(val as u8)
        }
        #[doc = "Prescaling factor for high frequency timer."]
        #[inline(always)]
        pub const fn set_auxpresc(&mut self, val: super::vals::Auxpresc) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Prescaling factor for low frequency timer."]
        #[must_use]
        #[inline(always)]
        pub const fn lfpresc(&self) -> super::vals::Lfpresc {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Lfpresc::from_bits(val as u8)
        }
        #[doc = "Prescaling factor for low frequency timer."]
        #[inline(always)]
        pub const fn set_lfpresc(&mut self, val: super::vals::Lfpresc) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Period counter prescaling."]
        #[must_use]
        #[inline(always)]
        pub const fn pcpresc(&self) -> super::vals::Pcpresc {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Pcpresc::from_bits(val as u8)
        }
        #[doc = "Period counter prescaling."]
        #[inline(always)]
        pub const fn set_pcpresc(&mut self, val: super::vals::Pcpresc) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "Period counter top value."]
        #[must_use]
        #[inline(always)]
        pub const fn pctop(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0xff;
            val as u8
        }
        #[doc = "Period counter top value."]
        #[inline(always)]
        pub const fn set_pctop(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 12usize)) | (((val as u32) & 0xff) << 12usize);
        }
        #[doc = "Start delay configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn startdly(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x03;
            val as u8
        }
        #[doc = "Start delay configuration."]
        #[inline(always)]
        pub const fn set_startdly(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val as u32) & 0x03) << 22usize);
        }
    }
    impl Default for Timctrl {
        #[inline(always)]
        fn default() -> Timctrl {
            Timctrl(0)
        }
    }
    impl core::fmt::Debug for Timctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timctrl")
                .field("auxpresc", &self.auxpresc())
                .field("lfpresc", &self.lfpresc())
                .field("pcpresc", &self.pcpresc())
                .field("pctop", &self.pctop())
                .field("startdly", &self.startdly())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timctrl {{ auxpresc: {:?}, lfpresc: {:?}, pcpresc: {:?}, pctop: {=u8:?}, startdly: {=u8:?} }}",
                self.auxpresc(),
                self.lfpresc(),
                self.pcpresc(),
                self.pctop(),
                self.startdly()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Acmp0mode {
        #[doc = "LESENSE does not control ACMP0."]
        Disable = 0x0,
        #[doc = "LESENSE controls the input mux (POSSEL) of ACMP0."]
        Mux = 0x01,
        #[doc = "LESENSE controls the input mux (POSSEL) and the threshold value (VDDLEVEL) of ACMP0."]
        Muxthres = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Acmp0mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Acmp0mode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Acmp0mode {
        #[inline(always)]
        fn from(val: u8) -> Acmp0mode {
            Acmp0mode::from_bits(val)
        }
    }
    impl From<Acmp0mode> for u8 {
        #[inline(always)]
        fn from(val: Acmp0mode) -> u8 {
            Acmp0mode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Acmp1mode {
        #[doc = "LESENSE does not control ACMP1."]
        Disable = 0x0,
        #[doc = "LESENSE controls the input mux (POSSEL) of ACMP1."]
        Mux = 0x01,
        #[doc = "LESENSE controls the input mux and the threshold value (VDDLEVEL) of ACMP1."]
        Muxthres = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Acmp1mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Acmp1mode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Acmp1mode {
        #[inline(always)]
        fn from(val: u8) -> Acmp1mode {
            Acmp1mode::from_bits(val)
        }
    }
    impl From<Acmp1mode> for u8 {
        #[inline(always)]
        fn from(val: Acmp1mode) -> u8 {
            Acmp1mode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Auxpresc {
        #[doc = "High frequency timer is clocked with AUXHFRCO/1."]
        Div1 = 0x0,
        #[doc = "High frequency timer is clocked with AUXHFRCO/2."]
        Div2 = 0x01,
        #[doc = "High frequency timer is clocked with AUXHFRCO/4."]
        Div4 = 0x02,
        #[doc = "High frequency timer is clocked with AUXHFRCO/8."]
        Div8 = 0x03,
    }
    impl Auxpresc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Auxpresc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Auxpresc {
        #[inline(always)]
        fn from(val: u8) -> Auxpresc {
            Auxpresc::from_bits(val)
        }
    }
    impl From<Auxpresc> for u8 {
        #[inline(always)]
        fn from(val: Auxpresc) -> u8 {
            Auxpresc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Biasmode {
        #[doc = "Bias module duty cycled between low power and high accuracy mode."]
        Dutycycle = 0x0,
        #[doc = "Bias module always in high accuracy mode."]
        Highacc = 0x01,
        #[doc = "Bias module not affected by LESENSE."]
        Donttouch = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Biasmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Biasmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Biasmode {
        #[inline(always)]
        fn from(val: u8) -> Biasmode {
            Biasmode::from_bits(val)
        }
    }
    impl From<Biasmode> for u8 {
        #[inline(always)]
        fn from(val: Biasmode) -> u8 {
            Biasmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0 {
        #[doc = "CH0 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH0 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH0 output is low in idle phase."]
        Low = 0x02,
        #[doc = "CH0 output is connected to DAC CH0 output in idle phase."]
        Dacch0 = 0x03,
    }
    impl Ch0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0 {
        #[inline(always)]
        fn from(val: u8) -> Ch0 {
            Ch0::from_bits(val)
        }
    }
    impl From<Ch0> for u8 {
        #[inline(always)]
        fn from(val: Ch0) -> u8 {
            Ch0::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch0InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch0InteractExmode {
            Ch0InteractExmode::from_bits(val)
        }
    }
    impl From<Ch0InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch0InteractExmode) -> u8 {
            Ch0InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch0InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch0InteractSetif {
            Ch0InteractSetif::from_bits(val)
        }
    }
    impl From<Ch0InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch0InteractSetif) -> u8 {
            Ch0InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1 {
        #[doc = "CH1 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH1 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH1 output is low in idle phase."]
        Low = 0x02,
        #[doc = "CH1 output is connected to DAC CH0 output in idle phase."]
        Dacch0 = 0x03,
    }
    impl Ch1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1 {
        #[inline(always)]
        fn from(val: u8) -> Ch1 {
            Ch1::from_bits(val)
        }
    }
    impl From<Ch1> for u8 {
        #[inline(always)]
        fn from(val: Ch1) -> u8 {
            Ch1::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch10 {
        #[doc = "CH10 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH10 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH10 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ch10 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch10 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch10 {
        #[inline(always)]
        fn from(val: u8) -> Ch10 {
            Ch10::from_bits(val)
        }
    }
    impl From<Ch10> for u8 {
        #[inline(always)]
        fn from(val: Ch10) -> u8 {
            Ch10::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch10InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch10InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch10InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch10InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch10InteractExmode {
            Ch10InteractExmode::from_bits(val)
        }
    }
    impl From<Ch10InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch10InteractExmode) -> u8 {
            Ch10InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch10InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch10InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch10InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch10InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch10InteractSetif {
            Ch10InteractSetif::from_bits(val)
        }
    }
    impl From<Ch10InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch10InteractSetif) -> u8 {
            Ch10InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch11 {
        #[doc = "CH11 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH11 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH11 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ch11 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch11 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch11 {
        #[inline(always)]
        fn from(val: u8) -> Ch11 {
            Ch11::from_bits(val)
        }
    }
    impl From<Ch11> for u8 {
        #[inline(always)]
        fn from(val: Ch11) -> u8 {
            Ch11::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch11InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch11InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch11InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch11InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch11InteractExmode {
            Ch11InteractExmode::from_bits(val)
        }
    }
    impl From<Ch11InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch11InteractExmode) -> u8 {
            Ch11InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch11InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch11InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch11InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch11InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch11InteractSetif {
            Ch11InteractSetif::from_bits(val)
        }
    }
    impl From<Ch11InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch11InteractSetif) -> u8 {
            Ch11InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch12 {
        #[doc = "CH12 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH12 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH12 output is low in idle phase."]
        Low = 0x02,
        #[doc = "CH12 output is connected to DAC CH1 output in idle phase."]
        Dacch1 = 0x03,
    }
    impl Ch12 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch12 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch12 {
        #[inline(always)]
        fn from(val: u8) -> Ch12 {
            Ch12::from_bits(val)
        }
    }
    impl From<Ch12> for u8 {
        #[inline(always)]
        fn from(val: Ch12) -> u8 {
            Ch12::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch12InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch12InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch12InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch12InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch12InteractExmode {
            Ch12InteractExmode::from_bits(val)
        }
    }
    impl From<Ch12InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch12InteractExmode) -> u8 {
            Ch12InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch12InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch12InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch12InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch12InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch12InteractSetif {
            Ch12InteractSetif::from_bits(val)
        }
    }
    impl From<Ch12InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch12InteractSetif) -> u8 {
            Ch12InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch13 {
        #[doc = "CH13 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH13 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH13 output is low in idle phase."]
        Low = 0x02,
        #[doc = "CH13 output is connected to DAC CH1 output in idle phase."]
        Dacch1 = 0x03,
    }
    impl Ch13 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch13 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch13 {
        #[inline(always)]
        fn from(val: u8) -> Ch13 {
            Ch13::from_bits(val)
        }
    }
    impl From<Ch13> for u8 {
        #[inline(always)]
        fn from(val: Ch13) -> u8 {
            Ch13::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch13InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch13InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch13InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch13InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch13InteractExmode {
            Ch13InteractExmode::from_bits(val)
        }
    }
    impl From<Ch13InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch13InteractExmode) -> u8 {
            Ch13InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch13InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch13InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch13InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch13InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch13InteractSetif {
            Ch13InteractSetif::from_bits(val)
        }
    }
    impl From<Ch13InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch13InteractSetif) -> u8 {
            Ch13InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch14 {
        #[doc = "CH14 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH14 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH14 output is low in idle phase."]
        Low = 0x02,
        #[doc = "CH14 output is connected to DAC CH1 output in idle phase."]
        Dacch1 = 0x03,
    }
    impl Ch14 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch14 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch14 {
        #[inline(always)]
        fn from(val: u8) -> Ch14 {
            Ch14::from_bits(val)
        }
    }
    impl From<Ch14> for u8 {
        #[inline(always)]
        fn from(val: Ch14) -> u8 {
            Ch14::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch14InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch14InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch14InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch14InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch14InteractExmode {
            Ch14InteractExmode::from_bits(val)
        }
    }
    impl From<Ch14InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch14InteractExmode) -> u8 {
            Ch14InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch14InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch14InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch14InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch14InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch14InteractSetif {
            Ch14InteractSetif::from_bits(val)
        }
    }
    impl From<Ch14InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch14InteractSetif) -> u8 {
            Ch14InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch15 {
        #[doc = "CH15 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH15 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH15 output is low in idle phase."]
        Low = 0x02,
        #[doc = "CH15 output is connected to DAC CH1 output in idle phase."]
        Dacch1 = 0x03,
    }
    impl Ch15 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch15 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch15 {
        #[inline(always)]
        fn from(val: u8) -> Ch15 {
            Ch15::from_bits(val)
        }
    }
    impl From<Ch15> for u8 {
        #[inline(always)]
        fn from(val: Ch15) -> u8 {
            Ch15::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch15InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch15InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch15InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch15InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch15InteractExmode {
            Ch15InteractExmode::from_bits(val)
        }
    }
    impl From<Ch15InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch15InteractExmode) -> u8 {
            Ch15InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch15InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch15InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch15InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch15InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch15InteractSetif {
            Ch15InteractSetif::from_bits(val)
        }
    }
    impl From<Ch15InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch15InteractSetif) -> u8 {
            Ch15InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch1InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch1InteractExmode {
            Ch1InteractExmode::from_bits(val)
        }
    }
    impl From<Ch1InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch1InteractExmode) -> u8 {
            Ch1InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch1InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch1InteractSetif {
            Ch1InteractSetif::from_bits(val)
        }
    }
    impl From<Ch1InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch1InteractSetif) -> u8 {
            Ch1InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch2 {
        #[doc = "CH2 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH2 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH2 output is low in idle phase."]
        Low = 0x02,
        #[doc = "CH2 output is connected to DAC CH0 output in idle phase."]
        Dacch0 = 0x03,
    }
    impl Ch2 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch2 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch2 {
        #[inline(always)]
        fn from(val: u8) -> Ch2 {
            Ch2::from_bits(val)
        }
    }
    impl From<Ch2> for u8 {
        #[inline(always)]
        fn from(val: Ch2) -> u8 {
            Ch2::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch2InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch2InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch2InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch2InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch2InteractExmode {
            Ch2InteractExmode::from_bits(val)
        }
    }
    impl From<Ch2InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch2InteractExmode) -> u8 {
            Ch2InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch2InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch2InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch2InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch2InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch2InteractSetif {
            Ch2InteractSetif::from_bits(val)
        }
    }
    impl From<Ch2InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch2InteractSetif) -> u8 {
            Ch2InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch3 {
        #[doc = "CH3 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH3 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH3 output is low in idle phase."]
        Low = 0x02,
        #[doc = "CH3 output is connected to DAC CH0 output in idle phase."]
        Dacch0 = 0x03,
    }
    impl Ch3 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch3 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch3 {
        #[inline(always)]
        fn from(val: u8) -> Ch3 {
            Ch3::from_bits(val)
        }
    }
    impl From<Ch3> for u8 {
        #[inline(always)]
        fn from(val: Ch3) -> u8 {
            Ch3::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch3InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch3InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch3InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch3InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch3InteractExmode {
            Ch3InteractExmode::from_bits(val)
        }
    }
    impl From<Ch3InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch3InteractExmode) -> u8 {
            Ch3InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch3InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch3InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch3InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch3InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch3InteractSetif {
            Ch3InteractSetif::from_bits(val)
        }
    }
    impl From<Ch3InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch3InteractSetif) -> u8 {
            Ch3InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch4 {
        #[doc = "CH4 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH4 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH4 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ch4 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch4 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch4 {
        #[inline(always)]
        fn from(val: u8) -> Ch4 {
            Ch4::from_bits(val)
        }
    }
    impl From<Ch4> for u8 {
        #[inline(always)]
        fn from(val: Ch4) -> u8 {
            Ch4::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch4InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch4InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch4InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch4InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch4InteractExmode {
            Ch4InteractExmode::from_bits(val)
        }
    }
    impl From<Ch4InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch4InteractExmode) -> u8 {
            Ch4InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch4InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch4InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch4InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch4InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch4InteractSetif {
            Ch4InteractSetif::from_bits(val)
        }
    }
    impl From<Ch4InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch4InteractSetif) -> u8 {
            Ch4InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch5 {
        #[doc = "CH5 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH5 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH5 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ch5 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch5 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch5 {
        #[inline(always)]
        fn from(val: u8) -> Ch5 {
            Ch5::from_bits(val)
        }
    }
    impl From<Ch5> for u8 {
        #[inline(always)]
        fn from(val: Ch5) -> u8 {
            Ch5::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch5InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch5InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch5InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch5InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch5InteractExmode {
            Ch5InteractExmode::from_bits(val)
        }
    }
    impl From<Ch5InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch5InteractExmode) -> u8 {
            Ch5InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch5InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch5InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch5InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch5InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch5InteractSetif {
            Ch5InteractSetif::from_bits(val)
        }
    }
    impl From<Ch5InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch5InteractSetif) -> u8 {
            Ch5InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch6 {
        #[doc = "CH6 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH6 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH6 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ch6 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch6 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch6 {
        #[inline(always)]
        fn from(val: u8) -> Ch6 {
            Ch6::from_bits(val)
        }
    }
    impl From<Ch6> for u8 {
        #[inline(always)]
        fn from(val: Ch6) -> u8 {
            Ch6::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch6InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch6InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch6InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch6InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch6InteractExmode {
            Ch6InteractExmode::from_bits(val)
        }
    }
    impl From<Ch6InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch6InteractExmode) -> u8 {
            Ch6InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch6InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch6InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch6InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch6InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch6InteractSetif {
            Ch6InteractSetif::from_bits(val)
        }
    }
    impl From<Ch6InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch6InteractSetif) -> u8 {
            Ch6InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch7 {
        #[doc = "CH7 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH7 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH7 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ch7 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch7 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch7 {
        #[inline(always)]
        fn from(val: u8) -> Ch7 {
            Ch7::from_bits(val)
        }
    }
    impl From<Ch7> for u8 {
        #[inline(always)]
        fn from(val: Ch7) -> u8 {
            Ch7::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch7InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch7InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch7InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch7InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch7InteractExmode {
            Ch7InteractExmode::from_bits(val)
        }
    }
    impl From<Ch7InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch7InteractExmode) -> u8 {
            Ch7InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch7InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch7InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch7InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch7InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch7InteractSetif {
            Ch7InteractSetif::from_bits(val)
        }
    }
    impl From<Ch7InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch7InteractSetif) -> u8 {
            Ch7InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch8 {
        #[doc = "CH8 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH8 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH8 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ch8 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch8 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch8 {
        #[inline(always)]
        fn from(val: u8) -> Ch8 {
            Ch8::from_bits(val)
        }
    }
    impl From<Ch8> for u8 {
        #[inline(always)]
        fn from(val: Ch8) -> u8 {
            Ch8::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch8InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch8InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch8InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch8InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch8InteractExmode {
            Ch8InteractExmode::from_bits(val)
        }
    }
    impl From<Ch8InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch8InteractExmode) -> u8 {
            Ch8InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch8InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch8InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch8InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch8InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch8InteractSetif {
            Ch8InteractSetif::from_bits(val)
        }
    }
    impl From<Ch8InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch8InteractSetif) -> u8 {
            Ch8InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch9 {
        #[doc = "CH9 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "CH9 output is high in idle phase."]
        High = 0x01,
        #[doc = "CH9 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ch9 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch9 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch9 {
        #[inline(always)]
        fn from(val: u8) -> Ch9 {
            Ch9::from_bits(val)
        }
    }
    impl From<Ch9> for u8 {
        #[inline(always)]
        fn from(val: Ch9) -> u8 {
            Ch9::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch9InteractExmode {
        #[doc = "Disabled."]
        Disable = 0x0,
        #[doc = "Push Pull, GPIO is driven high."]
        High = 0x01,
        #[doc = "Push Pull, GPIO is driven low."]
        Low = 0x02,
        #[doc = "DAC output."]
        Dacout = 0x03,
    }
    impl Ch9InteractExmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch9InteractExmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch9InteractExmode {
        #[inline(always)]
        fn from(val: u8) -> Ch9InteractExmode {
            Ch9InteractExmode::from_bits(val)
        }
    }
    impl From<Ch9InteractExmode> for u8 {
        #[inline(always)]
        fn from(val: Ch9InteractExmode) -> u8 {
            Ch9InteractExmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch9InteractSetif {
        #[doc = "No interrupt is generated."]
        None = 0x0,
        #[doc = "Set interrupt flag if the sensor triggers."]
        Level = 0x01,
        #[doc = "Set interrupt flag on positive edge on the sensor state."]
        Posedge = 0x02,
        #[doc = "Set interrupt flag on negative edge on the sensor state."]
        Negedge = 0x03,
    }
    impl Ch9InteractSetif {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch9InteractSetif {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch9InteractSetif {
        #[inline(always)]
        fn from(val: u8) -> Ch9InteractSetif {
            Ch9InteractSetif::from_bits(val)
        }
    }
    impl From<Ch9InteractSetif> for u8 {
        #[inline(always)]
        fn from(val: Ch9InteractSetif) -> u8 {
            Ch9InteractSetif::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dacch0conv {
        #[doc = "LESENSE does not control DAC CH0."]
        Disable = 0x0,
        #[doc = "DAC channel 0 is driven in continuous mode."]
        Continuous = 0x01,
        #[doc = "DAC channel 0 is driven in sample hold mode."]
        Samplehold = 0x02,
        #[doc = "DAC channel 0 is driven in sample off mode."]
        Sampleoff = 0x03,
    }
    impl Dacch0conv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dacch0conv {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dacch0conv {
        #[inline(always)]
        fn from(val: u8) -> Dacch0conv {
            Dacch0conv::from_bits(val)
        }
    }
    impl From<Dacch0conv> for u8 {
        #[inline(always)]
        fn from(val: Dacch0conv) -> u8 {
            Dacch0conv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dacch0out {
        #[doc = "DAC CH0 output to pin and ACMP/ADC disabled."]
        Disable = 0x0,
        #[doc = "DAC CH0 output to pin enabled, output to ADC and ACMP disabled."]
        Pin = 0x01,
        #[doc = "DAC CH0 output to pin disabled, output to ADC and ACMP enabled."]
        Adcacmp = 0x02,
        #[doc = "DAC CH0 output to pin, ADC, and ACMP enabled."]
        Pinadcacmp = 0x03,
    }
    impl Dacch0out {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dacch0out {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dacch0out {
        #[inline(always)]
        fn from(val: u8) -> Dacch0out {
            Dacch0out::from_bits(val)
        }
    }
    impl From<Dacch0out> for u8 {
        #[inline(always)]
        fn from(val: Dacch0out) -> u8 {
            Dacch0out::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dacch1conv {
        #[doc = "LESENSE does not control DAC CH1."]
        Disable = 0x0,
        #[doc = "DAC channel 1 is driven in continuous mode."]
        Continuous = 0x01,
        #[doc = "DAC channel 1 is driven in sample hold mode."]
        Samplehold = 0x02,
        #[doc = "DAC channel 1 is driven in sample off mode."]
        Sampleoff = 0x03,
    }
    impl Dacch1conv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dacch1conv {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dacch1conv {
        #[inline(always)]
        fn from(val: u8) -> Dacch1conv {
            Dacch1conv::from_bits(val)
        }
    }
    impl From<Dacch1conv> for u8 {
        #[inline(always)]
        fn from(val: Dacch1conv) -> u8 {
            Dacch1conv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dacch1out {
        #[doc = "DAC CH1 output to pin and ACMP/ADC disabled."]
        Disable = 0x0,
        #[doc = "DAC CH1 output to pin enabled, output to ADC and ACMP disabled."]
        Pin = 0x01,
        #[doc = "DAC CH1 output to pin disabled, output to ADC and ACMP enabled."]
        Adcacmp = 0x02,
        #[doc = "DAC CH1 output to pin, ADC, and ACMP enabled."]
        Pinadcacmp = 0x03,
    }
    impl Dacch1out {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dacch1out {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dacch1out {
        #[inline(always)]
        fn from(val: u8) -> Dacch1out {
            Dacch1out::from_bits(val)
        }
    }
    impl From<Dacch1out> for u8 {
        #[inline(always)]
        fn from(val: Dacch1out) -> u8 {
            Dacch1out::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dmawu {
        #[doc = "No DMA wake-up from EM2."]
        Disable = 0x0,
        #[doc = "DMA wake-up from EM2 when data is valid in the result buffer."]
        Bufdatav = 0x01,
        #[doc = "DMA wake-up from EM2 when the result buffer is full/half-full depending on BUFIDL configuration."]
        Buflevel = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Dmawu {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dmawu {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dmawu {
        #[inline(always)]
        fn from(val: u8) -> Dmawu {
            Dmawu::from_bits(val)
        }
    }
    impl From<Dmawu> for u8 {
        #[inline(always)]
        fn from(val: Dmawu) -> u8 {
            Dmawu::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Idleconf0 {
        #[doc = "ALTEX0 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "ALTEX0 output is high in idle phase."]
        High = 0x01,
        #[doc = "ALTEX0 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Idleconf0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Idleconf0 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Idleconf0 {
        #[inline(always)]
        fn from(val: u8) -> Idleconf0 {
            Idleconf0::from_bits(val)
        }
    }
    impl From<Idleconf0> for u8 {
        #[inline(always)]
        fn from(val: Idleconf0) -> u8 {
            Idleconf0::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Idleconf1 {
        #[doc = "ALTEX1 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "ALTEX1 output is high in idle phase."]
        High = 0x01,
        #[doc = "ALTEX1 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Idleconf1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Idleconf1 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Idleconf1 {
        #[inline(always)]
        fn from(val: u8) -> Idleconf1 {
            Idleconf1::from_bits(val)
        }
    }
    impl From<Idleconf1> for u8 {
        #[inline(always)]
        fn from(val: Idleconf1) -> u8 {
            Idleconf1::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Idleconf2 {
        #[doc = "ALTEX2 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "ALTEX2 output is high in idle phase."]
        High = 0x01,
        #[doc = "ALTEX2 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Idleconf2 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Idleconf2 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Idleconf2 {
        #[inline(always)]
        fn from(val: u8) -> Idleconf2 {
            Idleconf2::from_bits(val)
        }
    }
    impl From<Idleconf2> for u8 {
        #[inline(always)]
        fn from(val: Idleconf2) -> u8 {
            Idleconf2::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Idleconf3 {
        #[doc = "ALTEX3 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "ALTEX3 output is high in idle phase."]
        High = 0x01,
        #[doc = "ALTEX3 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Idleconf3 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Idleconf3 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Idleconf3 {
        #[inline(always)]
        fn from(val: u8) -> Idleconf3 {
            Idleconf3::from_bits(val)
        }
    }
    impl From<Idleconf3> for u8 {
        #[inline(always)]
        fn from(val: Idleconf3) -> u8 {
            Idleconf3::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Idleconf4 {
        #[doc = "ALTEX4 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "ALTEX4 output is high in idle phase."]
        High = 0x01,
        #[doc = "ALTEX4 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Idleconf4 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Idleconf4 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Idleconf4 {
        #[inline(always)]
        fn from(val: u8) -> Idleconf4 {
            Idleconf4::from_bits(val)
        }
    }
    impl From<Idleconf4> for u8 {
        #[inline(always)]
        fn from(val: Idleconf4) -> u8 {
            Idleconf4::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Idleconf5 {
        #[doc = "ALTEX5 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "ALTEX5 output is high in idle phase."]
        High = 0x01,
        #[doc = "ALTEX5 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Idleconf5 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Idleconf5 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Idleconf5 {
        #[inline(always)]
        fn from(val: u8) -> Idleconf5 {
            Idleconf5::from_bits(val)
        }
    }
    impl From<Idleconf5> for u8 {
        #[inline(always)]
        fn from(val: Idleconf5) -> u8 {
            Idleconf5::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Idleconf6 {
        #[doc = "ALTEX6 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "ALTEX6 output is high in idle phase."]
        High = 0x01,
        #[doc = "ALTEX6 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Idleconf6 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Idleconf6 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Idleconf6 {
        #[inline(always)]
        fn from(val: u8) -> Idleconf6 {
            Idleconf6::from_bits(val)
        }
    }
    impl From<Idleconf6> for u8 {
        #[inline(always)]
        fn from(val: Idleconf6) -> u8 {
            Idleconf6::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Idleconf7 {
        #[doc = "ALTEX7 output is disabled in idle phase."]
        Disable = 0x0,
        #[doc = "ALTEX7 output is high in idle phase."]
        High = 0x01,
        #[doc = "ALTEX7 output is low in idle phase."]
        Low = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Idleconf7 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Idleconf7 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Idleconf7 {
        #[inline(always)]
        fn from(val: u8) -> Idleconf7 {
            Idleconf7::from_bits(val)
        }
    }
    impl From<Idleconf7> for u8 {
        #[inline(always)]
        fn from(val: Idleconf7) -> u8 {
            Idleconf7::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lfpresc {
        #[doc = "Low frequency timer is clocked with LFACLKLESENSE/1."]
        Div1 = 0x0,
        #[doc = "Low frequency timer is clocked with LFACLKLESENSE/2."]
        Div2 = 0x01,
        #[doc = "Low frequency timer is clocked with LFACLKLESENSE/4."]
        Div4 = 0x02,
        #[doc = "Low frequency timer is clocked with LFACLKLESENSE/8."]
        Div8 = 0x03,
        #[doc = "Low frequency timer is clocked with LFACLKLESENSE/16."]
        Div16 = 0x04,
        #[doc = "Low frequency timer is clocked with LFACLKLESENSE/32."]
        Div32 = 0x05,
        #[doc = "Low frequency timer is clocked with LFACLKLESENSE/64."]
        Div64 = 0x06,
        #[doc = "Low frequency timer is clocked with LFACLKLESENSE/128."]
        Div128 = 0x07,
    }
    impl Lfpresc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lfpresc {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lfpresc {
        #[inline(always)]
        fn from(val: u8) -> Lfpresc {
            Lfpresc::from_bits(val)
        }
    }
    impl From<Lfpresc> for u8 {
        #[inline(always)]
        fn from(val: Lfpresc) -> u8 {
            Lfpresc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pcpresc {
        #[doc = "The period counter clock frequency is LFACLKLESENSE/1."]
        Div1 = 0x0,
        #[doc = "The period counter clock frequency is LFACLKLESENSE/2."]
        Div2 = 0x01,
        #[doc = "The period counter clock frequency is LFACLKLESENSE/4."]
        Div4 = 0x02,
        #[doc = "The period counter clock frequency is LFACLKLESENSE/8."]
        Div8 = 0x03,
        #[doc = "The period counter clock frequency is LFACLKLESENSE/16."]
        Div16 = 0x04,
        #[doc = "The period counter clock frequency is LFACLKLESENSE/32."]
        Div32 = 0x05,
        #[doc = "The period counter clock frequency is LFACLKLESENSE/64."]
        Div64 = 0x06,
        #[doc = "The period counter clock frequency is LFACLKLESENSE/128."]
        Div128 = 0x07,
    }
    impl Pcpresc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pcpresc {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pcpresc {
        #[inline(always)]
        fn from(val: u8) -> Pcpresc {
            Pcpresc::from_bits(val)
        }
    }
    impl From<Pcpresc> for u8 {
        #[inline(always)]
        fn from(val: Pcpresc) -> u8 {
            Pcpresc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Prssel {
        #[doc = "PRS Channel 0 selected as input."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected as input."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected as input."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected as input."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected as input."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected as input."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected as input."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected as input."]
        Prsch7 = 0x07,
        #[doc = "PRS Channel 8 selected as input."]
        Prsch8 = 0x08,
        #[doc = "PRS Channel 9 selected as input."]
        Prsch9 = 0x09,
        #[doc = "PRS Channel 10 selected as input."]
        Prsch10 = 0x0a,
        #[doc = "PRS Channel 11 selected as input."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Prssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Prssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Prssel {
        #[inline(always)]
        fn from(val: u8) -> Prssel {
            Prssel::from_bits(val)
        }
    }
    impl From<Prssel> for u8 {
        #[inline(always)]
        fn from(val: Prssel) -> u8 {
            Prssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Prssel0 {
        #[doc = "PRS Channel 0 selected as input."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected as input."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected as input."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected as input."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected as input."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected as input."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected as input."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected as input."]
        Prsch7 = 0x07,
        #[doc = "PRS Channel 8 selected as input."]
        Prsch8 = 0x08,
        #[doc = "PRS Channel 9 selected as input."]
        Prsch9 = 0x09,
        #[doc = "PRS Channel 10 selected as input."]
        Prsch10 = 0x0a,
        #[doc = "PRS Channel 11 selected as input."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Prssel0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Prssel0 {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Prssel0 {
        #[inline(always)]
        fn from(val: u8) -> Prssel0 {
            Prssel0::from_bits(val)
        }
    }
    impl From<Prssel0> for u8 {
        #[inline(always)]
        fn from(val: Prssel0) -> u8 {
            Prssel0::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Prssel1 {
        #[doc = "PRS Channel 0 selected as input."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected as input."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected as input."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected as input."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected as input."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected as input."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected as input."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected as input."]
        Prsch7 = 0x07,
        #[doc = "PRS Channel 8 selected as input."]
        Prsch8 = 0x08,
        #[doc = "PRS Channel 9 selected as input."]
        Prsch9 = 0x09,
        #[doc = "PRS Channel 10 selected as input."]
        Prsch10 = 0x0a,
        #[doc = "PRS Channel 11 selected as input."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Prssel1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Prssel1 {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Prssel1 {
        #[inline(always)]
        fn from(val: u8) -> Prssel1 {
            Prssel1::from_bits(val)
        }
    }
    impl From<Prssel1> for u8 {
        #[inline(always)]
        fn from(val: Prssel1) -> u8 {
            Prssel1::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Prssel2 {
        #[doc = "PRS Channel 0 selected as input."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected as input."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected as input."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected as input."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected as input."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected as input."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected as input."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected as input."]
        Prsch7 = 0x07,
        #[doc = "PRS Channel 8 selected as input."]
        Prsch8 = 0x08,
        #[doc = "PRS Channel 9 selected as input."]
        Prsch9 = 0x09,
        #[doc = "PRS Channel 10 selected as input."]
        Prsch10 = 0x0a,
        #[doc = "PRS Channel 11 selected as input."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Prssel2 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Prssel2 {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Prssel2 {
        #[inline(always)]
        fn from(val: u8) -> Prssel2 {
            Prssel2::from_bits(val)
        }
    }
    impl From<Prssel2> for u8 {
        #[inline(always)]
        fn from(val: Prssel2) -> u8 {
            Prssel2::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Prssel3 {
        #[doc = "PRS Channel 0 selected as input."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected as input."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected as input."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected as input."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected as input."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected as input."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected as input."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected as input."]
        Prsch7 = 0x07,
        #[doc = "PRS Channel 8 selected as input."]
        Prsch8 = 0x08,
        #[doc = "PRS Channel 9 selected as input."]
        Prsch9 = 0x09,
        #[doc = "PRS Channel 10 selected as input."]
        Prsch10 = 0x0a,
        #[doc = "PRS Channel 11 selected as input."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Prssel3 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Prssel3 {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Prssel3 {
        #[inline(always)]
        fn from(val: u8) -> Prssel3 {
            Prssel3::from_bits(val)
        }
    }
    impl From<Prssel3> for u8 {
        #[inline(always)]
        fn from(val: Prssel3) -> u8 {
            Prssel3::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Scanconf {
        #[doc = "The channel configuration register registers used are directly mapped to the channel number."]
        Dirmap = 0x0,
        #[doc = "The channel configuration register registers used are CHX+8_CONF for channels 0-7 and CHX-8_CONF for channels 8-15."]
        Invmap = 0x01,
        #[doc = "The channel configuration register registers used toggles between CHX_CONF and CHX+8_CONF when channel x triggers."]
        Toggle = 0x02,
        #[doc = "The decoder state defines the CONF registers to be used."]
        Decdef = 0x03,
    }
    impl Scanconf {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Scanconf {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Scanconf {
        #[inline(always)]
        fn from(val: u8) -> Scanconf {
            Scanconf::from_bits(val)
        }
    }
    impl From<Scanconf> for u8 {
        #[inline(always)]
        fn from(val: Scanconf) -> u8 {
            Scanconf::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Scanmode {
        #[doc = "A new scan is started each time the period counter overflows."]
        Periodic = 0x0,
        #[doc = "A single scan is performed when START in CMD is set."]
        Oneshot = 0x01,
        #[doc = "Pulse on PRS channel."]
        Prs = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Scanmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Scanmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Scanmode {
        #[inline(always)]
        fn from(val: u8) -> Scanmode {
            Scanmode::from_bits(val)
        }
    }
    impl From<Scanmode> for u8 {
        #[inline(always)]
        fn from(val: Scanmode) -> u8 {
            Scanmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Warmupmode {
        #[doc = "The analog comparators and DAC are shut down when LESENSE is idle."]
        Normal = 0x0,
        #[doc = "The analog comparators are kept powered up when LESENSE is idle."]
        Keepacmpwarm = 0x01,
        #[doc = "The DAC is kept powered up when LESENSE is idle."]
        Keepdacwarm = 0x02,
        #[doc = "The analog comparators and DAC are kept powered up when LESENSE is idle."]
        Keepacmpdacwarm = 0x03,
    }
    impl Warmupmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Warmupmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Warmupmode {
        #[inline(always)]
        fn from(val: u8) -> Warmupmode {
            Warmupmode::from_bits(val)
        }
    }
    impl From<Warmupmode> for u8 {
        #[inline(always)]
        fn from(val: Warmupmode) -> u8 {
            Warmupmode::to_bits(val)
        }
    }
}
