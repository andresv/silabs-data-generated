#[doc = "PRS peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Prs {
    ptr: *mut u8,
}
unsafe impl Send for Prs {}
unsafe impl Sync for Prs {}
impl Prs {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Software Pulse Register."]
    #[inline(always)]
    pub const fn swpulse(self) -> crate::common::Reg<regs::Swpulse, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Software Level Register."]
    #[inline(always)]
    pub const fn swlevel(self) -> crate::common::Reg<regs::Swlevel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch0_ctrl(self) -> crate::common::Reg<regs::Ch0Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch1_ctrl(self) -> crate::common::Reg<regs::Ch1Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch2_ctrl(self) -> crate::common::Reg<regs::Ch2Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch3_ctrl(self) -> crate::common::Reg<regs::Ch3Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch4_ctrl(self) -> crate::common::Reg<regs::Ch4Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch5_ctrl(self) -> crate::common::Reg<regs::Ch5Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch6_ctrl(self) -> crate::common::Reg<regs::Ch6Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch7_ctrl(self) -> crate::common::Reg<regs::Ch7Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch8_ctrl(self) -> crate::common::Reg<regs::Ch8Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch9_ctrl(self) -> crate::common::Reg<regs::Ch9Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch10_ctrl(self) -> crate::common::Reg<regs::Ch10Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Channel Control Register."]
    #[inline(always)]
    pub const fn ch11_ctrl(self) -> crate::common::Reg<regs::Ch11Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
}
pub mod regs {
    #[doc = "Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch0Ctrl(pub u32);
    impl Ch0Ctrl {
        #[doc = "Signal Select."]
        #[must_use]
        #[inline(always)]
        pub const fn sigsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch0CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch0CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch0CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch0Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch0Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch10CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch10CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch10CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch10Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch10Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch11CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch11CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch11CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch11Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch11Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch1CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch1CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch1CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch1Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch1Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch2CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch2CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch2CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch2Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch2Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch3CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch3CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch3CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch3Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch3Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch4CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch4CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch4CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch4Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch4Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch5CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch5CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch5CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch5Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch5Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch6CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch6CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch6CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch6Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch6Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch7CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch7CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch7CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch7Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch7Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch8CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch8CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch8CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch8Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch8Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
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
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Signal Select."]
        #[inline(always)]
        pub const fn set_sigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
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
        #[doc = "Edge Detect Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edsel(&self) -> super::vals::Ch9CtrlEdsel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Ch9CtrlEdsel::from_bits(val as u8)
        }
        #[doc = "Edge Detect Select."]
        #[inline(always)]
        pub const fn set_edsel(&mut self, val: super::vals::Ch9CtrlEdsel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Asynchronous reflex."]
        #[must_use]
        #[inline(always)]
        pub const fn async_(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Asynchronous reflex."]
        #[inline(always)]
        pub const fn set_async_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("edsel", &self.edsel())
                .field("async_", &self.async_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch9Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch9Ctrl {{ sigsel: {=u8:?}, sourcesel: {:?}, edsel: {:?}, async_: {=bool:?} }}",
                self.sigsel(),
                self.sourcesel(),
                self.edsel(),
                self.async_()
            )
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
        #[doc = "CH1 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1pen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CH1 Pin Enable."]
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
        #[doc = "I/O Location."]
        #[must_use]
        #[inline(always)]
        pub const fn location(&self) -> super::vals::Location {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Location::from_bits(val as u8)
        }
        #[doc = "I/O Location."]
        #[inline(always)]
        pub const fn set_location(&mut self, val: super::vals::Location) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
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
                .field("location", &self.location())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ ch0pen: {=bool:?}, ch1pen: {=bool:?}, ch2pen: {=bool:?}, ch3pen: {=bool:?}, location: {:?} }}",
                self.ch0pen(),
                self.ch1pen(),
                self.ch2pen(),
                self.ch3pen(),
                self.location()
            )
        }
    }
    #[doc = "Software Level Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swlevel(pub u32);
    impl Swlevel {
        #[doc = "Channel 0 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0level(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Software Level."]
        #[inline(always)]
        pub const fn set_ch0level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1level(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Software Level."]
        #[inline(always)]
        pub const fn set_ch1level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2level(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Software Level."]
        #[inline(always)]
        pub const fn set_ch2level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3level(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Software Level."]
        #[inline(always)]
        pub const fn set_ch3level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4level(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Software Level."]
        #[inline(always)]
        pub const fn set_ch4level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5level(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Software Level."]
        #[inline(always)]
        pub const fn set_ch5level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6level(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Software Level."]
        #[inline(always)]
        pub const fn set_ch6level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7level(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Software Level."]
        #[inline(always)]
        pub const fn set_ch7level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8level(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Software Level."]
        #[inline(always)]
        pub const fn set_ch8level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9level(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Software Level."]
        #[inline(always)]
        pub const fn set_ch9level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10level(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Software Level."]
        #[inline(always)]
        pub const fn set_ch10level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Software Level."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11level(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Software Level."]
        #[inline(always)]
        pub const fn set_ch11level(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Swlevel {
        #[inline(always)]
        fn default() -> Swlevel {
            Swlevel(0)
        }
    }
    impl core::fmt::Debug for Swlevel {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swlevel")
                .field("ch0level", &self.ch0level())
                .field("ch1level", &self.ch1level())
                .field("ch2level", &self.ch2level())
                .field("ch3level", &self.ch3level())
                .field("ch4level", &self.ch4level())
                .field("ch5level", &self.ch5level())
                .field("ch6level", &self.ch6level())
                .field("ch7level", &self.ch7level())
                .field("ch8level", &self.ch8level())
                .field("ch9level", &self.ch9level())
                .field("ch10level", &self.ch10level())
                .field("ch11level", &self.ch11level())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swlevel {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swlevel {{ ch0level: {=bool:?}, ch1level: {=bool:?}, ch2level: {=bool:?}, ch3level: {=bool:?}, ch4level: {=bool:?}, ch5level: {=bool:?}, ch6level: {=bool:?}, ch7level: {=bool:?}, ch8level: {=bool:?}, ch9level: {=bool:?}, ch10level: {=bool:?}, ch11level: {=bool:?} }}",
                self.ch0level(),
                self.ch1level(),
                self.ch2level(),
                self.ch3level(),
                self.ch4level(),
                self.ch5level(),
                self.ch6level(),
                self.ch7level(),
                self.ch8level(),
                self.ch9level(),
                self.ch10level(),
                self.ch11level()
            )
        }
    }
    #[doc = "Software Pulse Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Swpulse(pub u32);
    impl Swpulse {
        #[doc = "Channel 0 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0pulse(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch0pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1pulse(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch1pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 2 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch2pulse(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 2 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch2pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 3 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch3pulse(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 3 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch3pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Channel 4 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch4pulse(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 4 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch4pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 5 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch5pulse(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 5 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch5pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Channel 6 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch6pulse(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 6 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch6pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 7 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch7pulse(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 7 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch7pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Channel 8 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch8pulse(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 8 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch8pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Channel 9 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch9pulse(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 9 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch9pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Channel 10 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch10pulse(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 10 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch10pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Channel 11 Pulse Generation."]
        #[must_use]
        #[inline(always)]
        pub const fn ch11pulse(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 11 Pulse Generation."]
        #[inline(always)]
        pub const fn set_ch11pulse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Swpulse {
        #[inline(always)]
        fn default() -> Swpulse {
            Swpulse(0)
        }
    }
    impl core::fmt::Debug for Swpulse {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Swpulse")
                .field("ch0pulse", &self.ch0pulse())
                .field("ch1pulse", &self.ch1pulse())
                .field("ch2pulse", &self.ch2pulse())
                .field("ch3pulse", &self.ch3pulse())
                .field("ch4pulse", &self.ch4pulse())
                .field("ch5pulse", &self.ch5pulse())
                .field("ch6pulse", &self.ch6pulse())
                .field("ch7pulse", &self.ch7pulse())
                .field("ch8pulse", &self.ch8pulse())
                .field("ch9pulse", &self.ch9pulse())
                .field("ch10pulse", &self.ch10pulse())
                .field("ch11pulse", &self.ch11pulse())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Swpulse {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Swpulse {{ ch0pulse: {=bool:?}, ch1pulse: {=bool:?}, ch2pulse: {=bool:?}, ch3pulse: {=bool:?}, ch4pulse: {=bool:?}, ch5pulse: {=bool:?}, ch6pulse: {=bool:?}, ch7pulse: {=bool:?}, ch8pulse: {=bool:?}, ch9pulse: {=bool:?}, ch10pulse: {=bool:?}, ch11pulse: {=bool:?} }}",
                self.ch0pulse(),
                self.ch1pulse(),
                self.ch2pulse(),
                self.ch3pulse(),
                self.ch4pulse(),
                self.ch5pulse(),
                self.ch6pulse(),
                self.ch7pulse(),
                self.ch8pulse(),
                self.ch9pulse(),
                self.ch10pulse(),
                self.ch11pulse()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch0CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch0CtrlEdsel {
            Ch0CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch0CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch0CtrlEdsel) -> u8 {
            Ch0CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch10CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch10CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch10CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch10CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch10CtrlEdsel {
            Ch10CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch10CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch10CtrlEdsel) -> u8 {
            Ch10CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch10CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch11CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch11CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch11CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch11CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch11CtrlEdsel {
            Ch11CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch11CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch11CtrlEdsel) -> u8 {
            Ch11CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch11CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch1CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch1CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch1CtrlEdsel {
            Ch1CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch1CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch1CtrlEdsel) -> u8 {
            Ch1CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch2CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch2CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch2CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch2CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch2CtrlEdsel {
            Ch2CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch2CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch2CtrlEdsel) -> u8 {
            Ch2CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch2CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch3CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch3CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch3CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch3CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch3CtrlEdsel {
            Ch3CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch3CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch3CtrlEdsel) -> u8 {
            Ch3CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch3CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch4CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch4CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch4CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch4CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch4CtrlEdsel {
            Ch4CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch4CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch4CtrlEdsel) -> u8 {
            Ch4CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch4CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch5CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch5CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch5CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch5CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch5CtrlEdsel {
            Ch5CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch5CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch5CtrlEdsel) -> u8 {
            Ch5CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch5CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch6CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch6CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch6CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch6CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch6CtrlEdsel {
            Ch6CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch6CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch6CtrlEdsel) -> u8 {
            Ch6CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch6CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch7CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch7CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch7CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch7CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch7CtrlEdsel {
            Ch7CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch7CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch7CtrlEdsel) -> u8 {
            Ch7CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch7CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch8CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch8CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch8CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch8CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch8CtrlEdsel {
            Ch8CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch8CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch8CtrlEdsel) -> u8 {
            Ch8CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch8CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Ch9CtrlEdsel {
        #[doc = "Signal is left as it is."]
        Off = 0x0,
        #[doc = "A one HFPERCLK cycle pulse is generated for every positive edge of the incoming signal."]
        Posedge = 0x01,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every negative edge of the incoming signal."]
        Negedge = 0x02,
        #[doc = "A one HFPERCLK clock cycle pulse is generated for every edge of the incoming signal."]
        Bothedges = 0x03,
    }
    impl Ch9CtrlEdsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch9CtrlEdsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch9CtrlEdsel {
        #[inline(always)]
        fn from(val: u8) -> Ch9CtrlEdsel {
            Ch9CtrlEdsel::from_bits(val)
        }
    }
    impl From<Ch9CtrlEdsel> for u8 {
        #[inline(always)]
        fn from(val: Ch9CtrlEdsel) -> u8 {
            Ch9CtrlEdsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch9CtrlSourcesel {
        #[doc = "No source selected."]
        None = 0x0,
        #[doc = "Voltage Comparator."]
        Vcmp = 0x01,
        #[doc = "Analog Comparator 0."]
        Acmp0 = 0x02,
        #[doc = "Analog Comparator 1."]
        Acmp1 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Digital to Analog Converter 0."]
        Dac0 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Analog to Digital Converter 0."]
        Adc0 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
        Usart0 = 0x10,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
        Usart1 = 0x11,
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
        Usart2 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        #[doc = "Timer 0."]
        Timer0 = 0x1c,
        #[doc = "Timer 1."]
        Timer1 = 0x1d,
        #[doc = "Timer 2."]
        Timer2 = 0x1e,
        #[doc = "Timer 3."]
        Timer3 = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        #[doc = "Universal Serial Bus Interface."]
        Usb = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        #[doc = "Real-Time Counter."]
        Rtc = 0x28,
        #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
        Uart0 = 0x29,
        #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
        Uart1 = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        #[doc = "General purpose Input/Output."]
        Gpiol = 0x30,
        #[doc = "General purpose Input/Output."]
        Gpioh = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        #[doc = "Low Energy Timer 0."]
        Letimer0 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        #[doc = "Backup RTC."]
        Burtc = 0x37,
        _RESERVED_38 = 0x38,
        #[doc = "Low Energy Sensor Interface."]
        Lesensel = 0x39,
        #[doc = "Low Energy Sensor Interface."]
        Lesenseh = 0x3a,
        #[doc = "Low Energy Sensor Interface."]
        Lesensed = 0x3b,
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
    pub enum Location {
        #[doc = "Location 0."]
        Loc0 = 0x0,
        #[doc = "Location 1."]
        Loc1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Location {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Location {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Location {
        #[inline(always)]
        fn from(val: u8) -> Location {
            Location::from_bits(val)
        }
    }
    impl From<Location> for u8 {
        #[inline(always)]
        fn from(val: Location) -> u8 {
            Location::to_bits(val)
        }
    }
}
