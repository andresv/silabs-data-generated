#[doc = "DMA peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dma {
    ptr: *mut u8,
}
unsafe impl Send for Dma {}
unsafe impl Sync for Dma {}
impl Dma {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DMA Status Registers."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "DMA Configuration Register."]
    #[inline(always)]
    pub const fn config(self) -> crate::common::Reg<regs::Config, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Channel Control Data Base Pointer Register."]
    #[inline(always)]
    pub const fn ctrlbase(self) -> crate::common::Reg<regs::Ctrlbase, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Channel Alternate Control Data Base Pointer Register."]
    #[inline(always)]
    pub const fn altctrlbase(self) -> crate::common::Reg<regs::Altctrlbase, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Channel Wait on Request Status Register."]
    #[inline(always)]
    pub const fn chwaitstatus(self) -> crate::common::Reg<regs::Chwaitstatus, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Channel Software Request Register."]
    #[inline(always)]
    pub const fn chswreq(self) -> crate::common::Reg<regs::Chswreq, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Channel Useburst Set Register."]
    #[inline(always)]
    pub const fn chusebursts(self) -> crate::common::Reg<regs::Chusebursts, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Channel Useburst Clear Register."]
    #[inline(always)]
    pub const fn chuseburstc(self) -> crate::common::Reg<regs::Chuseburstc, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Channel Request Mask Set Register."]
    #[inline(always)]
    pub const fn chreqmasks(self) -> crate::common::Reg<regs::Chreqmasks, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Channel Request Mask Clear Register."]
    #[inline(always)]
    pub const fn chreqmaskc(self) -> crate::common::Reg<regs::Chreqmaskc, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Channel Enable Set Register."]
    #[inline(always)]
    pub const fn chens(self) -> crate::common::Reg<regs::Chens, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Channel Enable Clear Register."]
    #[inline(always)]
    pub const fn chenc(self) -> crate::common::Reg<regs::Chenc, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Channel Alternate Set Register."]
    #[inline(always)]
    pub const fn chalts(self) -> crate::common::Reg<regs::Chalts, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Channel Alternate Clear Register."]
    #[inline(always)]
    pub const fn chaltc(self) -> crate::common::Reg<regs::Chaltc, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Channel Priority Set Register."]
    #[inline(always)]
    pub const fn chpris(self) -> crate::common::Reg<regs::Chpris, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Channel Priority Clear Register."]
    #[inline(always)]
    pub const fn chpric(self) -> crate::common::Reg<regs::Chpric, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Bus Error Clear Register."]
    #[inline(always)]
    pub const fn errorc(self) -> crate::common::Reg<regs::Errorc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Channel Request Status."]
    #[inline(always)]
    pub const fn chreqstatus(self) -> crate::common::Reg<regs::Chreqstatus, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e10usize) as _) }
    }
    #[doc = "Channel Single Request Status."]
    #[inline(always)]
    pub const fn chsreqstatus(self) -> crate::common::Reg<regs::Chsreqstatus, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e18usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1000usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1004usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1008usize) as _) }
    }
    #[doc = "Interrupt Enable register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x100cusize) as _) }
    }
    #[doc = "DMA Control Register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1010usize) as _) }
    }
    #[doc = "DMA Retain Descriptor State."]
    #[inline(always)]
    pub const fn rds(self) -> crate::common::Reg<regs::Rds, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1014usize) as _) }
    }
    #[doc = "Channel 0 Loop Register."]
    #[inline(always)]
    pub const fn loop0(self) -> crate::common::Reg<regs::Loop0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1020usize) as _) }
    }
    #[doc = "Channel 1 Loop Register."]
    #[inline(always)]
    pub const fn loop1(self) -> crate::common::Reg<regs::Loop1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1024usize) as _) }
    }
    #[doc = "Channel 0 Rectangle Register."]
    #[inline(always)]
    pub const fn rect0(self) -> crate::common::Reg<regs::Rect0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1060usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch0_ctrl(self) -> crate::common::Reg<regs::Ch0Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1100usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch1_ctrl(self) -> crate::common::Reg<regs::Ch1Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1104usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch2_ctrl(self) -> crate::common::Reg<regs::Ch2Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1108usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch3_ctrl(self) -> crate::common::Reg<regs::Ch3Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x110cusize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch4_ctrl(self) -> crate::common::Reg<regs::Ch4Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1110usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch5_ctrl(self) -> crate::common::Reg<regs::Ch5Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1114usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch6_ctrl(self) -> crate::common::Reg<regs::Ch6Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1118usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch7_ctrl(self) -> crate::common::Reg<regs::Ch7Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x111cusize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch8_ctrl(self) -> crate::common::Reg<regs::Ch8Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1120usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch9_ctrl(self) -> crate::common::Reg<regs::Ch9Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1124usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch10_ctrl(self) -> crate::common::Reg<regs::Ch10Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1128usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch11_ctrl(self) -> crate::common::Reg<regs::Ch11Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x112cusize) as _) }
    }
}
pub mod regs {
    #[doc = "Channel Alternate Control Data Base Pointer Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Altctrlbase(pub u32);
    impl Altctrlbase {
        #[doc = "Channel Alternate Control Data Base Pointer."]
        #[must_use]
        #[inline(always)]
        pub const fn altctrlbase(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Channel Alternate Control Data Base Pointer."]
        #[inline(always)]
        pub const fn set_altctrlbase(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Altctrlbase {
        #[inline(always)]
        fn default() -> Altctrlbase {
            Altctrlbase(0)
        }
    }
    impl core::fmt::Debug for Altctrlbase {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Altctrlbase")
                .field("altctrlbase", &self.altctrlbase())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Altctrlbase {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Altctrlbase {{ altctrlbase: {=u32:?} }}", self.altctrlbase())
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch0Ctrl(pub u32);
    impl Ch0Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch0CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch0CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch0CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch0Ctrl {
        #[inline(always)]
        fn default() -> Ch0Ctrl {
            Ch0Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch0Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch0Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch0Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch0Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch10Ctrl(pub u32);
    impl Ch10Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch10CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch10CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch10CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch10Ctrl {
        #[inline(always)]
        fn default() -> Ch10Ctrl {
            Ch10Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch10Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch10Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch10Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch10Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch11Ctrl(pub u32);
    impl Ch11Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch11CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch11CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch11CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch11Ctrl {
        #[inline(always)]
        fn default() -> Ch11Ctrl {
            Ch11Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch11Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch11Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch11Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch11Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch1Ctrl(pub u32);
    impl Ch1Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch1CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch1CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch1CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch1Ctrl {
        #[inline(always)]
        fn default() -> Ch1Ctrl {
            Ch1Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch1Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch1Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch1Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch1Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch2Ctrl(pub u32);
    impl Ch2Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch2CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch2CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch2CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch2Ctrl {
        #[inline(always)]
        fn default() -> Ch2Ctrl {
            Ch2Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch2Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch2Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch2Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch2Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch3Ctrl(pub u32);
    impl Ch3Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch3CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch3CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch3CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch3Ctrl {
        #[inline(always)]
        fn default() -> Ch3Ctrl {
            Ch3Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch3Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch3Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch3Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch3Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch4Ctrl(pub u32);
    impl Ch4Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch4CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch4CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch4CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch4Ctrl {
        #[inline(always)]
        fn default() -> Ch4Ctrl {
            Ch4Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch4Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch4Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch4Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch4Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch5Ctrl(pub u32);
    impl Ch5Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch5CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch5CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch5CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch5Ctrl {
        #[inline(always)]
        fn default() -> Ch5Ctrl {
            Ch5Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch5Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch5Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch5Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch5Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch6Ctrl(pub u32);
    impl Ch6Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch6CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch6CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch6CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch6Ctrl {
        #[inline(always)]
        fn default() -> Ch6Ctrl {
            Ch6Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch6Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch6Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch6Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch6Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch7Ctrl(pub u32);
    impl Ch7Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch7CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch7CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch7CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch7Ctrl {
        #[inline(always)]
        fn default() -> Ch7Ctrl {
            Ch7Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch7Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch7Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch7Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch7Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch8Ctrl(pub u32);
    impl Ch8Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch8CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch8CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch8CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch8Ctrl {
        #[inline(always)]
        fn default() -> Ch8Ctrl {
            Ch8Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch8Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch8Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch8Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch8Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch9Ctrl(pub u32);
    impl Ch9Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sourcesel(&self) -> super::vals::Ch9CtrlSourcesel {
            let val = (self.0 >> 16usize) & 0x3f;
            super::vals::Ch9CtrlSourcesel::from_bits(val as u8)
        }
        #[doc = "Source Select."]
        #[inline(always)]
        pub const fn set_sourcesel(&mut self, val: super::vals::Ch9CtrlSourcesel) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Ch9Ctrl {
        #[inline(always)]
        fn default() -> Ch9Ctrl {
            Ch9Ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch9Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch9Ctrl")
                .field("sigsel", &self.sigsel())
                .field("sourcesel", &self.sourcesel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch9Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch9Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
                self.sigsel(),
                self.sourcesel()
            )
        }
    }
    #[doc = "Channel Alternate Clear Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chaltc(pub u32);
    impl Chaltc {
        #[doc = "Channel 0 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0altc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch0altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1altc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch1altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2altc(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch2altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3altc(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch3altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4altc(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch4altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5altc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch5altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6altc(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch6altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7altc(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch7altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8altc(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch8altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9altc(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch9altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10altc(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch10altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Alternate Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11altc(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Alternate Clear."]
        #[inline(always)]
        pub const fn set_ch11altc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chaltc {
        #[inline(always)]
        fn default() -> Chaltc {
            Chaltc(0)
        }
    }
    impl core::fmt::Debug for Chaltc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chaltc")
                .field("ch0altc", &self.ch0altc())
                .field("ch1altc", &self.ch1altc())
                .field("ch2altc", &self.ch2altc())
                .field("ch3altc", &self.ch3altc())
                .field("ch4altc", &self.ch4altc())
                .field("ch5altc", &self.ch5altc())
                .field("ch6altc", &self.ch6altc())
                .field("ch7altc", &self.ch7altc())
                .field("ch8altc", &self.ch8altc())
                .field("ch9altc", &self.ch9altc())
                .field("ch10altc", &self.ch10altc())
                .field("ch11altc", &self.ch11altc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chaltc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chaltc {{ ch0altc: {=bool:?}, ch1altc: {=bool:?}, ch2altc: {=bool:?}, ch3altc: {=bool:?}, ch4altc: {=bool:?}, ch5altc: {=bool:?}, ch6altc: {=bool:?}, ch7altc: {=bool:?}, ch8altc: {=bool:?}, ch9altc: {=bool:?}, ch10altc: {=bool:?}, ch11altc: {=bool:?} }}",
                self.ch0altc(),
                self.ch1altc(),
                self.ch2altc(),
                self.ch3altc(),
                self.ch4altc(),
                self.ch5altc(),
                self.ch6altc(),
                self.ch7altc(),
                self.ch8altc(),
                self.ch9altc(),
                self.ch10altc(),
                self.ch11altc()
            )
        }
    }
    #[doc = "Channel Alternate Set Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chalts(pub u32);
    impl Chalts {
        #[doc = "Channel 0 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0alts(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch0alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1alts(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch1alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2alts(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch2alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3alts(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch3alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4alts(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch4alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5alts(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch5alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6alts(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch6alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7alts(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch7alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8alts(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch8alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9alts(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch9alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10alts(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch10alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Alternate Structure Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11alts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Alternate Structure Set."]
        #[inline(always)]
        pub const fn set_ch11alts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chalts {
        #[inline(always)]
        fn default() -> Chalts {
            Chalts(0)
        }
    }
    impl core::fmt::Debug for Chalts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chalts")
                .field("ch0alts", &self.ch0alts())
                .field("ch1alts", &self.ch1alts())
                .field("ch2alts", &self.ch2alts())
                .field("ch3alts", &self.ch3alts())
                .field("ch4alts", &self.ch4alts())
                .field("ch5alts", &self.ch5alts())
                .field("ch6alts", &self.ch6alts())
                .field("ch7alts", &self.ch7alts())
                .field("ch8alts", &self.ch8alts())
                .field("ch9alts", &self.ch9alts())
                .field("ch10alts", &self.ch10alts())
                .field("ch11alts", &self.ch11alts())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chalts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chalts {{ ch0alts: {=bool:?}, ch1alts: {=bool:?}, ch2alts: {=bool:?}, ch3alts: {=bool:?}, ch4alts: {=bool:?}, ch5alts: {=bool:?}, ch6alts: {=bool:?}, ch7alts: {=bool:?}, ch8alts: {=bool:?}, ch9alts: {=bool:?}, ch10alts: {=bool:?}, ch11alts: {=bool:?} }}",
                self.ch0alts(),
                self.ch1alts(),
                self.ch2alts(),
                self.ch3alts(),
                self.ch4alts(),
                self.ch5alts(),
                self.ch6alts(),
                self.ch7alts(),
                self.ch8alts(),
                self.ch9alts(),
                self.ch10alts(),
                self.ch11alts()
            )
        }
    }
    #[doc = "Channel Enable Clear Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chenc(pub u32);
    impl Chenc {
        #[doc = "Channel 0 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0enc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch0enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1enc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch1enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2enc(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch2enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3enc(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch3enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4enc(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch4enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5enc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch5enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6enc(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch6enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7enc(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch7enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8enc(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch8enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9enc(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch9enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10enc(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch10enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Enable Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11enc(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Enable Clear."]
        #[inline(always)]
        pub const fn set_ch11enc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chenc {
        #[inline(always)]
        fn default() -> Chenc {
            Chenc(0)
        }
    }
    impl core::fmt::Debug for Chenc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chenc")
                .field("ch0enc", &self.ch0enc())
                .field("ch1enc", &self.ch1enc())
                .field("ch2enc", &self.ch2enc())
                .field("ch3enc", &self.ch3enc())
                .field("ch4enc", &self.ch4enc())
                .field("ch5enc", &self.ch5enc())
                .field("ch6enc", &self.ch6enc())
                .field("ch7enc", &self.ch7enc())
                .field("ch8enc", &self.ch8enc())
                .field("ch9enc", &self.ch9enc())
                .field("ch10enc", &self.ch10enc())
                .field("ch11enc", &self.ch11enc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chenc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chenc {{ ch0enc: {=bool:?}, ch1enc: {=bool:?}, ch2enc: {=bool:?}, ch3enc: {=bool:?}, ch4enc: {=bool:?}, ch5enc: {=bool:?}, ch6enc: {=bool:?}, ch7enc: {=bool:?}, ch8enc: {=bool:?}, ch9enc: {=bool:?}, ch10enc: {=bool:?}, ch11enc: {=bool:?} }}",
                self.ch0enc(),
                self.ch1enc(),
                self.ch2enc(),
                self.ch3enc(),
                self.ch4enc(),
                self.ch5enc(),
                self.ch6enc(),
                self.ch7enc(),
                self.ch8enc(),
                self.ch9enc(),
                self.ch10enc(),
                self.ch11enc()
            )
        }
    }
    #[doc = "Channel Enable Set Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chens(pub u32);
    impl Chens {
        #[doc = "Channel 0 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0ens(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Enable Set."]
        #[inline(always)]
        pub const fn set_ch0ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1ens(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Enable Set."]
        #[inline(always)]
        pub const fn set_ch1ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2ens(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Enable Set."]
        #[inline(always)]
        pub const fn set_ch2ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3ens(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Enable Set."]
        #[inline(always)]
        pub const fn set_ch3ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4ens(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Enable Set."]
        #[inline(always)]
        pub const fn set_ch4ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5ens(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Enable Set."]
        #[inline(always)]
        pub const fn set_ch5ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6ens(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Enable Set."]
        #[inline(always)]
        pub const fn set_ch6ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7ens(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Enable Set."]
        #[inline(always)]
        pub const fn set_ch7ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8ens(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Enable Set."]
        #[inline(always)]
        pub const fn set_ch8ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9ens(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Enable Set."]
        #[inline(always)]
        pub const fn set_ch9ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10ens(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Enable Set."]
        #[inline(always)]
        pub const fn set_ch10ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Enable Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11ens(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Enable Set."]
        #[inline(always)]
        pub const fn set_ch11ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chens {
        #[inline(always)]
        fn default() -> Chens {
            Chens(0)
        }
    }
    impl core::fmt::Debug for Chens {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chens")
                .field("ch0ens", &self.ch0ens())
                .field("ch1ens", &self.ch1ens())
                .field("ch2ens", &self.ch2ens())
                .field("ch3ens", &self.ch3ens())
                .field("ch4ens", &self.ch4ens())
                .field("ch5ens", &self.ch5ens())
                .field("ch6ens", &self.ch6ens())
                .field("ch7ens", &self.ch7ens())
                .field("ch8ens", &self.ch8ens())
                .field("ch9ens", &self.ch9ens())
                .field("ch10ens", &self.ch10ens())
                .field("ch11ens", &self.ch11ens())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chens {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chens {{ ch0ens: {=bool:?}, ch1ens: {=bool:?}, ch2ens: {=bool:?}, ch3ens: {=bool:?}, ch4ens: {=bool:?}, ch5ens: {=bool:?}, ch6ens: {=bool:?}, ch7ens: {=bool:?}, ch8ens: {=bool:?}, ch9ens: {=bool:?}, ch10ens: {=bool:?}, ch11ens: {=bool:?} }}",
                self.ch0ens(),
                self.ch1ens(),
                self.ch2ens(),
                self.ch3ens(),
                self.ch4ens(),
                self.ch5ens(),
                self.ch6ens(),
                self.ch7ens(),
                self.ch8ens(),
                self.ch9ens(),
                self.ch10ens(),
                self.ch11ens()
            )
        }
    }
    #[doc = "Channel Priority Clear Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chpric(pub u32);
    impl Chpric {
        #[doc = "Channel 0 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0pric(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch0pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1pric(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch1pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2pric(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch2pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3pric(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch3pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4pric(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch4pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5pric(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch5pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6pric(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch6pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7pric(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch7pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8pric(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch8pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9pric(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch9pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10pric(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch10pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 High Priority Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11pric(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 High Priority Clear."]
        #[inline(always)]
        pub const fn set_ch11pric(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chpric {
        #[inline(always)]
        fn default() -> Chpric {
            Chpric(0)
        }
    }
    impl core::fmt::Debug for Chpric {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chpric")
                .field("ch0pric", &self.ch0pric())
                .field("ch1pric", &self.ch1pric())
                .field("ch2pric", &self.ch2pric())
                .field("ch3pric", &self.ch3pric())
                .field("ch4pric", &self.ch4pric())
                .field("ch5pric", &self.ch5pric())
                .field("ch6pric", &self.ch6pric())
                .field("ch7pric", &self.ch7pric())
                .field("ch8pric", &self.ch8pric())
                .field("ch9pric", &self.ch9pric())
                .field("ch10pric", &self.ch10pric())
                .field("ch11pric", &self.ch11pric())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chpric {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chpric {{ ch0pric: {=bool:?}, ch1pric: {=bool:?}, ch2pric: {=bool:?}, ch3pric: {=bool:?}, ch4pric: {=bool:?}, ch5pric: {=bool:?}, ch6pric: {=bool:?}, ch7pric: {=bool:?}, ch8pric: {=bool:?}, ch9pric: {=bool:?}, ch10pric: {=bool:?}, ch11pric: {=bool:?} }}",
                self.ch0pric(),
                self.ch1pric(),
                self.ch2pric(),
                self.ch3pric(),
                self.ch4pric(),
                self.ch5pric(),
                self.ch6pric(),
                self.ch7pric(),
                self.ch8pric(),
                self.ch9pric(),
                self.ch10pric(),
                self.ch11pric()
            )
        }
    }
    #[doc = "Channel Priority Set Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chpris(pub u32);
    impl Chpris {
        #[doc = "Channel 0 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0pris(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch0pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1pris(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch1pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2pris(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch2pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3pris(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch3pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4pris(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch4pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5pris(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch5pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6pris(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch6pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7pris(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch7pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8pris(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch8pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9pris(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch9pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10pris(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch10pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 High Priority Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11pris(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 High Priority Set."]
        #[inline(always)]
        pub const fn set_ch11pris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chpris {
        #[inline(always)]
        fn default() -> Chpris {
            Chpris(0)
        }
    }
    impl core::fmt::Debug for Chpris {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chpris")
                .field("ch0pris", &self.ch0pris())
                .field("ch1pris", &self.ch1pris())
                .field("ch2pris", &self.ch2pris())
                .field("ch3pris", &self.ch3pris())
                .field("ch4pris", &self.ch4pris())
                .field("ch5pris", &self.ch5pris())
                .field("ch6pris", &self.ch6pris())
                .field("ch7pris", &self.ch7pris())
                .field("ch8pris", &self.ch8pris())
                .field("ch9pris", &self.ch9pris())
                .field("ch10pris", &self.ch10pris())
                .field("ch11pris", &self.ch11pris())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chpris {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chpris {{ ch0pris: {=bool:?}, ch1pris: {=bool:?}, ch2pris: {=bool:?}, ch3pris: {=bool:?}, ch4pris: {=bool:?}, ch5pris: {=bool:?}, ch6pris: {=bool:?}, ch7pris: {=bool:?}, ch8pris: {=bool:?}, ch9pris: {=bool:?}, ch10pris: {=bool:?}, ch11pris: {=bool:?} }}",
                self.ch0pris(),
                self.ch1pris(),
                self.ch2pris(),
                self.ch3pris(),
                self.ch4pris(),
                self.ch5pris(),
                self.ch6pris(),
                self.ch7pris(),
                self.ch8pris(),
                self.ch9pris(),
                self.ch10pris(),
                self.ch11pris()
            )
        }
    }
    #[doc = "Channel Request Mask Clear Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chreqmaskc(pub u32);
    impl Chreqmaskc {
        #[doc = "Channel 0 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0reqmaskc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch0reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1reqmaskc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch1reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2reqmaskc(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch2reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3reqmaskc(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch3reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4reqmaskc(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch4reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5reqmaskc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch5reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6reqmaskc(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch6reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7reqmaskc(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch7reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8reqmaskc(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch8reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9reqmaskc(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch9reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10reqmaskc(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch10reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Request Mask Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11reqmaskc(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Request Mask Clear."]
        #[inline(always)]
        pub const fn set_ch11reqmaskc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chreqmaskc {
        #[inline(always)]
        fn default() -> Chreqmaskc {
            Chreqmaskc(0)
        }
    }
    impl core::fmt::Debug for Chreqmaskc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chreqmaskc")
                .field("ch0reqmaskc", &self.ch0reqmaskc())
                .field("ch1reqmaskc", &self.ch1reqmaskc())
                .field("ch2reqmaskc", &self.ch2reqmaskc())
                .field("ch3reqmaskc", &self.ch3reqmaskc())
                .field("ch4reqmaskc", &self.ch4reqmaskc())
                .field("ch5reqmaskc", &self.ch5reqmaskc())
                .field("ch6reqmaskc", &self.ch6reqmaskc())
                .field("ch7reqmaskc", &self.ch7reqmaskc())
                .field("ch8reqmaskc", &self.ch8reqmaskc())
                .field("ch9reqmaskc", &self.ch9reqmaskc())
                .field("ch10reqmaskc", &self.ch10reqmaskc())
                .field("ch11reqmaskc", &self.ch11reqmaskc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chreqmaskc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chreqmaskc {{ ch0reqmaskc: {=bool:?}, ch1reqmaskc: {=bool:?}, ch2reqmaskc: {=bool:?}, ch3reqmaskc: {=bool:?}, ch4reqmaskc: {=bool:?}, ch5reqmaskc: {=bool:?}, ch6reqmaskc: {=bool:?}, ch7reqmaskc: {=bool:?}, ch8reqmaskc: {=bool:?}, ch9reqmaskc: {=bool:?}, ch10reqmaskc: {=bool:?}, ch11reqmaskc: {=bool:?} }}",
                self.ch0reqmaskc(),
                self.ch1reqmaskc(),
                self.ch2reqmaskc(),
                self.ch3reqmaskc(),
                self.ch4reqmaskc(),
                self.ch5reqmaskc(),
                self.ch6reqmaskc(),
                self.ch7reqmaskc(),
                self.ch8reqmaskc(),
                self.ch9reqmaskc(),
                self.ch10reqmaskc(),
                self.ch11reqmaskc()
            )
        }
    }
    #[doc = "Channel Request Mask Set Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chreqmasks(pub u32);
    impl Chreqmasks {
        #[doc = "Channel 0 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0reqmasks(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch0reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1reqmasks(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch1reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2reqmasks(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch2reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3reqmasks(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch3reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4reqmasks(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch4reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5reqmasks(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch5reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6reqmasks(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch6reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7reqmasks(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch7reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8reqmasks(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch8reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9reqmasks(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch9reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10reqmasks(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch10reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Request Mask Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11reqmasks(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Request Mask Set."]
        #[inline(always)]
        pub const fn set_ch11reqmasks(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chreqmasks {
        #[inline(always)]
        fn default() -> Chreqmasks {
            Chreqmasks(0)
        }
    }
    impl core::fmt::Debug for Chreqmasks {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chreqmasks")
                .field("ch0reqmasks", &self.ch0reqmasks())
                .field("ch1reqmasks", &self.ch1reqmasks())
                .field("ch2reqmasks", &self.ch2reqmasks())
                .field("ch3reqmasks", &self.ch3reqmasks())
                .field("ch4reqmasks", &self.ch4reqmasks())
                .field("ch5reqmasks", &self.ch5reqmasks())
                .field("ch6reqmasks", &self.ch6reqmasks())
                .field("ch7reqmasks", &self.ch7reqmasks())
                .field("ch8reqmasks", &self.ch8reqmasks())
                .field("ch9reqmasks", &self.ch9reqmasks())
                .field("ch10reqmasks", &self.ch10reqmasks())
                .field("ch11reqmasks", &self.ch11reqmasks())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chreqmasks {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chreqmasks {{ ch0reqmasks: {=bool:?}, ch1reqmasks: {=bool:?}, ch2reqmasks: {=bool:?}, ch3reqmasks: {=bool:?}, ch4reqmasks: {=bool:?}, ch5reqmasks: {=bool:?}, ch6reqmasks: {=bool:?}, ch7reqmasks: {=bool:?}, ch8reqmasks: {=bool:?}, ch9reqmasks: {=bool:?}, ch10reqmasks: {=bool:?}, ch11reqmasks: {=bool:?} }}",
                self.ch0reqmasks(),
                self.ch1reqmasks(),
                self.ch2reqmasks(),
                self.ch3reqmasks(),
                self.ch4reqmasks(),
                self.ch5reqmasks(),
                self.ch6reqmasks(),
                self.ch7reqmasks(),
                self.ch8reqmasks(),
                self.ch9reqmasks(),
                self.ch10reqmasks(),
                self.ch11reqmasks()
            )
        }
    }
    #[doc = "Channel Request Status."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chreqstatus(pub u32);
    impl Chreqstatus {
        #[doc = "Channel 0 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0reqstatus(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Request Status."]
        #[inline(always)]
        pub const fn set_ch0reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1reqstatus(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Request Status."]
        #[inline(always)]
        pub const fn set_ch1reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2reqstatus(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Request Status."]
        #[inline(always)]
        pub const fn set_ch2reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3reqstatus(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Request Status."]
        #[inline(always)]
        pub const fn set_ch3reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4reqstatus(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Request Status."]
        #[inline(always)]
        pub const fn set_ch4reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5reqstatus(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Request Status."]
        #[inline(always)]
        pub const fn set_ch5reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6reqstatus(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Request Status."]
        #[inline(always)]
        pub const fn set_ch6reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7reqstatus(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Request Status."]
        #[inline(always)]
        pub const fn set_ch7reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8reqstatus(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Request Status."]
        #[inline(always)]
        pub const fn set_ch8reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9reqstatus(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Request Status."]
        #[inline(always)]
        pub const fn set_ch9reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10reqstatus(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Request Status."]
        #[inline(always)]
        pub const fn set_ch10reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11reqstatus(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Request Status."]
        #[inline(always)]
        pub const fn set_ch11reqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chreqstatus {
        #[inline(always)]
        fn default() -> Chreqstatus {
            Chreqstatus(0)
        }
    }
    impl core::fmt::Debug for Chreqstatus {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chreqstatus")
                .field("ch0reqstatus", &self.ch0reqstatus())
                .field("ch1reqstatus", &self.ch1reqstatus())
                .field("ch2reqstatus", &self.ch2reqstatus())
                .field("ch3reqstatus", &self.ch3reqstatus())
                .field("ch4reqstatus", &self.ch4reqstatus())
                .field("ch5reqstatus", &self.ch5reqstatus())
                .field("ch6reqstatus", &self.ch6reqstatus())
                .field("ch7reqstatus", &self.ch7reqstatus())
                .field("ch8reqstatus", &self.ch8reqstatus())
                .field("ch9reqstatus", &self.ch9reqstatus())
                .field("ch10reqstatus", &self.ch10reqstatus())
                .field("ch11reqstatus", &self.ch11reqstatus())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chreqstatus {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chreqstatus {{ ch0reqstatus: {=bool:?}, ch1reqstatus: {=bool:?}, ch2reqstatus: {=bool:?}, ch3reqstatus: {=bool:?}, ch4reqstatus: {=bool:?}, ch5reqstatus: {=bool:?}, ch6reqstatus: {=bool:?}, ch7reqstatus: {=bool:?}, ch8reqstatus: {=bool:?}, ch9reqstatus: {=bool:?}, ch10reqstatus: {=bool:?}, ch11reqstatus: {=bool:?} }}",
                self.ch0reqstatus(),
                self.ch1reqstatus(),
                self.ch2reqstatus(),
                self.ch3reqstatus(),
                self.ch4reqstatus(),
                self.ch5reqstatus(),
                self.ch6reqstatus(),
                self.ch7reqstatus(),
                self.ch8reqstatus(),
                self.ch9reqstatus(),
                self.ch10reqstatus(),
                self.ch11reqstatus()
            )
        }
    }
    #[doc = "Channel Single Request Status."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chsreqstatus(pub u32);
    impl Chsreqstatus {
        #[doc = "Channel 0 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0sreqstatus(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch0sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1sreqstatus(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch1sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2sreqstatus(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch2sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3sreqstatus(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch3sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4sreqstatus(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch4sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5sreqstatus(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch5sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6sreqstatus(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch6sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7sreqstatus(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch7sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8sreqstatus(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch8sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9sreqstatus(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch9sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10sreqstatus(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch10sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Single Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11sreqstatus(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Single Request Status."]
        #[inline(always)]
        pub const fn set_ch11sreqstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chsreqstatus {
        #[inline(always)]
        fn default() -> Chsreqstatus {
            Chsreqstatus(0)
        }
    }
    impl core::fmt::Debug for Chsreqstatus {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chsreqstatus")
                .field("ch0sreqstatus", &self.ch0sreqstatus())
                .field("ch1sreqstatus", &self.ch1sreqstatus())
                .field("ch2sreqstatus", &self.ch2sreqstatus())
                .field("ch3sreqstatus", &self.ch3sreqstatus())
                .field("ch4sreqstatus", &self.ch4sreqstatus())
                .field("ch5sreqstatus", &self.ch5sreqstatus())
                .field("ch6sreqstatus", &self.ch6sreqstatus())
                .field("ch7sreqstatus", &self.ch7sreqstatus())
                .field("ch8sreqstatus", &self.ch8sreqstatus())
                .field("ch9sreqstatus", &self.ch9sreqstatus())
                .field("ch10sreqstatus", &self.ch10sreqstatus())
                .field("ch11sreqstatus", &self.ch11sreqstatus())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chsreqstatus {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chsreqstatus {{ ch0sreqstatus: {=bool:?}, ch1sreqstatus: {=bool:?}, ch2sreqstatus: {=bool:?}, ch3sreqstatus: {=bool:?}, ch4sreqstatus: {=bool:?}, ch5sreqstatus: {=bool:?}, ch6sreqstatus: {=bool:?}, ch7sreqstatus: {=bool:?}, ch8sreqstatus: {=bool:?}, ch9sreqstatus: {=bool:?}, ch10sreqstatus: {=bool:?}, ch11sreqstatus: {=bool:?} }}",
                self.ch0sreqstatus(),
                self.ch1sreqstatus(),
                self.ch2sreqstatus(),
                self.ch3sreqstatus(),
                self.ch4sreqstatus(),
                self.ch5sreqstatus(),
                self.ch6sreqstatus(),
                self.ch7sreqstatus(),
                self.ch8sreqstatus(),
                self.ch9sreqstatus(),
                self.ch10sreqstatus(),
                self.ch11sreqstatus()
            )
        }
    }
    #[doc = "Channel Software Request Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chswreq(pub u32);
    impl Chswreq {
        #[doc = "Channel 0 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0swreq(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Software Request."]
        #[inline(always)]
        pub const fn set_ch0swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1swreq(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Software Request."]
        #[inline(always)]
        pub const fn set_ch1swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2swreq(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Software Request."]
        #[inline(always)]
        pub const fn set_ch2swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3swreq(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Software Request."]
        #[inline(always)]
        pub const fn set_ch3swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4swreq(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Software Request."]
        #[inline(always)]
        pub const fn set_ch4swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5swreq(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Software Request."]
        #[inline(always)]
        pub const fn set_ch5swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6swreq(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Software Request."]
        #[inline(always)]
        pub const fn set_ch6swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7swreq(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Software Request."]
        #[inline(always)]
        pub const fn set_ch7swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8swreq(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Software Request."]
        #[inline(always)]
        pub const fn set_ch8swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9swreq(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Software Request."]
        #[inline(always)]
        pub const fn set_ch9swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10swreq(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Software Request."]
        #[inline(always)]
        pub const fn set_ch10swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Software Request."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11swreq(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Software Request."]
        #[inline(always)]
        pub const fn set_ch11swreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chswreq {
        #[inline(always)]
        fn default() -> Chswreq {
            Chswreq(0)
        }
    }
    impl core::fmt::Debug for Chswreq {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chswreq")
                .field("ch0swreq", &self.ch0swreq())
                .field("ch1swreq", &self.ch1swreq())
                .field("ch2swreq", &self.ch2swreq())
                .field("ch3swreq", &self.ch3swreq())
                .field("ch4swreq", &self.ch4swreq())
                .field("ch5swreq", &self.ch5swreq())
                .field("ch6swreq", &self.ch6swreq())
                .field("ch7swreq", &self.ch7swreq())
                .field("ch8swreq", &self.ch8swreq())
                .field("ch9swreq", &self.ch9swreq())
                .field("ch10swreq", &self.ch10swreq())
                .field("ch11swreq", &self.ch11swreq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chswreq {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chswreq {{ ch0swreq: {=bool:?}, ch1swreq: {=bool:?}, ch2swreq: {=bool:?}, ch3swreq: {=bool:?}, ch4swreq: {=bool:?}, ch5swreq: {=bool:?}, ch6swreq: {=bool:?}, ch7swreq: {=bool:?}, ch8swreq: {=bool:?}, ch9swreq: {=bool:?}, ch10swreq: {=bool:?}, ch11swreq: {=bool:?} }}",
                self.ch0swreq(),
                self.ch1swreq(),
                self.ch2swreq(),
                self.ch3swreq(),
                self.ch4swreq(),
                self.ch5swreq(),
                self.ch6swreq(),
                self.ch7swreq(),
                self.ch8swreq(),
                self.ch9swreq(),
                self.ch10swreq(),
                self.ch11swreq()
            )
        }
    }
    #[doc = "Channel Useburst Clear Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chuseburstc(pub u32);
    impl Chuseburstc {
        #[doc = "Channel 0 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0useburstc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch0useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1useburstc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch1useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2useburstc(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch2useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3useburstc(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch3useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4useburstc(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch4useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5useburstc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch5useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6useburstc(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch6useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7useburstc(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch7useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch08useburstc(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch08useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9useburstc(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch9useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10useburstc(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch10useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Useburst Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11useburstc(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Useburst Clear."]
        #[inline(always)]
        pub const fn set_ch11useburstc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chuseburstc {
        #[inline(always)]
        fn default() -> Chuseburstc {
            Chuseburstc(0)
        }
    }
    impl core::fmt::Debug for Chuseburstc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chuseburstc")
                .field("ch0useburstc", &self.ch0useburstc())
                .field("ch1useburstc", &self.ch1useburstc())
                .field("ch2useburstc", &self.ch2useburstc())
                .field("ch3useburstc", &self.ch3useburstc())
                .field("ch4useburstc", &self.ch4useburstc())
                .field("ch5useburstc", &self.ch5useburstc())
                .field("ch6useburstc", &self.ch6useburstc())
                .field("ch7useburstc", &self.ch7useburstc())
                .field("ch08useburstc", &self.ch08useburstc())
                .field("ch9useburstc", &self.ch9useburstc())
                .field("ch10useburstc", &self.ch10useburstc())
                .field("ch11useburstc", &self.ch11useburstc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chuseburstc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chuseburstc {{ ch0useburstc: {=bool:?}, ch1useburstc: {=bool:?}, ch2useburstc: {=bool:?}, ch3useburstc: {=bool:?}, ch4useburstc: {=bool:?}, ch5useburstc: {=bool:?}, ch6useburstc: {=bool:?}, ch7useburstc: {=bool:?}, ch08useburstc: {=bool:?}, ch9useburstc: {=bool:?}, ch10useburstc: {=bool:?}, ch11useburstc: {=bool:?} }}",
                self.ch0useburstc(),
                self.ch1useburstc(),
                self.ch2useburstc(),
                self.ch3useburstc(),
                self.ch4useburstc(),
                self.ch5useburstc(),
                self.ch6useburstc(),
                self.ch7useburstc(),
                self.ch08useburstc(),
                self.ch9useburstc(),
                self.ch10useburstc(),
                self.ch11useburstc()
            )
        }
    }
    #[doc = "Channel Useburst Set Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chusebursts(pub u32);
    impl Chusebursts {
        #[doc = "Channel 0 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0usebursts(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch0usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1usebursts(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch1usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2usebursts(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch2usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3usebursts(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch3usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4usebursts(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch4usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5usebursts(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch5usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6usebursts(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch6usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7usebursts(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch7usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8usebursts(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch8usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9usebursts(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch9usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10usebursts(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch10usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Useburst Set."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11usebursts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Useburst Set."]
        #[inline(always)]
        pub const fn set_ch11usebursts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chusebursts {
        #[inline(always)]
        fn default() -> Chusebursts {
            Chusebursts(0)
        }
    }
    impl core::fmt::Debug for Chusebursts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chusebursts")
                .field("ch0usebursts", &self.ch0usebursts())
                .field("ch1usebursts", &self.ch1usebursts())
                .field("ch2usebursts", &self.ch2usebursts())
                .field("ch3usebursts", &self.ch3usebursts())
                .field("ch4usebursts", &self.ch4usebursts())
                .field("ch5usebursts", &self.ch5usebursts())
                .field("ch6usebursts", &self.ch6usebursts())
                .field("ch7usebursts", &self.ch7usebursts())
                .field("ch8usebursts", &self.ch8usebursts())
                .field("ch9usebursts", &self.ch9usebursts())
                .field("ch10usebursts", &self.ch10usebursts())
                .field("ch11usebursts", &self.ch11usebursts())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chusebursts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chusebursts {{ ch0usebursts: {=bool:?}, ch1usebursts: {=bool:?}, ch2usebursts: {=bool:?}, ch3usebursts: {=bool:?}, ch4usebursts: {=bool:?}, ch5usebursts: {=bool:?}, ch6usebursts: {=bool:?}, ch7usebursts: {=bool:?}, ch8usebursts: {=bool:?}, ch9usebursts: {=bool:?}, ch10usebursts: {=bool:?}, ch11usebursts: {=bool:?} }}",
                self.ch0usebursts(),
                self.ch1usebursts(),
                self.ch2usebursts(),
                self.ch3usebursts(),
                self.ch4usebursts(),
                self.ch5usebursts(),
                self.ch6usebursts(),
                self.ch7usebursts(),
                self.ch8usebursts(),
                self.ch9usebursts(),
                self.ch10usebursts(),
                self.ch11usebursts()
            )
        }
    }
    #[doc = "Channel Wait on Request Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Chwaitstatus(pub u32);
    impl Chwaitstatus {
        #[doc = "Channel 0 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0waitstatus(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch0waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1waitstatus(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch1waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2waitstatus(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch2waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3waitstatus(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch3waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4waitstatus(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch4waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5waitstatus(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch5waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6waitstatus(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch6waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7waitstatus(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch7waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8waitstatus(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch8waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9waitstatus(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch9waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10waitstatus(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch10waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Wait on Request Status."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11waitstatus(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Wait on Request Status."]
        #[inline(always)]
        pub const fn set_ch11waitstatus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Chwaitstatus {
        #[inline(always)]
        fn default() -> Chwaitstatus {
            Chwaitstatus(0)
        }
    }
    impl core::fmt::Debug for Chwaitstatus {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Chwaitstatus")
                .field("ch0waitstatus", &self.ch0waitstatus())
                .field("ch1waitstatus", &self.ch1waitstatus())
                .field("ch2waitstatus", &self.ch2waitstatus())
                .field("ch3waitstatus", &self.ch3waitstatus())
                .field("ch4waitstatus", &self.ch4waitstatus())
                .field("ch5waitstatus", &self.ch5waitstatus())
                .field("ch6waitstatus", &self.ch6waitstatus())
                .field("ch7waitstatus", &self.ch7waitstatus())
                .field("ch8waitstatus", &self.ch8waitstatus())
                .field("ch9waitstatus", &self.ch9waitstatus())
                .field("ch10waitstatus", &self.ch10waitstatus())
                .field("ch11waitstatus", &self.ch11waitstatus())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Chwaitstatus {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Chwaitstatus {{ ch0waitstatus: {=bool:?}, ch1waitstatus: {=bool:?}, ch2waitstatus: {=bool:?}, ch3waitstatus: {=bool:?}, ch4waitstatus: {=bool:?}, ch5waitstatus: {=bool:?}, ch6waitstatus: {=bool:?}, ch7waitstatus: {=bool:?}, ch8waitstatus: {=bool:?}, ch9waitstatus: {=bool:?}, ch10waitstatus: {=bool:?}, ch11waitstatus: {=bool:?} }}",
                self.ch0waitstatus(),
                self.ch1waitstatus(),
                self.ch2waitstatus(),
                self.ch3waitstatus(),
                self.ch4waitstatus(),
                self.ch5waitstatus(),
                self.ch6waitstatus(),
                self.ch7waitstatus(),
                self.ch8waitstatus(),
                self.ch9waitstatus(),
                self.ch10waitstatus(),
                self.ch11waitstatus()
            )
        }
    }
    #[doc = "DMA Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config(pub u32);
    impl Config {
        #[doc = "Enable DMA."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable DMA."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel Protection Control."]
        #[must_use]
        #[inline(always)]
        pub const fn chprot(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel Protection Control."]
        #[inline(always)]
        pub const fn set_chprot(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Config {
        #[inline(always)]
        fn default() -> Config {
            Config(0)
        }
    }
    impl core::fmt::Debug for Config {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Config")
                .field("en", &self.en())
                .field("chprot", &self.chprot())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Config {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Config {{ en: {=bool:?}, chprot: {=bool:?} }}",
                self.en(),
                self.chprot()
            )
        }
    }
    #[doc = "DMA Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Descriptor Specifies Rectangle."]
        #[must_use]
        #[inline(always)]
        pub const fn descrect(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Descriptor Specifies Rectangle."]
        #[inline(always)]
        pub const fn set_descrect(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Prevent Rect Descriptor Update."]
        #[must_use]
        #[inline(always)]
        pub const fn prdu(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Prevent Rect Descriptor Update."]
        #[inline(always)]
        pub const fn set_prdu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("descrect", &self.descrect())
                .field("prdu", &self.prdu())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ descrect: {=bool:?}, prdu: {=bool:?} }}",
                self.descrect(),
                self.prdu()
            )
        }
    }
    #[doc = "Channel Control Data Base Pointer Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrlbase(pub u32);
    impl Ctrlbase {
        #[doc = "Channel Control Data Base Pointer."]
        #[must_use]
        #[inline(always)]
        pub const fn ctrlbase(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Channel Control Data Base Pointer."]
        #[inline(always)]
        pub const fn set_ctrlbase(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ctrlbase {
        #[inline(always)]
        fn default() -> Ctrlbase {
            Ctrlbase(0)
        }
    }
    impl core::fmt::Debug for Ctrlbase {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ctrlbase").field("ctrlbase", &self.ctrlbase()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrlbase {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ctrlbase {{ ctrlbase: {=u32:?} }}", self.ctrlbase())
        }
    }
    #[doc = "Bus Error Clear Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Errorc(pub u32);
    impl Errorc {
        #[doc = "Bus Error Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn errorc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Bus Error Clear."]
        #[inline(always)]
        pub const fn set_errorc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Errorc {
        #[inline(always)]
        fn default() -> Errorc {
            Errorc(0)
        }
    }
    impl core::fmt::Debug for Errorc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Errorc").field("errorc", &self.errorc()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Errorc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Errorc {{ errorc: {=bool:?} }}", self.errorc())
        }
    }
    #[doc = "Interrupt Enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "DMA Channel 0 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0done(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 0 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch0done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DMA Channel 1 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1done(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 1 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch1done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DMA Channel 2 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2done(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 2 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch2done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "DMA Channel 3 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3done(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 3 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch3done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "DMA Channel 4 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4done(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 4 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch4done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "DMA Channel 5 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5done(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 5 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch5done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "DMA Channel 6 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6done(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 6 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch6done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "DMA Channel 7 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7done(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 7 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch7done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "DMA Channel 8 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8done(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 8 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch8done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "DMA Channel 9 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9done(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 9 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch9done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "DMA Channel 10 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10done(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 10 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch10done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "DMA Channel 11 Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11done(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 11 Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch11done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "DMA Error Interrupt Flag Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn err(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Error Interrupt Flag Enable."]
        #[inline(always)]
        pub const fn set_err(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("ch0done", &self.ch0done())
                .field("ch1done", &self.ch1done())
                .field("ch2done", &self.ch2done())
                .field("ch3done", &self.ch3done())
                .field("ch4done", &self.ch4done())
                .field("ch5done", &self.ch5done())
                .field("ch6done", &self.ch6done())
                .field("ch7done", &self.ch7done())
                .field("ch8done", &self.ch8done())
                .field("ch9done", &self.ch9done())
                .field("ch10done", &self.ch10done())
                .field("ch11done", &self.ch11done())
                .field("err", &self.err())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ ch0done: {=bool:?}, ch1done: {=bool:?}, ch2done: {=bool:?}, ch3done: {=bool:?}, ch4done: {=bool:?}, ch5done: {=bool:?}, ch6done: {=bool:?}, ch7done: {=bool:?}, ch8done: {=bool:?}, ch9done: {=bool:?}, ch10done: {=bool:?}, ch11done: {=bool:?}, err: {=bool:?} }}",
                self.ch0done(),
                self.ch1done(),
                self.ch2done(),
                self.ch3done(),
                self.ch4done(),
                self.ch5done(),
                self.ch6done(),
                self.ch7done(),
                self.ch8done(),
                self.ch9done(),
                self.ch10done(),
                self.ch11done(),
                self.err()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "DMA Channel 0 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0done(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 0 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DMA Channel 1 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1done(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 1 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DMA Channel 2 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2done(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 2 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch2done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "DMA Channel 3 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3done(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 3 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch3done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "DMA Channel 4 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4done(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 4 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch4done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "DMA Channel 5 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5done(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 5 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch5done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "DMA Channel 6 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6done(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 6 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch6done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "DMA Channel 7 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7done(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 7 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch7done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "DMA Channel 8 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8done(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 8 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch8done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "DMA Channel 9 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9done(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 9 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch9done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "DMA Channel 10 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10done(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 10 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch10done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "DMA Channel 11 Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11done(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 11 Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch11done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "DMA Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn err(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_err(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("ch0done", &self.ch0done())
                .field("ch1done", &self.ch1done())
                .field("ch2done", &self.ch2done())
                .field("ch3done", &self.ch3done())
                .field("ch4done", &self.ch4done())
                .field("ch5done", &self.ch5done())
                .field("ch6done", &self.ch6done())
                .field("ch7done", &self.ch7done())
                .field("ch8done", &self.ch8done())
                .field("ch9done", &self.ch9done())
                .field("ch10done", &self.ch10done())
                .field("ch11done", &self.ch11done())
                .field("err", &self.err())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ ch0done: {=bool:?}, ch1done: {=bool:?}, ch2done: {=bool:?}, ch3done: {=bool:?}, ch4done: {=bool:?}, ch5done: {=bool:?}, ch6done: {=bool:?}, ch7done: {=bool:?}, ch8done: {=bool:?}, ch9done: {=bool:?}, ch10done: {=bool:?}, ch11done: {=bool:?}, err: {=bool:?} }}",
                self.ch0done(),
                self.ch1done(),
                self.ch2done(),
                self.ch3done(),
                self.ch4done(),
                self.ch5done(),
                self.ch6done(),
                self.ch7done(),
                self.ch8done(),
                self.ch9done(),
                self.ch10done(),
                self.ch11done(),
                self.err()
            )
        }
    }
    #[doc = "Channel 0 Loop Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Loop0(pub u32);
    impl Loop0 {
        #[doc = "Loop Width."]
        #[must_use]
        #[inline(always)]
        pub const fn width(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Loop Width."]
        #[inline(always)]
        pub const fn set_width(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "DMA Channel 0 Loop Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 0 Loop Enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Loop0 {
        #[inline(always)]
        fn default() -> Loop0 {
            Loop0(0)
        }
    }
    impl core::fmt::Debug for Loop0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Loop0")
                .field("width", &self.width())
                .field("en", &self.en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Loop0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Loop0 {{ width: {=u16:?}, en: {=bool:?} }}", self.width(), self.en())
        }
    }
    #[doc = "Channel 1 Loop Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Loop1(pub u32);
    impl Loop1 {
        #[doc = "DMA Channel 1 Loop Width."]
        #[must_use]
        #[inline(always)]
        pub const fn width(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "DMA Channel 1 Loop Width."]
        #[inline(always)]
        pub const fn set_width(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "DMA Channel 1 Loop Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Channel 1 Loop Enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Loop1 {
        #[inline(always)]
        fn default() -> Loop1 {
            Loop1(0)
        }
    }
    impl core::fmt::Debug for Loop1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Loop1")
                .field("width", &self.width())
                .field("en", &self.en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Loop1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Loop1 {{ width: {=u16:?}, en: {=bool:?} }}", self.width(), self.en())
        }
    }
    #[doc = "DMA Retain Descriptor State."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rds(pub u32);
    impl Rds {
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch4(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch5(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch6(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch7(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch8(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch9(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch9(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch10(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch10(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Retain Descriptor State."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsch11(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Retain Descriptor State."]
        #[inline(always)]
        pub const fn set_rdsch11(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Rds {
        #[inline(always)]
        fn default() -> Rds {
            Rds(0)
        }
    }
    impl core::fmt::Debug for Rds {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rds")
                .field("rdsch0", &self.rdsch0())
                .field("rdsch1", &self.rdsch1())
                .field("rdsch2", &self.rdsch2())
                .field("rdsch3", &self.rdsch3())
                .field("rdsch4", &self.rdsch4())
                .field("rdsch5", &self.rdsch5())
                .field("rdsch6", &self.rdsch6())
                .field("rdsch7", &self.rdsch7())
                .field("rdsch8", &self.rdsch8())
                .field("rdsch9", &self.rdsch9())
                .field("rdsch10", &self.rdsch10())
                .field("rdsch11", &self.rdsch11())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rds {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rds {{ rdsch0: {=bool:?}, rdsch1: {=bool:?}, rdsch2: {=bool:?}, rdsch3: {=bool:?}, rdsch4: {=bool:?}, rdsch5: {=bool:?}, rdsch6: {=bool:?}, rdsch7: {=bool:?}, rdsch8: {=bool:?}, rdsch9: {=bool:?}, rdsch10: {=bool:?}, rdsch11: {=bool:?} }}",
                self.rdsch0(),
                self.rdsch1(),
                self.rdsch2(),
                self.rdsch3(),
                self.rdsch4(),
                self.rdsch5(),
                self.rdsch6(),
                self.rdsch7(),
                self.rdsch8(),
                self.rdsch9(),
                self.rdsch10(),
                self.rdsch11()
            )
        }
    }
    #[doc = "Channel 0 Rectangle Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rect0(pub u32);
    impl Rect0 {
        #[doc = "DMA Channel 0 Rectangle Height."]
        #[must_use]
        #[inline(always)]
        pub const fn height(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "DMA Channel 0 Rectangle Height."]
        #[inline(always)]
        pub const fn set_height(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "DMA Channel 0 Source Stride."]
        #[must_use]
        #[inline(always)]
        pub const fn srcstride(&self) -> u16 {
            let val = (self.0 >> 10usize) & 0x07ff;
            val as u16
        }
        #[doc = "DMA Channel 0 Source Stride."]
        #[inline(always)]
        pub const fn set_srcstride(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 10usize)) | (((val as u32) & 0x07ff) << 10usize);
        }
        #[doc = "DMA Channel 0 Destination Stride."]
        #[must_use]
        #[inline(always)]
        pub const fn dststride(&self) -> u16 {
            let val = (self.0 >> 21usize) & 0x07ff;
            val as u16
        }
        #[doc = "DMA Channel 0 Destination Stride."]
        #[inline(always)]
        pub const fn set_dststride(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 21usize)) | (((val as u32) & 0x07ff) << 21usize);
        }
    }
    impl Default for Rect0 {
        #[inline(always)]
        fn default() -> Rect0 {
            Rect0(0)
        }
    }
    impl core::fmt::Debug for Rect0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rect0")
                .field("height", &self.height())
                .field("srcstride", &self.srcstride())
                .field("dststride", &self.dststride())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rect0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rect0 {{ height: {=u16:?}, srcstride: {=u16:?}, dststride: {=u16:?} }}",
                self.height(),
                self.srcstride(),
                self.dststride()
            )
        }
    }
    #[doc = "DMA Status Registers."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "DMA Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Enable Status."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Control Current State."]
        #[must_use]
        #[inline(always)]
        pub const fn state(&self) -> super::vals::State {
            let val = (self.0 >> 4usize) & 0x0f;
            super::vals::State::from_bits(val as u8)
        }
        #[doc = "Control Current State."]
        #[inline(always)]
        pub const fn set_state(&mut self, val: super::vals::State) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val.to_bits() as u32) & 0x0f) << 4usize);
        }
        #[doc = "Channel Number."]
        #[must_use]
        #[inline(always)]
        pub const fn chnum(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x1f;
            val as u8
        }
        #[doc = "Channel Number."]
        #[inline(always)]
        pub const fn set_chnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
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
                .field("en", &self.en())
                .field("state", &self.state())
                .field("chnum", &self.chnum())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ en: {=bool:?}, state: {:?}, chnum: {=u8:?} }}",
                self.en(),
                self.state(),
                self.chnum()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch0CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch0CtrlSourcesel {
            Ch0CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch0CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch0CtrlSourcesel) -> u8 {
            Ch0CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch10CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch10CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch10CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch10CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch10CtrlSourcesel {
            Ch10CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch10CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch10CtrlSourcesel) -> u8 {
            Ch10CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch11CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch11CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch11CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch11CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch11CtrlSourcesel {
            Ch11CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch11CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch11CtrlSourcesel) -> u8 {
            Ch11CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch1CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch1CtrlSourcesel {
            Ch1CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch1CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch1CtrlSourcesel) -> u8 {
            Ch1CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch2CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch2CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch2CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch2CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch2CtrlSourcesel {
            Ch2CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch2CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch2CtrlSourcesel) -> u8 {
            Ch2CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch3CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch3CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch3CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch3CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch3CtrlSourcesel {
            Ch3CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch3CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch3CtrlSourcesel) -> u8 {
            Ch3CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch4CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch4CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch4CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch4CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch4CtrlSourcesel {
            Ch4CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch4CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch4CtrlSourcesel) -> u8 {
            Ch4CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch5CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch5CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch5CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch5CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch5CtrlSourcesel {
            Ch5CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch5CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch5CtrlSourcesel) -> u8 {
            Ch5CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch6CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch6CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch6CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch6CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch6CtrlSourcesel {
            Ch6CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch6CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch6CtrlSourcesel) -> u8 {
            Ch6CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch7CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch7CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch7CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch7CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch7CtrlSourcesel {
            Ch7CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch7CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch7CtrlSourcesel) -> u8 {
            Ch7CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch8CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch8CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch8CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch8CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch8CtrlSourcesel {
            Ch8CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch8CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch8CtrlSourcesel) -> u8 {
            Ch8CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch9CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x0c,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x0d,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Low Energy UART 0."]
        Leuart0 = 0x10,
        #[doc = "Low Energy UART 1."]
        Leuart1 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        #[doc = "I2C 0."]
        I2c0 = 0x14,
        #[doc = "I2C 1."]
        I2c1 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Timer 0."]
        Timer0 = 0x18,
        #[doc = "Timer 1."]
        Timer1 = 0x19,
        #[doc = "Timer 2."]
        Timer2 = 0x1a,
        #[doc = "Timer 3."]
        Timer3 = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x2c,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        Msc = 0x30,
        #[doc = "Advanced Encryption Standard Accelerator."]
        Aes = 0x31,
        #[doc = "Low Energy Sensor Interface."]
        Lesense = 0x32,
        #[doc = "External Bus Interface."]
        Ebi = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Ch9CtrlSourcesel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch9CtrlSourcesel {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch9CtrlSourcesel {
        #[inline(always)]
        fn from(val: u8) -> Ch9CtrlSourcesel {
            Ch9CtrlSourcesel::from_bits(val)
        }
    }
    impl From<Ch9CtrlSourcesel> for u8 {
        #[inline(always)]
        fn from(val: Ch9CtrlSourcesel) -> u8 {
            Ch9CtrlSourcesel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum State {
        #[doc = "Idle."]
        Idle = 0x0,
        #[doc = "Reading channel controller data."]
        Rdchctrldata = 0x01,
        #[doc = "Reading source data end pointer."]
        Rdsrcendptr = 0x02,
        #[doc = "Reading destination data end pointer."]
        Rddstendptr = 0x03,
        #[doc = "Reading source data."]
        Rdsrcdata = 0x04,
        #[doc = "Writing destination data."]
        Wrdstdata = 0x05,
        #[doc = "Waiting for DMA request to clear."]
        Waitreqclr = 0x06,
        #[doc = "Writing channel controller data."]
        Wrchctrldata = 0x07,
        #[doc = "Stalled."]
        Stalled = 0x08,
        #[doc = "Done."]
        Done = 0x09,
        #[doc = "Peripheral scatter-gather transition."]
        Perscattrans = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl State {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> State {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for State {
        #[inline(always)]
        fn from(val: u8) -> State {
            State::from_bits(val)
        }
    }
    impl From<State> for u8 {
        #[inline(always)]
        fn from(val: State) -> u8 {
            State::to_bits(val)
        }
    }
}
