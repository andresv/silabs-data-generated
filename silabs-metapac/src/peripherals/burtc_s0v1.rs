#[doc = "BURTC peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Burtc {
    ptr: *mut u8,
}
unsafe impl Send for Burtc {}
unsafe impl Sync for Burtc {}
impl Burtc {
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
    #[doc = "Low power mode configuration."]
    #[inline(always)]
    pub const fn lpmode(self) -> crate::common::Reg<regs::Lpmode, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Counter Value Register."]
    #[inline(always)]
    pub const fn cnt(self) -> crate::common::Reg<regs::Cnt, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Counter Compare Value."]
    #[inline(always)]
    pub const fn comp0(self) -> crate::common::Reg<regs::Comp0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Backup mode timestamp."]
    #[inline(always)]
    pub const fn timestamp(self) -> crate::common::Reg<regs::Timestamp, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "LFXO."]
    #[inline(always)]
    pub const fn lfxofdet(self) -> crate::common::Reg<regs::Lfxofdet, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Retention RAM power-down Register."]
    #[inline(always)]
    pub const fn powerdown(self) -> crate::common::Reg<regs::Powerdown, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Configuration Lock Register."]
    #[inline(always)]
    pub const fn lock(self) -> crate::common::Reg<regs::Lock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Freeze Register."]
    #[inline(always)]
    pub const fn freeze(self) -> crate::common::Reg<regs::Freeze, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Synchronization Busy Register."]
    #[inline(always)]
    pub const fn syncbusy(self) -> crate::common::Reg<regs::Syncbusy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret0_reg(self) -> crate::common::Reg<regs::Ret0Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret1_reg(self) -> crate::common::Reg<regs::Ret1Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret2_reg(self) -> crate::common::Reg<regs::Ret2Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret3_reg(self) -> crate::common::Reg<regs::Ret3Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x010cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret4_reg(self) -> crate::common::Reg<regs::Ret4Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0110usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret5_reg(self) -> crate::common::Reg<regs::Ret5Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0114usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret6_reg(self) -> crate::common::Reg<regs::Ret6Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0118usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret7_reg(self) -> crate::common::Reg<regs::Ret7Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x011cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret8_reg(self) -> crate::common::Reg<regs::Ret8Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0120usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret9_reg(self) -> crate::common::Reg<regs::Ret9Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0124usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret10_reg(self) -> crate::common::Reg<regs::Ret10Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0128usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret11_reg(self) -> crate::common::Reg<regs::Ret11Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x012cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret12_reg(self) -> crate::common::Reg<regs::Ret12Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0130usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret13_reg(self) -> crate::common::Reg<regs::Ret13Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0134usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret14_reg(self) -> crate::common::Reg<regs::Ret14Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0138usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret15_reg(self) -> crate::common::Reg<regs::Ret15Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x013cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret16_reg(self) -> crate::common::Reg<regs::Ret16Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0140usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret17_reg(self) -> crate::common::Reg<regs::Ret17Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0144usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret18_reg(self) -> crate::common::Reg<regs::Ret18Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0148usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret19_reg(self) -> crate::common::Reg<regs::Ret19Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x014cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret20_reg(self) -> crate::common::Reg<regs::Ret20Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0150usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret21_reg(self) -> crate::common::Reg<regs::Ret21Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0154usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret22_reg(self) -> crate::common::Reg<regs::Ret22Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0158usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret23_reg(self) -> crate::common::Reg<regs::Ret23Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x015cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret24_reg(self) -> crate::common::Reg<regs::Ret24Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0160usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret25_reg(self) -> crate::common::Reg<regs::Ret25Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0164usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret26_reg(self) -> crate::common::Reg<regs::Ret26Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0168usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret27_reg(self) -> crate::common::Reg<regs::Ret27Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x016cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret28_reg(self) -> crate::common::Reg<regs::Ret28Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0170usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret29_reg(self) -> crate::common::Reg<regs::Ret29Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0174usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret30_reg(self) -> crate::common::Reg<regs::Ret30Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0178usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret31_reg(self) -> crate::common::Reg<regs::Ret31Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x017cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret32_reg(self) -> crate::common::Reg<regs::Ret32Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret33_reg(self) -> crate::common::Reg<regs::Ret33Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0184usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret34_reg(self) -> crate::common::Reg<regs::Ret34Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0188usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret35_reg(self) -> crate::common::Reg<regs::Ret35Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x018cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret36_reg(self) -> crate::common::Reg<regs::Ret36Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0190usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret37_reg(self) -> crate::common::Reg<regs::Ret37Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0194usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret38_reg(self) -> crate::common::Reg<regs::Ret38Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0198usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret39_reg(self) -> crate::common::Reg<regs::Ret39Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x019cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret40_reg(self) -> crate::common::Reg<regs::Ret40Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01a0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret41_reg(self) -> crate::common::Reg<regs::Ret41Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01a4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret42_reg(self) -> crate::common::Reg<regs::Ret42Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01a8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret43_reg(self) -> crate::common::Reg<regs::Ret43Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01acusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret44_reg(self) -> crate::common::Reg<regs::Ret44Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01b0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret45_reg(self) -> crate::common::Reg<regs::Ret45Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01b4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret46_reg(self) -> crate::common::Reg<regs::Ret46Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01b8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret47_reg(self) -> crate::common::Reg<regs::Ret47Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01bcusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret48_reg(self) -> crate::common::Reg<regs::Ret48Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01c0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret49_reg(self) -> crate::common::Reg<regs::Ret49Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01c4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret50_reg(self) -> crate::common::Reg<regs::Ret50Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01c8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret51_reg(self) -> crate::common::Reg<regs::Ret51Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01ccusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret52_reg(self) -> crate::common::Reg<regs::Ret52Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01d0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret53_reg(self) -> crate::common::Reg<regs::Ret53Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01d4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret54_reg(self) -> crate::common::Reg<regs::Ret54Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01d8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret55_reg(self) -> crate::common::Reg<regs::Ret55Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01dcusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret56_reg(self) -> crate::common::Reg<regs::Ret56Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01e0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret57_reg(self) -> crate::common::Reg<regs::Ret57Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01e4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret58_reg(self) -> crate::common::Reg<regs::Ret58Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01e8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret59_reg(self) -> crate::common::Reg<regs::Ret59Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01ecusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret60_reg(self) -> crate::common::Reg<regs::Ret60Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01f0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret61_reg(self) -> crate::common::Reg<regs::Ret61Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01f4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret62_reg(self) -> crate::common::Reg<regs::Ret62Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01f8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret63_reg(self) -> crate::common::Reg<regs::Ret63Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01fcusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret64_reg(self) -> crate::common::Reg<regs::Ret64Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret65_reg(self) -> crate::common::Reg<regs::Ret65Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret66_reg(self) -> crate::common::Reg<regs::Ret66Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0208usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret67_reg(self) -> crate::common::Reg<regs::Ret67Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x020cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret68_reg(self) -> crate::common::Reg<regs::Ret68Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0210usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret69_reg(self) -> crate::common::Reg<regs::Ret69Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0214usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret70_reg(self) -> crate::common::Reg<regs::Ret70Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0218usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret71_reg(self) -> crate::common::Reg<regs::Ret71Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x021cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret72_reg(self) -> crate::common::Reg<regs::Ret72Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0220usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret73_reg(self) -> crate::common::Reg<regs::Ret73Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0224usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret74_reg(self) -> crate::common::Reg<regs::Ret74Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0228usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret75_reg(self) -> crate::common::Reg<regs::Ret75Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x022cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret76_reg(self) -> crate::common::Reg<regs::Ret76Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0230usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret77_reg(self) -> crate::common::Reg<regs::Ret77Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0234usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret78_reg(self) -> crate::common::Reg<regs::Ret78Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0238usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret79_reg(self) -> crate::common::Reg<regs::Ret79Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x023cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret80_reg(self) -> crate::common::Reg<regs::Ret80Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0240usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret81_reg(self) -> crate::common::Reg<regs::Ret81Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0244usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret82_reg(self) -> crate::common::Reg<regs::Ret82Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0248usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret83_reg(self) -> crate::common::Reg<regs::Ret83Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x024cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret84_reg(self) -> crate::common::Reg<regs::Ret84Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0250usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret85_reg(self) -> crate::common::Reg<regs::Ret85Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0254usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret86_reg(self) -> crate::common::Reg<regs::Ret86Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0258usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret87_reg(self) -> crate::common::Reg<regs::Ret87Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x025cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret88_reg(self) -> crate::common::Reg<regs::Ret88Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0260usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret89_reg(self) -> crate::common::Reg<regs::Ret89Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0264usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret90_reg(self) -> crate::common::Reg<regs::Ret90Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0268usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret91_reg(self) -> crate::common::Reg<regs::Ret91Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x026cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret92_reg(self) -> crate::common::Reg<regs::Ret92Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0270usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret93_reg(self) -> crate::common::Reg<regs::Ret93Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0274usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret94_reg(self) -> crate::common::Reg<regs::Ret94Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0278usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret95_reg(self) -> crate::common::Reg<regs::Ret95Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x027cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret96_reg(self) -> crate::common::Reg<regs::Ret96Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0280usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret97_reg(self) -> crate::common::Reg<regs::Ret97Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0284usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret98_reg(self) -> crate::common::Reg<regs::Ret98Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0288usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret99_reg(self) -> crate::common::Reg<regs::Ret99Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x028cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret100_reg(self) -> crate::common::Reg<regs::Ret100Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0290usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret101_reg(self) -> crate::common::Reg<regs::Ret101Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0294usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret102_reg(self) -> crate::common::Reg<regs::Ret102Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0298usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret103_reg(self) -> crate::common::Reg<regs::Ret103Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x029cusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret104_reg(self) -> crate::common::Reg<regs::Ret104Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret105_reg(self) -> crate::common::Reg<regs::Ret105Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret106_reg(self) -> crate::common::Reg<regs::Ret106Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret107_reg(self) -> crate::common::Reg<regs::Ret107Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02acusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret108_reg(self) -> crate::common::Reg<regs::Ret108Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret109_reg(self) -> crate::common::Reg<regs::Ret109Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret110_reg(self) -> crate::common::Reg<regs::Ret110Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret111_reg(self) -> crate::common::Reg<regs::Ret111Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02bcusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret112_reg(self) -> crate::common::Reg<regs::Ret112Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02c0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret113_reg(self) -> crate::common::Reg<regs::Ret113Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02c4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret114_reg(self) -> crate::common::Reg<regs::Ret114Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02c8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret115_reg(self) -> crate::common::Reg<regs::Ret115Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02ccusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret116_reg(self) -> crate::common::Reg<regs::Ret116Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02d0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret117_reg(self) -> crate::common::Reg<regs::Ret117Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02d4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret118_reg(self) -> crate::common::Reg<regs::Ret118Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02d8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret119_reg(self) -> crate::common::Reg<regs::Ret119Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02dcusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret120_reg(self) -> crate::common::Reg<regs::Ret120Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret121_reg(self) -> crate::common::Reg<regs::Ret121Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret122_reg(self) -> crate::common::Reg<regs::Ret122Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret123_reg(self) -> crate::common::Reg<regs::Ret123Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02ecusize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret124_reg(self) -> crate::common::Reg<regs::Ret124Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f0usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret125_reg(self) -> crate::common::Reg<regs::Ret125Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f4usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret126_reg(self) -> crate::common::Reg<regs::Ret126Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f8usize) as _) }
    }
    #[doc = "Retention Register."]
    #[inline(always)]
    pub const fn ret127_reg(self) -> crate::common::Reg<regs::Ret127Reg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02fcusize) as _) }
    }
}
pub mod regs {
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Clear BURTC_STATUS register."]
        #[must_use]
        #[inline(always)]
        pub const fn clrstatus(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Clear BURTC_STATUS register."]
        #[inline(always)]
        pub const fn set_clrstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            f.debug_struct("Cmd").field("clrstatus", &self.clrstatus()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cmd {{ clrstatus: {=bool:?} }}", self.clrstatus())
        }
    }
    #[doc = "Counter Value Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cnt(pub u32);
    impl Cnt {
        #[doc = "Counter Value."]
        #[must_use]
        #[inline(always)]
        pub const fn cnt(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Counter Value."]
        #[inline(always)]
        pub const fn set_cnt(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Cnt {
        #[inline(always)]
        fn default() -> Cnt {
            Cnt(0)
        }
    }
    impl core::fmt::Debug for Cnt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cnt").field("cnt", &self.cnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cnt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cnt {{ cnt: {=u32:?} }}", self.cnt())
        }
    }
    #[doc = "Counter Compare Value."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Comp0(pub u32);
    impl Comp0 {
        #[doc = "Compare match value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Compare match value."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Comp0 {
        #[inline(always)]
        fn default() -> Comp0 {
            Comp0(0)
        }
    }
    impl core::fmt::Debug for Comp0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Comp0").field("comp0", &self.comp0()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Comp0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Comp0 {{ comp0: {=u32:?} }}", self.comp0())
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "BURTC Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Mode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "BURTC Enable."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Mode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Debug Mode Run Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn debugrun(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Debug Mode Run Enable."]
        #[inline(always)]
        pub const fn set_debugrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enable BURTC reset."]
        #[must_use]
        #[inline(always)]
        pub const fn rsten(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Enable BURTC reset."]
        #[inline(always)]
        pub const fn set_rsten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Compare clear enable."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0top(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Compare clear enable."]
        #[inline(always)]
        pub const fn set_comp0top(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Low power mode compare configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn lpcomp(&self) -> super::vals::Lpcomp {
            let val = (self.0 >> 5usize) & 0x07;
            super::vals::Lpcomp::from_bits(val as u8)
        }
        #[doc = "Low power mode compare configuration."]
        #[inline(always)]
        pub const fn set_lpcomp(&mut self, val: super::vals::Lpcomp) {
            self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
        }
        #[doc = "Select BURTC prescaler factor."]
        #[must_use]
        #[inline(always)]
        pub const fn presc(&self) -> super::vals::Presc {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Presc::from_bits(val as u8)
        }
        #[doc = "Select BURTC prescaler factor."]
        #[inline(always)]
        pub const fn set_presc(&mut self, val: super::vals::Presc) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "Select BURTC clock source."]
        #[must_use]
        #[inline(always)]
        pub const fn clksel(&self) -> super::vals::Clksel {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Clksel::from_bits(val as u8)
        }
        #[doc = "Select BURTC clock source."]
        #[inline(always)]
        pub const fn set_clksel(&mut self, val: super::vals::Clksel) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Backup mode timestamp enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bumodetsen(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Backup mode timestamp enable."]
        #[inline(always)]
        pub const fn set_bumodetsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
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
                .field("mode", &self.mode())
                .field("debugrun", &self.debugrun())
                .field("rsten", &self.rsten())
                .field("comp0top", &self.comp0top())
                .field("lpcomp", &self.lpcomp())
                .field("presc", &self.presc())
                .field("clksel", &self.clksel())
                .field("bumodetsen", &self.bumodetsen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ mode: {:?}, debugrun: {=bool:?}, rsten: {=bool:?}, comp0top: {=bool:?}, lpcomp: {:?}, presc: {:?}, clksel: {:?}, bumodetsen: {=bool:?} }}",
                self.mode(),
                self.debugrun(),
                self.rsten(),
                self.comp0top(),
                self.lpcomp(),
                self.presc(),
                self.clksel(),
                self.bumodetsen()
            )
        }
    }
    #[doc = "Freeze Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Freeze(pub u32);
    impl Freeze {
        #[doc = "Register Update Freeze."]
        #[must_use]
        #[inline(always)]
        pub const fn regfreeze(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Register Update Freeze."]
        #[inline(always)]
        pub const fn set_regfreeze(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Freeze {
        #[inline(always)]
        fn default() -> Freeze {
            Freeze(0)
        }
    }
    impl core::fmt::Debug for Freeze {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Freeze").field("regfreeze", &self.regfreeze()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Freeze {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Freeze {{ regfreeze: {=bool:?} }}", self.regfreeze())
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn of(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_of(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Compare match Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Compare match Interrupt Enable."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "LFXO failure Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxofail(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO failure Interrupt Enable."]
        #[inline(always)]
        pub const fn set_lfxofail(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("of", &self.of())
                .field("comp0", &self.comp0())
                .field("lfxofail", &self.lfxofail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ of: {=bool:?}, comp0: {=bool:?}, lfxofail: {=bool:?} }}",
                self.of(),
                self.comp0(),
                self.lfxofail()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn of(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_of(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Compare match Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Compare match Interrupt Flag."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "LFXO failure Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxofail(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO failure Interrupt Flag."]
        #[inline(always)]
        pub const fn set_lfxofail(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("of", &self.of())
                .field("comp0", &self.comp0())
                .field("lfxofail", &self.lfxofail())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ of: {=bool:?}, comp0: {=bool:?}, lfxofail: {=bool:?} }}",
                self.of(),
                self.comp0(),
                self.lfxofail()
            )
        }
    }
    #[doc = "LFXO."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lfxofdet(pub u32);
    impl Lfxofdet {
        #[doc = "LFXO failure detection configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn osc(&self) -> super::vals::Osc {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Osc::from_bits(val as u8)
        }
        #[doc = "LFXO failure detection configuration."]
        #[inline(always)]
        pub const fn set_osc(&mut self, val: super::vals::Osc) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "LFXO failure counter top value."]
        #[must_use]
        #[inline(always)]
        pub const fn top(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x1f;
            val as u8
        }
        #[doc = "LFXO failure counter top value."]
        #[inline(always)]
        pub const fn set_top(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 4usize)) | (((val as u32) & 0x1f) << 4usize);
        }
    }
    impl Default for Lfxofdet {
        #[inline(always)]
        fn default() -> Lfxofdet {
            Lfxofdet(0)
        }
    }
    impl core::fmt::Debug for Lfxofdet {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lfxofdet")
                .field("osc", &self.osc())
                .field("top", &self.top())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lfxofdet {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lfxofdet {{ osc: {:?}, top: {=u8:?} }}", self.osc(), self.top())
        }
    }
    #[doc = "Configuration Lock Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lock(pub u32);
    impl Lock {
        #[doc = "Configuration Lock Key."]
        #[must_use]
        #[inline(always)]
        pub const fn lockkey(&self) -> super::vals::Lockkey {
            let val = (self.0 >> 0usize) & 0xffff;
            super::vals::Lockkey::from_bits(val as u16)
        }
        #[doc = "Configuration Lock Key."]
        #[inline(always)]
        pub const fn set_lockkey(&mut self, val: super::vals::Lockkey) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val.to_bits() as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Lock {
        #[inline(always)]
        fn default() -> Lock {
            Lock(0)
        }
    }
    impl core::fmt::Debug for Lock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lock").field("lockkey", &self.lockkey()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lock {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lock {{ lockkey: {:?} }}", self.lockkey())
        }
    }
    #[doc = "Low power mode configuration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lpmode(pub u32);
    impl Lpmode {
        #[doc = "Low power mode configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn lpmode(&self) -> super::vals::Lpmode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Lpmode::from_bits(val as u8)
        }
        #[doc = "Low power mode configuration."]
        #[inline(always)]
        pub const fn set_lpmode(&mut self, val: super::vals::Lpmode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
    }
    impl Default for Lpmode {
        #[inline(always)]
        fn default() -> Lpmode {
            Lpmode(0)
        }
    }
    impl core::fmt::Debug for Lpmode {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lpmode").field("lpmode", &self.lpmode()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lpmode {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lpmode {{ lpmode: {:?} }}", self.lpmode())
        }
    }
    #[doc = "Retention RAM power-down Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Powerdown(pub u32);
    impl Powerdown {
        #[doc = "Retention RAM power-down."]
        #[must_use]
        #[inline(always)]
        pub const fn ram(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Retention RAM power-down."]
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
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret0Reg(pub u32);
    impl Ret0Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret0Reg {
        #[inline(always)]
        fn default() -> Ret0Reg {
            Ret0Reg(0)
        }
    }
    impl core::fmt::Debug for Ret0Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret0Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret0Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret0Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret100Reg(pub u32);
    impl Ret100Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret100Reg {
        #[inline(always)]
        fn default() -> Ret100Reg {
            Ret100Reg(0)
        }
    }
    impl core::fmt::Debug for Ret100Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret100Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret100Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret100Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret101Reg(pub u32);
    impl Ret101Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret101Reg {
        #[inline(always)]
        fn default() -> Ret101Reg {
            Ret101Reg(0)
        }
    }
    impl core::fmt::Debug for Ret101Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret101Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret101Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret101Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret102Reg(pub u32);
    impl Ret102Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret102Reg {
        #[inline(always)]
        fn default() -> Ret102Reg {
            Ret102Reg(0)
        }
    }
    impl core::fmt::Debug for Ret102Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret102Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret102Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret102Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret103Reg(pub u32);
    impl Ret103Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret103Reg {
        #[inline(always)]
        fn default() -> Ret103Reg {
            Ret103Reg(0)
        }
    }
    impl core::fmt::Debug for Ret103Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret103Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret103Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret103Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret104Reg(pub u32);
    impl Ret104Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret104Reg {
        #[inline(always)]
        fn default() -> Ret104Reg {
            Ret104Reg(0)
        }
    }
    impl core::fmt::Debug for Ret104Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret104Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret104Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret104Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret105Reg(pub u32);
    impl Ret105Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret105Reg {
        #[inline(always)]
        fn default() -> Ret105Reg {
            Ret105Reg(0)
        }
    }
    impl core::fmt::Debug for Ret105Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret105Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret105Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret105Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret106Reg(pub u32);
    impl Ret106Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret106Reg {
        #[inline(always)]
        fn default() -> Ret106Reg {
            Ret106Reg(0)
        }
    }
    impl core::fmt::Debug for Ret106Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret106Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret106Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret106Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret107Reg(pub u32);
    impl Ret107Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret107Reg {
        #[inline(always)]
        fn default() -> Ret107Reg {
            Ret107Reg(0)
        }
    }
    impl core::fmt::Debug for Ret107Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret107Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret107Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret107Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret108Reg(pub u32);
    impl Ret108Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret108Reg {
        #[inline(always)]
        fn default() -> Ret108Reg {
            Ret108Reg(0)
        }
    }
    impl core::fmt::Debug for Ret108Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret108Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret108Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret108Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret109Reg(pub u32);
    impl Ret109Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret109Reg {
        #[inline(always)]
        fn default() -> Ret109Reg {
            Ret109Reg(0)
        }
    }
    impl core::fmt::Debug for Ret109Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret109Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret109Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret109Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret10Reg(pub u32);
    impl Ret10Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret10Reg {
        #[inline(always)]
        fn default() -> Ret10Reg {
            Ret10Reg(0)
        }
    }
    impl core::fmt::Debug for Ret10Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret10Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret10Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret10Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret110Reg(pub u32);
    impl Ret110Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret110Reg {
        #[inline(always)]
        fn default() -> Ret110Reg {
            Ret110Reg(0)
        }
    }
    impl core::fmt::Debug for Ret110Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret110Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret110Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret110Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret111Reg(pub u32);
    impl Ret111Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret111Reg {
        #[inline(always)]
        fn default() -> Ret111Reg {
            Ret111Reg(0)
        }
    }
    impl core::fmt::Debug for Ret111Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret111Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret111Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret111Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret112Reg(pub u32);
    impl Ret112Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret112Reg {
        #[inline(always)]
        fn default() -> Ret112Reg {
            Ret112Reg(0)
        }
    }
    impl core::fmt::Debug for Ret112Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret112Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret112Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret112Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret113Reg(pub u32);
    impl Ret113Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret113Reg {
        #[inline(always)]
        fn default() -> Ret113Reg {
            Ret113Reg(0)
        }
    }
    impl core::fmt::Debug for Ret113Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret113Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret113Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret113Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret114Reg(pub u32);
    impl Ret114Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret114Reg {
        #[inline(always)]
        fn default() -> Ret114Reg {
            Ret114Reg(0)
        }
    }
    impl core::fmt::Debug for Ret114Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret114Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret114Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret114Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret115Reg(pub u32);
    impl Ret115Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret115Reg {
        #[inline(always)]
        fn default() -> Ret115Reg {
            Ret115Reg(0)
        }
    }
    impl core::fmt::Debug for Ret115Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret115Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret115Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret115Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret116Reg(pub u32);
    impl Ret116Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret116Reg {
        #[inline(always)]
        fn default() -> Ret116Reg {
            Ret116Reg(0)
        }
    }
    impl core::fmt::Debug for Ret116Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret116Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret116Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret116Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret117Reg(pub u32);
    impl Ret117Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret117Reg {
        #[inline(always)]
        fn default() -> Ret117Reg {
            Ret117Reg(0)
        }
    }
    impl core::fmt::Debug for Ret117Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret117Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret117Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret117Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret118Reg(pub u32);
    impl Ret118Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret118Reg {
        #[inline(always)]
        fn default() -> Ret118Reg {
            Ret118Reg(0)
        }
    }
    impl core::fmt::Debug for Ret118Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret118Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret118Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret118Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret119Reg(pub u32);
    impl Ret119Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret119Reg {
        #[inline(always)]
        fn default() -> Ret119Reg {
            Ret119Reg(0)
        }
    }
    impl core::fmt::Debug for Ret119Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret119Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret119Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret119Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret11Reg(pub u32);
    impl Ret11Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret11Reg {
        #[inline(always)]
        fn default() -> Ret11Reg {
            Ret11Reg(0)
        }
    }
    impl core::fmt::Debug for Ret11Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret11Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret11Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret11Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret120Reg(pub u32);
    impl Ret120Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret120Reg {
        #[inline(always)]
        fn default() -> Ret120Reg {
            Ret120Reg(0)
        }
    }
    impl core::fmt::Debug for Ret120Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret120Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret120Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret120Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret121Reg(pub u32);
    impl Ret121Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret121Reg {
        #[inline(always)]
        fn default() -> Ret121Reg {
            Ret121Reg(0)
        }
    }
    impl core::fmt::Debug for Ret121Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret121Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret121Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret121Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret122Reg(pub u32);
    impl Ret122Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret122Reg {
        #[inline(always)]
        fn default() -> Ret122Reg {
            Ret122Reg(0)
        }
    }
    impl core::fmt::Debug for Ret122Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret122Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret122Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret122Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret123Reg(pub u32);
    impl Ret123Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret123Reg {
        #[inline(always)]
        fn default() -> Ret123Reg {
            Ret123Reg(0)
        }
    }
    impl core::fmt::Debug for Ret123Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret123Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret123Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret123Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret124Reg(pub u32);
    impl Ret124Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret124Reg {
        #[inline(always)]
        fn default() -> Ret124Reg {
            Ret124Reg(0)
        }
    }
    impl core::fmt::Debug for Ret124Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret124Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret124Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret124Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret125Reg(pub u32);
    impl Ret125Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret125Reg {
        #[inline(always)]
        fn default() -> Ret125Reg {
            Ret125Reg(0)
        }
    }
    impl core::fmt::Debug for Ret125Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret125Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret125Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret125Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret126Reg(pub u32);
    impl Ret126Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret126Reg {
        #[inline(always)]
        fn default() -> Ret126Reg {
            Ret126Reg(0)
        }
    }
    impl core::fmt::Debug for Ret126Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret126Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret126Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret126Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret127Reg(pub u32);
    impl Ret127Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret127Reg {
        #[inline(always)]
        fn default() -> Ret127Reg {
            Ret127Reg(0)
        }
    }
    impl core::fmt::Debug for Ret127Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret127Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret127Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret127Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret12Reg(pub u32);
    impl Ret12Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret12Reg {
        #[inline(always)]
        fn default() -> Ret12Reg {
            Ret12Reg(0)
        }
    }
    impl core::fmt::Debug for Ret12Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret12Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret12Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret12Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret13Reg(pub u32);
    impl Ret13Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret13Reg {
        #[inline(always)]
        fn default() -> Ret13Reg {
            Ret13Reg(0)
        }
    }
    impl core::fmt::Debug for Ret13Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret13Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret13Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret13Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret14Reg(pub u32);
    impl Ret14Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret14Reg {
        #[inline(always)]
        fn default() -> Ret14Reg {
            Ret14Reg(0)
        }
    }
    impl core::fmt::Debug for Ret14Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret14Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret14Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret14Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret15Reg(pub u32);
    impl Ret15Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret15Reg {
        #[inline(always)]
        fn default() -> Ret15Reg {
            Ret15Reg(0)
        }
    }
    impl core::fmt::Debug for Ret15Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret15Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret15Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret15Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret16Reg(pub u32);
    impl Ret16Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret16Reg {
        #[inline(always)]
        fn default() -> Ret16Reg {
            Ret16Reg(0)
        }
    }
    impl core::fmt::Debug for Ret16Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret16Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret16Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret16Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret17Reg(pub u32);
    impl Ret17Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret17Reg {
        #[inline(always)]
        fn default() -> Ret17Reg {
            Ret17Reg(0)
        }
    }
    impl core::fmt::Debug for Ret17Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret17Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret17Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret17Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret18Reg(pub u32);
    impl Ret18Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret18Reg {
        #[inline(always)]
        fn default() -> Ret18Reg {
            Ret18Reg(0)
        }
    }
    impl core::fmt::Debug for Ret18Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret18Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret18Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret18Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret19Reg(pub u32);
    impl Ret19Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret19Reg {
        #[inline(always)]
        fn default() -> Ret19Reg {
            Ret19Reg(0)
        }
    }
    impl core::fmt::Debug for Ret19Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret19Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret19Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret19Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret1Reg(pub u32);
    impl Ret1Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret1Reg {
        #[inline(always)]
        fn default() -> Ret1Reg {
            Ret1Reg(0)
        }
    }
    impl core::fmt::Debug for Ret1Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret1Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret1Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret1Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret20Reg(pub u32);
    impl Ret20Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret20Reg {
        #[inline(always)]
        fn default() -> Ret20Reg {
            Ret20Reg(0)
        }
    }
    impl core::fmt::Debug for Ret20Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret20Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret20Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret20Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret21Reg(pub u32);
    impl Ret21Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret21Reg {
        #[inline(always)]
        fn default() -> Ret21Reg {
            Ret21Reg(0)
        }
    }
    impl core::fmt::Debug for Ret21Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret21Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret21Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret21Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret22Reg(pub u32);
    impl Ret22Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret22Reg {
        #[inline(always)]
        fn default() -> Ret22Reg {
            Ret22Reg(0)
        }
    }
    impl core::fmt::Debug for Ret22Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret22Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret22Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret22Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret23Reg(pub u32);
    impl Ret23Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret23Reg {
        #[inline(always)]
        fn default() -> Ret23Reg {
            Ret23Reg(0)
        }
    }
    impl core::fmt::Debug for Ret23Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret23Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret23Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret23Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret24Reg(pub u32);
    impl Ret24Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret24Reg {
        #[inline(always)]
        fn default() -> Ret24Reg {
            Ret24Reg(0)
        }
    }
    impl core::fmt::Debug for Ret24Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret24Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret24Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret24Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret25Reg(pub u32);
    impl Ret25Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret25Reg {
        #[inline(always)]
        fn default() -> Ret25Reg {
            Ret25Reg(0)
        }
    }
    impl core::fmt::Debug for Ret25Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret25Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret25Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret25Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret26Reg(pub u32);
    impl Ret26Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret26Reg {
        #[inline(always)]
        fn default() -> Ret26Reg {
            Ret26Reg(0)
        }
    }
    impl core::fmt::Debug for Ret26Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret26Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret26Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret26Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret27Reg(pub u32);
    impl Ret27Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret27Reg {
        #[inline(always)]
        fn default() -> Ret27Reg {
            Ret27Reg(0)
        }
    }
    impl core::fmt::Debug for Ret27Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret27Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret27Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret27Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret28Reg(pub u32);
    impl Ret28Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret28Reg {
        #[inline(always)]
        fn default() -> Ret28Reg {
            Ret28Reg(0)
        }
    }
    impl core::fmt::Debug for Ret28Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret28Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret28Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret28Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret29Reg(pub u32);
    impl Ret29Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret29Reg {
        #[inline(always)]
        fn default() -> Ret29Reg {
            Ret29Reg(0)
        }
    }
    impl core::fmt::Debug for Ret29Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret29Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret29Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret29Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret2Reg(pub u32);
    impl Ret2Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret2Reg {
        #[inline(always)]
        fn default() -> Ret2Reg {
            Ret2Reg(0)
        }
    }
    impl core::fmt::Debug for Ret2Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret2Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret2Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret2Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret30Reg(pub u32);
    impl Ret30Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret30Reg {
        #[inline(always)]
        fn default() -> Ret30Reg {
            Ret30Reg(0)
        }
    }
    impl core::fmt::Debug for Ret30Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret30Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret30Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret30Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret31Reg(pub u32);
    impl Ret31Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret31Reg {
        #[inline(always)]
        fn default() -> Ret31Reg {
            Ret31Reg(0)
        }
    }
    impl core::fmt::Debug for Ret31Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret31Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret31Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret31Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret32Reg(pub u32);
    impl Ret32Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret32Reg {
        #[inline(always)]
        fn default() -> Ret32Reg {
            Ret32Reg(0)
        }
    }
    impl core::fmt::Debug for Ret32Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret32Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret32Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret32Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret33Reg(pub u32);
    impl Ret33Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret33Reg {
        #[inline(always)]
        fn default() -> Ret33Reg {
            Ret33Reg(0)
        }
    }
    impl core::fmt::Debug for Ret33Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret33Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret33Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret33Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret34Reg(pub u32);
    impl Ret34Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret34Reg {
        #[inline(always)]
        fn default() -> Ret34Reg {
            Ret34Reg(0)
        }
    }
    impl core::fmt::Debug for Ret34Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret34Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret34Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret34Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret35Reg(pub u32);
    impl Ret35Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret35Reg {
        #[inline(always)]
        fn default() -> Ret35Reg {
            Ret35Reg(0)
        }
    }
    impl core::fmt::Debug for Ret35Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret35Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret35Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret35Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret36Reg(pub u32);
    impl Ret36Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret36Reg {
        #[inline(always)]
        fn default() -> Ret36Reg {
            Ret36Reg(0)
        }
    }
    impl core::fmt::Debug for Ret36Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret36Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret36Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret36Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret37Reg(pub u32);
    impl Ret37Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret37Reg {
        #[inline(always)]
        fn default() -> Ret37Reg {
            Ret37Reg(0)
        }
    }
    impl core::fmt::Debug for Ret37Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret37Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret37Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret37Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret38Reg(pub u32);
    impl Ret38Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret38Reg {
        #[inline(always)]
        fn default() -> Ret38Reg {
            Ret38Reg(0)
        }
    }
    impl core::fmt::Debug for Ret38Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret38Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret38Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret38Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret39Reg(pub u32);
    impl Ret39Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret39Reg {
        #[inline(always)]
        fn default() -> Ret39Reg {
            Ret39Reg(0)
        }
    }
    impl core::fmt::Debug for Ret39Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret39Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret39Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret39Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret3Reg(pub u32);
    impl Ret3Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret3Reg {
        #[inline(always)]
        fn default() -> Ret3Reg {
            Ret3Reg(0)
        }
    }
    impl core::fmt::Debug for Ret3Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret3Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret3Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret3Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret40Reg(pub u32);
    impl Ret40Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret40Reg {
        #[inline(always)]
        fn default() -> Ret40Reg {
            Ret40Reg(0)
        }
    }
    impl core::fmt::Debug for Ret40Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret40Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret40Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret40Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret41Reg(pub u32);
    impl Ret41Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret41Reg {
        #[inline(always)]
        fn default() -> Ret41Reg {
            Ret41Reg(0)
        }
    }
    impl core::fmt::Debug for Ret41Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret41Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret41Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret41Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret42Reg(pub u32);
    impl Ret42Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret42Reg {
        #[inline(always)]
        fn default() -> Ret42Reg {
            Ret42Reg(0)
        }
    }
    impl core::fmt::Debug for Ret42Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret42Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret42Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret42Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret43Reg(pub u32);
    impl Ret43Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret43Reg {
        #[inline(always)]
        fn default() -> Ret43Reg {
            Ret43Reg(0)
        }
    }
    impl core::fmt::Debug for Ret43Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret43Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret43Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret43Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret44Reg(pub u32);
    impl Ret44Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret44Reg {
        #[inline(always)]
        fn default() -> Ret44Reg {
            Ret44Reg(0)
        }
    }
    impl core::fmt::Debug for Ret44Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret44Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret44Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret44Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret45Reg(pub u32);
    impl Ret45Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret45Reg {
        #[inline(always)]
        fn default() -> Ret45Reg {
            Ret45Reg(0)
        }
    }
    impl core::fmt::Debug for Ret45Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret45Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret45Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret45Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret46Reg(pub u32);
    impl Ret46Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret46Reg {
        #[inline(always)]
        fn default() -> Ret46Reg {
            Ret46Reg(0)
        }
    }
    impl core::fmt::Debug for Ret46Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret46Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret46Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret46Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret47Reg(pub u32);
    impl Ret47Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret47Reg {
        #[inline(always)]
        fn default() -> Ret47Reg {
            Ret47Reg(0)
        }
    }
    impl core::fmt::Debug for Ret47Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret47Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret47Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret47Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret48Reg(pub u32);
    impl Ret48Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret48Reg {
        #[inline(always)]
        fn default() -> Ret48Reg {
            Ret48Reg(0)
        }
    }
    impl core::fmt::Debug for Ret48Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret48Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret48Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret48Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret49Reg(pub u32);
    impl Ret49Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret49Reg {
        #[inline(always)]
        fn default() -> Ret49Reg {
            Ret49Reg(0)
        }
    }
    impl core::fmt::Debug for Ret49Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret49Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret49Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret49Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret4Reg(pub u32);
    impl Ret4Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret4Reg {
        #[inline(always)]
        fn default() -> Ret4Reg {
            Ret4Reg(0)
        }
    }
    impl core::fmt::Debug for Ret4Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret4Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret4Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret4Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret50Reg(pub u32);
    impl Ret50Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret50Reg {
        #[inline(always)]
        fn default() -> Ret50Reg {
            Ret50Reg(0)
        }
    }
    impl core::fmt::Debug for Ret50Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret50Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret50Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret50Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret51Reg(pub u32);
    impl Ret51Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret51Reg {
        #[inline(always)]
        fn default() -> Ret51Reg {
            Ret51Reg(0)
        }
    }
    impl core::fmt::Debug for Ret51Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret51Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret51Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret51Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret52Reg(pub u32);
    impl Ret52Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret52Reg {
        #[inline(always)]
        fn default() -> Ret52Reg {
            Ret52Reg(0)
        }
    }
    impl core::fmt::Debug for Ret52Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret52Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret52Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret52Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret53Reg(pub u32);
    impl Ret53Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret53Reg {
        #[inline(always)]
        fn default() -> Ret53Reg {
            Ret53Reg(0)
        }
    }
    impl core::fmt::Debug for Ret53Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret53Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret53Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret53Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret54Reg(pub u32);
    impl Ret54Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret54Reg {
        #[inline(always)]
        fn default() -> Ret54Reg {
            Ret54Reg(0)
        }
    }
    impl core::fmt::Debug for Ret54Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret54Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret54Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret54Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret55Reg(pub u32);
    impl Ret55Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret55Reg {
        #[inline(always)]
        fn default() -> Ret55Reg {
            Ret55Reg(0)
        }
    }
    impl core::fmt::Debug for Ret55Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret55Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret55Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret55Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret56Reg(pub u32);
    impl Ret56Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret56Reg {
        #[inline(always)]
        fn default() -> Ret56Reg {
            Ret56Reg(0)
        }
    }
    impl core::fmt::Debug for Ret56Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret56Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret56Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret56Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret57Reg(pub u32);
    impl Ret57Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret57Reg {
        #[inline(always)]
        fn default() -> Ret57Reg {
            Ret57Reg(0)
        }
    }
    impl core::fmt::Debug for Ret57Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret57Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret57Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret57Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret58Reg(pub u32);
    impl Ret58Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret58Reg {
        #[inline(always)]
        fn default() -> Ret58Reg {
            Ret58Reg(0)
        }
    }
    impl core::fmt::Debug for Ret58Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret58Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret58Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret58Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret59Reg(pub u32);
    impl Ret59Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret59Reg {
        #[inline(always)]
        fn default() -> Ret59Reg {
            Ret59Reg(0)
        }
    }
    impl core::fmt::Debug for Ret59Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret59Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret59Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret59Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret5Reg(pub u32);
    impl Ret5Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret5Reg {
        #[inline(always)]
        fn default() -> Ret5Reg {
            Ret5Reg(0)
        }
    }
    impl core::fmt::Debug for Ret5Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret5Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret5Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret5Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret60Reg(pub u32);
    impl Ret60Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret60Reg {
        #[inline(always)]
        fn default() -> Ret60Reg {
            Ret60Reg(0)
        }
    }
    impl core::fmt::Debug for Ret60Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret60Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret60Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret60Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret61Reg(pub u32);
    impl Ret61Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret61Reg {
        #[inline(always)]
        fn default() -> Ret61Reg {
            Ret61Reg(0)
        }
    }
    impl core::fmt::Debug for Ret61Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret61Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret61Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret61Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret62Reg(pub u32);
    impl Ret62Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret62Reg {
        #[inline(always)]
        fn default() -> Ret62Reg {
            Ret62Reg(0)
        }
    }
    impl core::fmt::Debug for Ret62Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret62Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret62Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret62Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret63Reg(pub u32);
    impl Ret63Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret63Reg {
        #[inline(always)]
        fn default() -> Ret63Reg {
            Ret63Reg(0)
        }
    }
    impl core::fmt::Debug for Ret63Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret63Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret63Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret63Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret64Reg(pub u32);
    impl Ret64Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret64Reg {
        #[inline(always)]
        fn default() -> Ret64Reg {
            Ret64Reg(0)
        }
    }
    impl core::fmt::Debug for Ret64Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret64Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret64Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret64Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret65Reg(pub u32);
    impl Ret65Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret65Reg {
        #[inline(always)]
        fn default() -> Ret65Reg {
            Ret65Reg(0)
        }
    }
    impl core::fmt::Debug for Ret65Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret65Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret65Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret65Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret66Reg(pub u32);
    impl Ret66Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret66Reg {
        #[inline(always)]
        fn default() -> Ret66Reg {
            Ret66Reg(0)
        }
    }
    impl core::fmt::Debug for Ret66Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret66Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret66Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret66Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret67Reg(pub u32);
    impl Ret67Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret67Reg {
        #[inline(always)]
        fn default() -> Ret67Reg {
            Ret67Reg(0)
        }
    }
    impl core::fmt::Debug for Ret67Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret67Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret67Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret67Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret68Reg(pub u32);
    impl Ret68Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret68Reg {
        #[inline(always)]
        fn default() -> Ret68Reg {
            Ret68Reg(0)
        }
    }
    impl core::fmt::Debug for Ret68Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret68Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret68Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret68Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret69Reg(pub u32);
    impl Ret69Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret69Reg {
        #[inline(always)]
        fn default() -> Ret69Reg {
            Ret69Reg(0)
        }
    }
    impl core::fmt::Debug for Ret69Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret69Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret69Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret69Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret6Reg(pub u32);
    impl Ret6Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret6Reg {
        #[inline(always)]
        fn default() -> Ret6Reg {
            Ret6Reg(0)
        }
    }
    impl core::fmt::Debug for Ret6Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret6Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret6Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret6Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret70Reg(pub u32);
    impl Ret70Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret70Reg {
        #[inline(always)]
        fn default() -> Ret70Reg {
            Ret70Reg(0)
        }
    }
    impl core::fmt::Debug for Ret70Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret70Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret70Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret70Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret71Reg(pub u32);
    impl Ret71Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret71Reg {
        #[inline(always)]
        fn default() -> Ret71Reg {
            Ret71Reg(0)
        }
    }
    impl core::fmt::Debug for Ret71Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret71Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret71Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret71Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret72Reg(pub u32);
    impl Ret72Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret72Reg {
        #[inline(always)]
        fn default() -> Ret72Reg {
            Ret72Reg(0)
        }
    }
    impl core::fmt::Debug for Ret72Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret72Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret72Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret72Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret73Reg(pub u32);
    impl Ret73Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret73Reg {
        #[inline(always)]
        fn default() -> Ret73Reg {
            Ret73Reg(0)
        }
    }
    impl core::fmt::Debug for Ret73Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret73Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret73Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret73Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret74Reg(pub u32);
    impl Ret74Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret74Reg {
        #[inline(always)]
        fn default() -> Ret74Reg {
            Ret74Reg(0)
        }
    }
    impl core::fmt::Debug for Ret74Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret74Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret74Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret74Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret75Reg(pub u32);
    impl Ret75Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret75Reg {
        #[inline(always)]
        fn default() -> Ret75Reg {
            Ret75Reg(0)
        }
    }
    impl core::fmt::Debug for Ret75Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret75Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret75Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret75Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret76Reg(pub u32);
    impl Ret76Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret76Reg {
        #[inline(always)]
        fn default() -> Ret76Reg {
            Ret76Reg(0)
        }
    }
    impl core::fmt::Debug for Ret76Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret76Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret76Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret76Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret77Reg(pub u32);
    impl Ret77Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret77Reg {
        #[inline(always)]
        fn default() -> Ret77Reg {
            Ret77Reg(0)
        }
    }
    impl core::fmt::Debug for Ret77Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret77Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret77Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret77Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret78Reg(pub u32);
    impl Ret78Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret78Reg {
        #[inline(always)]
        fn default() -> Ret78Reg {
            Ret78Reg(0)
        }
    }
    impl core::fmt::Debug for Ret78Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret78Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret78Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret78Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret79Reg(pub u32);
    impl Ret79Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret79Reg {
        #[inline(always)]
        fn default() -> Ret79Reg {
            Ret79Reg(0)
        }
    }
    impl core::fmt::Debug for Ret79Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret79Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret79Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret79Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret7Reg(pub u32);
    impl Ret7Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret7Reg {
        #[inline(always)]
        fn default() -> Ret7Reg {
            Ret7Reg(0)
        }
    }
    impl core::fmt::Debug for Ret7Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret7Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret7Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret7Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret80Reg(pub u32);
    impl Ret80Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret80Reg {
        #[inline(always)]
        fn default() -> Ret80Reg {
            Ret80Reg(0)
        }
    }
    impl core::fmt::Debug for Ret80Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret80Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret80Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret80Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret81Reg(pub u32);
    impl Ret81Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret81Reg {
        #[inline(always)]
        fn default() -> Ret81Reg {
            Ret81Reg(0)
        }
    }
    impl core::fmt::Debug for Ret81Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret81Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret81Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret81Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret82Reg(pub u32);
    impl Ret82Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret82Reg {
        #[inline(always)]
        fn default() -> Ret82Reg {
            Ret82Reg(0)
        }
    }
    impl core::fmt::Debug for Ret82Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret82Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret82Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret82Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret83Reg(pub u32);
    impl Ret83Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret83Reg {
        #[inline(always)]
        fn default() -> Ret83Reg {
            Ret83Reg(0)
        }
    }
    impl core::fmt::Debug for Ret83Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret83Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret83Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret83Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret84Reg(pub u32);
    impl Ret84Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret84Reg {
        #[inline(always)]
        fn default() -> Ret84Reg {
            Ret84Reg(0)
        }
    }
    impl core::fmt::Debug for Ret84Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret84Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret84Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret84Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret85Reg(pub u32);
    impl Ret85Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret85Reg {
        #[inline(always)]
        fn default() -> Ret85Reg {
            Ret85Reg(0)
        }
    }
    impl core::fmt::Debug for Ret85Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret85Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret85Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret85Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret86Reg(pub u32);
    impl Ret86Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret86Reg {
        #[inline(always)]
        fn default() -> Ret86Reg {
            Ret86Reg(0)
        }
    }
    impl core::fmt::Debug for Ret86Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret86Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret86Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret86Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret87Reg(pub u32);
    impl Ret87Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret87Reg {
        #[inline(always)]
        fn default() -> Ret87Reg {
            Ret87Reg(0)
        }
    }
    impl core::fmt::Debug for Ret87Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret87Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret87Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret87Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret88Reg(pub u32);
    impl Ret88Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret88Reg {
        #[inline(always)]
        fn default() -> Ret88Reg {
            Ret88Reg(0)
        }
    }
    impl core::fmt::Debug for Ret88Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret88Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret88Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret88Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret89Reg(pub u32);
    impl Ret89Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret89Reg {
        #[inline(always)]
        fn default() -> Ret89Reg {
            Ret89Reg(0)
        }
    }
    impl core::fmt::Debug for Ret89Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret89Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret89Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret89Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret8Reg(pub u32);
    impl Ret8Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret8Reg {
        #[inline(always)]
        fn default() -> Ret8Reg {
            Ret8Reg(0)
        }
    }
    impl core::fmt::Debug for Ret8Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret8Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret8Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret8Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret90Reg(pub u32);
    impl Ret90Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret90Reg {
        #[inline(always)]
        fn default() -> Ret90Reg {
            Ret90Reg(0)
        }
    }
    impl core::fmt::Debug for Ret90Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret90Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret90Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret90Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret91Reg(pub u32);
    impl Ret91Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret91Reg {
        #[inline(always)]
        fn default() -> Ret91Reg {
            Ret91Reg(0)
        }
    }
    impl core::fmt::Debug for Ret91Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret91Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret91Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret91Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret92Reg(pub u32);
    impl Ret92Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret92Reg {
        #[inline(always)]
        fn default() -> Ret92Reg {
            Ret92Reg(0)
        }
    }
    impl core::fmt::Debug for Ret92Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret92Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret92Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret92Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret93Reg(pub u32);
    impl Ret93Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret93Reg {
        #[inline(always)]
        fn default() -> Ret93Reg {
            Ret93Reg(0)
        }
    }
    impl core::fmt::Debug for Ret93Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret93Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret93Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret93Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret94Reg(pub u32);
    impl Ret94Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret94Reg {
        #[inline(always)]
        fn default() -> Ret94Reg {
            Ret94Reg(0)
        }
    }
    impl core::fmt::Debug for Ret94Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret94Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret94Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret94Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret95Reg(pub u32);
    impl Ret95Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret95Reg {
        #[inline(always)]
        fn default() -> Ret95Reg {
            Ret95Reg(0)
        }
    }
    impl core::fmt::Debug for Ret95Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret95Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret95Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret95Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret96Reg(pub u32);
    impl Ret96Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret96Reg {
        #[inline(always)]
        fn default() -> Ret96Reg {
            Ret96Reg(0)
        }
    }
    impl core::fmt::Debug for Ret96Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret96Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret96Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret96Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret97Reg(pub u32);
    impl Ret97Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret97Reg {
        #[inline(always)]
        fn default() -> Ret97Reg {
            Ret97Reg(0)
        }
    }
    impl core::fmt::Debug for Ret97Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret97Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret97Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret97Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret98Reg(pub u32);
    impl Ret98Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret98Reg {
        #[inline(always)]
        fn default() -> Ret98Reg {
            Ret98Reg(0)
        }
    }
    impl core::fmt::Debug for Ret98Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret98Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret98Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret98Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret99Reg(pub u32);
    impl Ret99Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret99Reg {
        #[inline(always)]
        fn default() -> Ret99Reg {
            Ret99Reg(0)
        }
    }
    impl core::fmt::Debug for Ret99Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret99Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret99Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret99Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Retention Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ret9Reg(pub u32);
    impl Ret9Reg {
        #[doc = "General Purpose Retention Register."]
        #[must_use]
        #[inline(always)]
        pub const fn reg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "General Purpose Retention Register."]
        #[inline(always)]
        pub const fn set_reg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ret9Reg {
        #[inline(always)]
        fn default() -> Ret9Reg {
            Ret9Reg(0)
        }
    }
    impl core::fmt::Debug for Ret9Reg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ret9Reg").field("reg", &self.reg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ret9Reg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ret9Reg {{ reg: {=u32:?} }}", self.reg())
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Low power mode active."]
        #[must_use]
        #[inline(always)]
        pub const fn lpmodeact(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Low power mode active."]
        #[inline(always)]
        pub const fn set_lpmodeact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Timestamp for backup mode entry stored."]
        #[must_use]
        #[inline(always)]
        pub const fn bumodets(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Timestamp for backup mode entry stored."]
        #[inline(always)]
        pub const fn set_bumodets(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "RAM write error."]
        #[must_use]
        #[inline(always)]
        pub const fn ramwerr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "RAM write error."]
        #[inline(always)]
        pub const fn set_ramwerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("lpmodeact", &self.lpmodeact())
                .field("bumodets", &self.bumodets())
                .field("ramwerr", &self.ramwerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ lpmodeact: {=bool:?}, bumodets: {=bool:?}, ramwerr: {=bool:?} }}",
                self.lpmodeact(),
                self.bumodets(),
                self.ramwerr()
            )
        }
    }
    #[doc = "Synchronization Busy Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Syncbusy(pub u32);
    impl Syncbusy {
        #[doc = "LPMODE Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn lpmode(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LPMODE Register Busy."]
        #[inline(always)]
        pub const fn set_lpmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "COMP0 Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "COMP0 Register Busy."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("lpmode", &self.lpmode())
                .field("comp0", &self.comp0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Syncbusy {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Syncbusy {{ lpmode: {=bool:?}, comp0: {=bool:?} }}",
                self.lpmode(),
                self.comp0()
            )
        }
    }
    #[doc = "Backup mode timestamp."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timestamp(pub u32);
    impl Timestamp {
        #[doc = "Backup mode timestamp."]
        #[must_use]
        #[inline(always)]
        pub const fn timestamp(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Backup mode timestamp."]
        #[inline(always)]
        pub const fn set_timestamp(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Timestamp {
        #[inline(always)]
        fn default() -> Timestamp {
            Timestamp(0)
        }
    }
    impl core::fmt::Debug for Timestamp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timestamp")
                .field("timestamp", &self.timestamp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timestamp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Timestamp {{ timestamp: {=u32:?} }}", self.timestamp())
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clksel {
        #[doc = "No clock source selected for BURTC."]
        None = 0x0,
        #[doc = "LFRCO selected as BURTC clock source."]
        Lfrco = 0x01,
        #[doc = "LFXO selected as BURTC clock source."]
        Lfxo = 0x02,
        #[doc = "ULFRCO selected as BURTC clock source."]
        Ulfrco = 0x03,
    }
    impl Clksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clksel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clksel {
        #[inline(always)]
        fn from(val: u8) -> Clksel {
            Clksel::from_bits(val)
        }
    }
    impl From<Clksel> for u8 {
        #[inline(always)]
        fn from(val: Clksel) -> u8 {
            Clksel::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Lockkey(u16);
    impl Lockkey {
        pub const Unlocked: Self = Self(0x0);
        pub const Locked: Self = Self(0x01);
        #[doc = "Write this key to unlock the registers. Any other value locks them."]
        pub const Unlock: Self = Self(0xaee8);
    }
    impl Lockkey {
        pub const fn from_bits(val: u16) -> Lockkey {
            Self(val & 0xffff)
        }
        pub const fn to_bits(self) -> u16 {
            self.0
        }
    }
    impl core::fmt::Debug for Lockkey {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x0 => f.write_str("Unlocked"),
                0x01 => f.write_str("Locked"),
                0xaee8 => f.write_str("Unlock"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lockkey {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x0 => defmt::write!(f, "Unlocked"),
                0x01 => defmt::write!(f, "Locked"),
                0xaee8 => defmt::write!(f, "Unlock"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u16> for Lockkey {
        #[inline(always)]
        fn from(val: u16) -> Lockkey {
            Lockkey::from_bits(val)
        }
    }
    impl From<Lockkey> for u16 {
        #[inline(always)]
        fn from(val: Lockkey) -> u16 {
            Lockkey::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lpcomp {
        #[doc = "Do not ignore any bits for compare match evaluation."]
        Ign0lsb = 0x0,
        #[doc = "The LSB of the counter is ignored for compare match evaluation."]
        Ign1lsb = 0x01,
        #[doc = "The two LSBs of the counter are ignored for compare match evaluation."]
        Ign2lsb = 0x02,
        #[doc = "The three LSBs of the counter are ignored for compare match evaluation."]
        Ign3lsb = 0x03,
        #[doc = "The four LSBs of the counter are ignored for compare match evaluation."]
        Ign4lsb = 0x04,
        #[doc = "The five LSBs of the counter are ignored for compare match evaluation."]
        Ign5lsb = 0x05,
        #[doc = "The six LSBs of the counter are ignored for compare match evaluation."]
        Ign6lsb = 0x06,
        #[doc = "The seven LSBs of the counter are ignored for compare match evaluation."]
        Ign7lsb = 0x07,
    }
    impl Lpcomp {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lpcomp {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lpcomp {
        #[inline(always)]
        fn from(val: u8) -> Lpcomp {
            Lpcomp::from_bits(val)
        }
    }
    impl From<Lpcomp> for u8 {
        #[inline(always)]
        fn from(val: Lpcomp) -> u8 {
            Lpcomp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lpmode {
        #[doc = "Low power mode is disabled."]
        Disable = 0x0,
        #[doc = "Low power mode always enabled."]
        Enable = 0x01,
        #[doc = "Low power mode enabled in backup mode."]
        Buen = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Lpmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lpmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lpmode {
        #[inline(always)]
        fn from(val: u8) -> Lpmode {
            Lpmode::from_bits(val)
        }
    }
    impl From<Lpmode> for u8 {
        #[inline(always)]
        fn from(val: Lpmode) -> u8 {
            Lpmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode {
        #[doc = "The BURTC is disabled."]
        Disable = 0x0,
        #[doc = "The BURTC is in normal operating mode, operating in EM0-EM2. Oscillators must be enabled in CMU for use."]
        Em2en = 0x01,
        #[doc = "The BURTC is enabled in EM0-EM3. Will prevent CMU from disabling used oscillators all the way down to EM3."]
        Em3en = 0x02,
        #[doc = "The BURTC is enabled in EM0-EM4. Will prevent CMU from disabling used oscillators all the way down to EM4."]
        Em4en = 0x03,
    }
    impl Mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mode {
        #[inline(always)]
        fn from(val: u8) -> Mode {
            Mode::from_bits(val)
        }
    }
    impl From<Mode> for u8 {
        #[inline(always)]
        fn from(val: Mode) -> u8 {
            Mode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Osc {
        #[doc = "LFXO failure detection disabled."]
        Disable = 0x0,
        #[doc = "LFRCO used for LFXO failure detection."]
        Lfrco = 0x01,
        #[doc = "ULFRCO used for LFXO failure detection."]
        Ulfrco = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Osc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Osc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Osc {
        #[inline(always)]
        fn from(val: u8) -> Osc {
            Osc::from_bits(val)
        }
    }
    impl From<Osc> for u8 {
        #[inline(always)]
        fn from(val: Osc) -> u8 {
            Osc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Presc {
        #[doc = "No prescaling."]
        Div1 = 0x0,
        #[doc = "Prescaling factor of 2."]
        Div2 = 0x01,
        #[doc = "Prescaling factor of 4."]
        Div4 = 0x02,
        #[doc = "Prescaling factor of 8."]
        Div8 = 0x03,
        #[doc = "Prescaling factor of 16."]
        Div16 = 0x04,
        #[doc = "Prescaling factor of 32."]
        Div32 = 0x05,
        #[doc = "Prescaling factor of 64."]
        Div64 = 0x06,
        #[doc = "Prescaling factor of 128."]
        Div128 = 0x07,
    }
    impl Presc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Presc {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Presc {
        #[inline(always)]
        fn from(val: u8) -> Presc {
            Presc::from_bits(val)
        }
    }
    impl From<Presc> for u8 {
        #[inline(always)]
        fn from(val: Presc) -> u8 {
            Presc::to_bits(val)
        }
    }
}
