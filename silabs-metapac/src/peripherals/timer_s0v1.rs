#[doc = "TIMER peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Timer {
    ptr: *mut u8,
}
unsafe impl Send for Timer {}
unsafe impl Sync for Timer {}
impl Timer {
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
    #[doc = "Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Counter Top Value Register."]
    #[inline(always)]
    pub const fn top(self) -> crate::common::Reg<regs::Top, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Counter Top Value Buffer Register."]
    #[inline(always)]
    pub const fn topb(self) -> crate::common::Reg<regs::Topb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Counter Value Register."]
    #[inline(always)]
    pub const fn cnt(self) -> crate::common::Reg<regs::Cnt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "CC Channel Control Register."]
    #[inline(always)]
    pub const fn cc0_ctrl(self) -> crate::common::Reg<regs::Cc0Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "CC Channel Value Register."]
    #[inline(always)]
    pub const fn cc0_ccv(self) -> crate::common::Reg<regs::Cc0Ccv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "CC Channel Value Peek Register."]
    #[inline(always)]
    pub const fn cc0_ccvp(self) -> crate::common::Reg<regs::Cc0Ccvp, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "CC Channel Buffer Register."]
    #[inline(always)]
    pub const fn cc0_ccvb(self) -> crate::common::Reg<regs::Cc0Ccvb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "CC Channel Control Register."]
    #[inline(always)]
    pub const fn cc1_ctrl(self) -> crate::common::Reg<regs::Cc1Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "CC Channel Value Register."]
    #[inline(always)]
    pub const fn cc1_ccv(self) -> crate::common::Reg<regs::Cc1Ccv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "CC Channel Value Peek Register."]
    #[inline(always)]
    pub const fn cc1_ccvp(self) -> crate::common::Reg<regs::Cc1Ccvp, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "CC Channel Buffer Register."]
    #[inline(always)]
    pub const fn cc1_ccvb(self) -> crate::common::Reg<regs::Cc1Ccvb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "CC Channel Control Register."]
    #[inline(always)]
    pub const fn cc2_ctrl(self) -> crate::common::Reg<regs::Cc2Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "CC Channel Value Register."]
    #[inline(always)]
    pub const fn cc2_ccv(self) -> crate::common::Reg<regs::Cc2Ccv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "CC Channel Value Peek Register."]
    #[inline(always)]
    pub const fn cc2_ccvp(self) -> crate::common::Reg<regs::Cc2Ccvp, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "CC Channel Buffer Register."]
    #[inline(always)]
    pub const fn cc2_ccvb(self) -> crate::common::Reg<regs::Cc2Ccvb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "DTI Control Register."]
    #[inline(always)]
    pub const fn dtctrl(self) -> crate::common::Reg<regs::Dtctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "DTI Time Control Register."]
    #[inline(always)]
    pub const fn dttime(self) -> crate::common::Reg<regs::Dttime, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
    #[doc = "DTI Fault Configuration Register."]
    #[inline(always)]
    pub const fn dtfc(self) -> crate::common::Reg<regs::Dtfc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "DTI Output Generation Enable Register."]
    #[inline(always)]
    pub const fn dtogen(self) -> crate::common::Reg<regs::Dtogen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
    #[doc = "DTI Fault Register."]
    #[inline(always)]
    pub const fn dtfault(self) -> crate::common::Reg<regs::Dtfault, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "DTI Fault Clear Register."]
    #[inline(always)]
    pub const fn dtfaultc(self) -> crate::common::Reg<regs::Dtfaultc, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "DTI Configuration Lock Register."]
    #[inline(always)]
    pub const fn dtlock(self) -> crate::common::Reg<regs::Dtlock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
}
pub mod regs {
    #[doc = "CC Channel Value Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc0Ccv(pub u32);
    impl Cc0Ccv {
        #[doc = "CC Channel Value."]
        #[must_use]
        #[inline(always)]
        pub const fn ccv(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CC Channel Value."]
        #[inline(always)]
        pub const fn set_ccv(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Cc0Ccv {
        #[inline(always)]
        fn default() -> Cc0Ccv {
            Cc0Ccv(0)
        }
    }
    impl core::fmt::Debug for Cc0Ccv {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc0Ccv").field("ccv", &self.ccv()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc0Ccv {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cc0Ccv {{ ccv: {=u16:?} }}", self.ccv())
        }
    }
    #[doc = "CC Channel Buffer Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc0Ccvb(pub u32);
    impl Cc0Ccvb {
        #[doc = "CC Channel Value Buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn ccvb(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CC Channel Value Buffer."]
        #[inline(always)]
        pub const fn set_ccvb(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Cc0Ccvb {
        #[inline(always)]
        fn default() -> Cc0Ccvb {
            Cc0Ccvb(0)
        }
    }
    impl core::fmt::Debug for Cc0Ccvb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc0Ccvb").field("ccvb", &self.ccvb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc0Ccvb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cc0Ccvb {{ ccvb: {=u16:?} }}", self.ccvb())
        }
    }
    #[doc = "CC Channel Value Peek Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc0Ccvp(pub u32);
    impl Cc0Ccvp {
        #[doc = "CC Channel Value Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn ccvp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CC Channel Value Peek."]
        #[inline(always)]
        pub const fn set_ccvp(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Cc0Ccvp {
        #[inline(always)]
        fn default() -> Cc0Ccvp {
            Cc0Ccvp(0)
        }
    }
    impl core::fmt::Debug for Cc0Ccvp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc0Ccvp").field("ccvp", &self.ccvp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc0Ccvp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cc0Ccvp {{ ccvp: {=u16:?} }}", self.ccvp())
        }
    }
    #[doc = "CC Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc0Ctrl(pub u32);
    impl Cc0Ctrl {
        #[doc = "CC Channel Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Cc0CtrlMode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Cc0CtrlMode::from_bits(val as u8)
        }
        #[doc = "CC Channel Mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Cc0CtrlMode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Output Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn outinv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Output Invert."]
        #[inline(always)]
        pub const fn set_outinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Compare Output Initial State."]
        #[must_use]
        #[inline(always)]
        pub const fn coist(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Output Initial State."]
        #[inline(always)]
        pub const fn set_coist(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Compare Match Output Action."]
        #[must_use]
        #[inline(always)]
        pub const fn cmoa(&self) -> super::vals::Cc0CtrlCmoa {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Cc0CtrlCmoa::from_bits(val as u8)
        }
        #[doc = "Compare Match Output Action."]
        #[inline(always)]
        pub const fn set_cmoa(&mut self, val: super::vals::Cc0CtrlCmoa) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Counter Overflow Output Action."]
        #[must_use]
        #[inline(always)]
        pub const fn cofoa(&self) -> super::vals::Cc0CtrlCofoa {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Cc0CtrlCofoa::from_bits(val as u8)
        }
        #[doc = "Counter Overflow Output Action."]
        #[inline(always)]
        pub const fn set_cofoa(&mut self, val: super::vals::Cc0CtrlCofoa) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "Counter Underflow Output Action."]
        #[must_use]
        #[inline(always)]
        pub const fn cufoa(&self) -> super::vals::Cc0CtrlCufoa {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Cc0CtrlCufoa::from_bits(val as u8)
        }
        #[doc = "Counter Underflow Output Action."]
        #[inline(always)]
        pub const fn set_cufoa(&mut self, val: super::vals::Cc0CtrlCufoa) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Compare/Capture Channel PRS Input Channel Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn prssel(&self) -> super::vals::Cc0CtrlPrssel {
            let val = (self.0 >> 16usize) & 0x0f;
            super::vals::Cc0CtrlPrssel::from_bits(val as u8)
        }
        #[doc = "Compare/Capture Channel PRS Input Channel Selection."]
        #[inline(always)]
        pub const fn set_prssel(&mut self, val: super::vals::Cc0CtrlPrssel) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val.to_bits() as u32) & 0x0f) << 16usize);
        }
        #[doc = "Input Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn insel(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Input Selection."]
        #[inline(always)]
        pub const fn set_insel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Digital Filter."]
        #[must_use]
        #[inline(always)]
        pub const fn filt(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Digital Filter."]
        #[inline(always)]
        pub const fn set_filt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Input Capture Edge Select."]
        #[must_use]
        #[inline(always)]
        pub const fn icedge(&self) -> super::vals::Cc0CtrlIcedge {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Cc0CtrlIcedge::from_bits(val as u8)
        }
        #[doc = "Input Capture Edge Select."]
        #[inline(always)]
        pub const fn set_icedge(&mut self, val: super::vals::Cc0CtrlIcedge) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Input Capture Event Control."]
        #[must_use]
        #[inline(always)]
        pub const fn icevctrl(&self) -> super::vals::Cc0CtrlIcevctrl {
            let val = (self.0 >> 26usize) & 0x03;
            super::vals::Cc0CtrlIcevctrl::from_bits(val as u8)
        }
        #[doc = "Input Capture Event Control."]
        #[inline(always)]
        pub const fn set_icevctrl(&mut self, val: super::vals::Cc0CtrlIcevctrl) {
            self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
        }
    }
    impl Default for Cc0Ctrl {
        #[inline(always)]
        fn default() -> Cc0Ctrl {
            Cc0Ctrl(0)
        }
    }
    impl core::fmt::Debug for Cc0Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc0Ctrl")
                .field("mode", &self.mode())
                .field("outinv", &self.outinv())
                .field("coist", &self.coist())
                .field("cmoa", &self.cmoa())
                .field("cofoa", &self.cofoa())
                .field("cufoa", &self.cufoa())
                .field("prssel", &self.prssel())
                .field("insel", &self.insel())
                .field("filt", &self.filt())
                .field("icedge", &self.icedge())
                .field("icevctrl", &self.icevctrl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc0Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cc0Ctrl {{ mode: {:?}, outinv: {=bool:?}, coist: {=bool:?}, cmoa: {:?}, cofoa: {:?}, cufoa: {:?}, prssel: {:?}, insel: {=bool:?}, filt: {=bool:?}, icedge: {:?}, icevctrl: {:?} }}",
                self.mode(),
                self.outinv(),
                self.coist(),
                self.cmoa(),
                self.cofoa(),
                self.cufoa(),
                self.prssel(),
                self.insel(),
                self.filt(),
                self.icedge(),
                self.icevctrl()
            )
        }
    }
    #[doc = "CC Channel Value Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc1Ccv(pub u32);
    impl Cc1Ccv {
        #[doc = "CC Channel Value."]
        #[must_use]
        #[inline(always)]
        pub const fn ccv(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CC Channel Value."]
        #[inline(always)]
        pub const fn set_ccv(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Cc1Ccv {
        #[inline(always)]
        fn default() -> Cc1Ccv {
            Cc1Ccv(0)
        }
    }
    impl core::fmt::Debug for Cc1Ccv {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc1Ccv").field("ccv", &self.ccv()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc1Ccv {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cc1Ccv {{ ccv: {=u16:?} }}", self.ccv())
        }
    }
    #[doc = "CC Channel Buffer Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc1Ccvb(pub u32);
    impl Cc1Ccvb {
        #[doc = "CC Channel Value Buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn ccvb(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CC Channel Value Buffer."]
        #[inline(always)]
        pub const fn set_ccvb(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Cc1Ccvb {
        #[inline(always)]
        fn default() -> Cc1Ccvb {
            Cc1Ccvb(0)
        }
    }
    impl core::fmt::Debug for Cc1Ccvb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc1Ccvb").field("ccvb", &self.ccvb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc1Ccvb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cc1Ccvb {{ ccvb: {=u16:?} }}", self.ccvb())
        }
    }
    #[doc = "CC Channel Value Peek Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc1Ccvp(pub u32);
    impl Cc1Ccvp {
        #[doc = "CC Channel Value Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn ccvp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CC Channel Value Peek."]
        #[inline(always)]
        pub const fn set_ccvp(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Cc1Ccvp {
        #[inline(always)]
        fn default() -> Cc1Ccvp {
            Cc1Ccvp(0)
        }
    }
    impl core::fmt::Debug for Cc1Ccvp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc1Ccvp").field("ccvp", &self.ccvp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc1Ccvp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cc1Ccvp {{ ccvp: {=u16:?} }}", self.ccvp())
        }
    }
    #[doc = "CC Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc1Ctrl(pub u32);
    impl Cc1Ctrl {
        #[doc = "CC Channel Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Cc1CtrlMode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Cc1CtrlMode::from_bits(val as u8)
        }
        #[doc = "CC Channel Mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Cc1CtrlMode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Output Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn outinv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Output Invert."]
        #[inline(always)]
        pub const fn set_outinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Compare Output Initial State."]
        #[must_use]
        #[inline(always)]
        pub const fn coist(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Output Initial State."]
        #[inline(always)]
        pub const fn set_coist(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Compare Match Output Action."]
        #[must_use]
        #[inline(always)]
        pub const fn cmoa(&self) -> super::vals::Cc1CtrlCmoa {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Cc1CtrlCmoa::from_bits(val as u8)
        }
        #[doc = "Compare Match Output Action."]
        #[inline(always)]
        pub const fn set_cmoa(&mut self, val: super::vals::Cc1CtrlCmoa) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Counter Overflow Output Action."]
        #[must_use]
        #[inline(always)]
        pub const fn cofoa(&self) -> super::vals::Cc1CtrlCofoa {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Cc1CtrlCofoa::from_bits(val as u8)
        }
        #[doc = "Counter Overflow Output Action."]
        #[inline(always)]
        pub const fn set_cofoa(&mut self, val: super::vals::Cc1CtrlCofoa) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "Counter Underflow Output Action."]
        #[must_use]
        #[inline(always)]
        pub const fn cufoa(&self) -> super::vals::Cc1CtrlCufoa {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Cc1CtrlCufoa::from_bits(val as u8)
        }
        #[doc = "Counter Underflow Output Action."]
        #[inline(always)]
        pub const fn set_cufoa(&mut self, val: super::vals::Cc1CtrlCufoa) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Compare/Capture Channel PRS Input Channel Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn prssel(&self) -> super::vals::Cc1CtrlPrssel {
            let val = (self.0 >> 16usize) & 0x0f;
            super::vals::Cc1CtrlPrssel::from_bits(val as u8)
        }
        #[doc = "Compare/Capture Channel PRS Input Channel Selection."]
        #[inline(always)]
        pub const fn set_prssel(&mut self, val: super::vals::Cc1CtrlPrssel) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val.to_bits() as u32) & 0x0f) << 16usize);
        }
        #[doc = "Input Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn insel(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Input Selection."]
        #[inline(always)]
        pub const fn set_insel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Digital Filter."]
        #[must_use]
        #[inline(always)]
        pub const fn filt(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Digital Filter."]
        #[inline(always)]
        pub const fn set_filt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Input Capture Edge Select."]
        #[must_use]
        #[inline(always)]
        pub const fn icedge(&self) -> super::vals::Cc1CtrlIcedge {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Cc1CtrlIcedge::from_bits(val as u8)
        }
        #[doc = "Input Capture Edge Select."]
        #[inline(always)]
        pub const fn set_icedge(&mut self, val: super::vals::Cc1CtrlIcedge) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Input Capture Event Control."]
        #[must_use]
        #[inline(always)]
        pub const fn icevctrl(&self) -> super::vals::Cc1CtrlIcevctrl {
            let val = (self.0 >> 26usize) & 0x03;
            super::vals::Cc1CtrlIcevctrl::from_bits(val as u8)
        }
        #[doc = "Input Capture Event Control."]
        #[inline(always)]
        pub const fn set_icevctrl(&mut self, val: super::vals::Cc1CtrlIcevctrl) {
            self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
        }
    }
    impl Default for Cc1Ctrl {
        #[inline(always)]
        fn default() -> Cc1Ctrl {
            Cc1Ctrl(0)
        }
    }
    impl core::fmt::Debug for Cc1Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc1Ctrl")
                .field("mode", &self.mode())
                .field("outinv", &self.outinv())
                .field("coist", &self.coist())
                .field("cmoa", &self.cmoa())
                .field("cofoa", &self.cofoa())
                .field("cufoa", &self.cufoa())
                .field("prssel", &self.prssel())
                .field("insel", &self.insel())
                .field("filt", &self.filt())
                .field("icedge", &self.icedge())
                .field("icevctrl", &self.icevctrl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc1Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cc1Ctrl {{ mode: {:?}, outinv: {=bool:?}, coist: {=bool:?}, cmoa: {:?}, cofoa: {:?}, cufoa: {:?}, prssel: {:?}, insel: {=bool:?}, filt: {=bool:?}, icedge: {:?}, icevctrl: {:?} }}",
                self.mode(),
                self.outinv(),
                self.coist(),
                self.cmoa(),
                self.cofoa(),
                self.cufoa(),
                self.prssel(),
                self.insel(),
                self.filt(),
                self.icedge(),
                self.icevctrl()
            )
        }
    }
    #[doc = "CC Channel Value Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc2Ccv(pub u32);
    impl Cc2Ccv {
        #[doc = "CC Channel Value."]
        #[must_use]
        #[inline(always)]
        pub const fn ccv(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CC Channel Value."]
        #[inline(always)]
        pub const fn set_ccv(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Cc2Ccv {
        #[inline(always)]
        fn default() -> Cc2Ccv {
            Cc2Ccv(0)
        }
    }
    impl core::fmt::Debug for Cc2Ccv {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc2Ccv").field("ccv", &self.ccv()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc2Ccv {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cc2Ccv {{ ccv: {=u16:?} }}", self.ccv())
        }
    }
    #[doc = "CC Channel Buffer Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc2Ccvb(pub u32);
    impl Cc2Ccvb {
        #[doc = "CC Channel Value Buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn ccvb(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CC Channel Value Buffer."]
        #[inline(always)]
        pub const fn set_ccvb(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Cc2Ccvb {
        #[inline(always)]
        fn default() -> Cc2Ccvb {
            Cc2Ccvb(0)
        }
    }
    impl core::fmt::Debug for Cc2Ccvb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc2Ccvb").field("ccvb", &self.ccvb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc2Ccvb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cc2Ccvb {{ ccvb: {=u16:?} }}", self.ccvb())
        }
    }
    #[doc = "CC Channel Value Peek Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc2Ccvp(pub u32);
    impl Cc2Ccvp {
        #[doc = "CC Channel Value Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn ccvp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "CC Channel Value Peek."]
        #[inline(always)]
        pub const fn set_ccvp(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Cc2Ccvp {
        #[inline(always)]
        fn default() -> Cc2Ccvp {
            Cc2Ccvp(0)
        }
    }
    impl core::fmt::Debug for Cc2Ccvp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc2Ccvp").field("ccvp", &self.ccvp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc2Ccvp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cc2Ccvp {{ ccvp: {=u16:?} }}", self.ccvp())
        }
    }
    #[doc = "CC Channel Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cc2Ctrl(pub u32);
    impl Cc2Ctrl {
        #[doc = "CC Channel Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Cc2CtrlMode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Cc2CtrlMode::from_bits(val as u8)
        }
        #[doc = "CC Channel Mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Cc2CtrlMode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Output Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn outinv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Output Invert."]
        #[inline(always)]
        pub const fn set_outinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Compare Output Initial State."]
        #[must_use]
        #[inline(always)]
        pub const fn coist(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Output Initial State."]
        #[inline(always)]
        pub const fn set_coist(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Compare Match Output Action."]
        #[must_use]
        #[inline(always)]
        pub const fn cmoa(&self) -> super::vals::Cc2CtrlCmoa {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Cc2CtrlCmoa::from_bits(val as u8)
        }
        #[doc = "Compare Match Output Action."]
        #[inline(always)]
        pub const fn set_cmoa(&mut self, val: super::vals::Cc2CtrlCmoa) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Counter Overflow Output Action."]
        #[must_use]
        #[inline(always)]
        pub const fn cofoa(&self) -> super::vals::Cc2CtrlCofoa {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Cc2CtrlCofoa::from_bits(val as u8)
        }
        #[doc = "Counter Overflow Output Action."]
        #[inline(always)]
        pub const fn set_cofoa(&mut self, val: super::vals::Cc2CtrlCofoa) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "Counter Underflow Output Action."]
        #[must_use]
        #[inline(always)]
        pub const fn cufoa(&self) -> super::vals::Cc2CtrlCufoa {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Cc2CtrlCufoa::from_bits(val as u8)
        }
        #[doc = "Counter Underflow Output Action."]
        #[inline(always)]
        pub const fn set_cufoa(&mut self, val: super::vals::Cc2CtrlCufoa) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Compare/Capture Channel PRS Input Channel Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn prssel(&self) -> super::vals::Cc2CtrlPrssel {
            let val = (self.0 >> 16usize) & 0x0f;
            super::vals::Cc2CtrlPrssel::from_bits(val as u8)
        }
        #[doc = "Compare/Capture Channel PRS Input Channel Selection."]
        #[inline(always)]
        pub const fn set_prssel(&mut self, val: super::vals::Cc2CtrlPrssel) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val.to_bits() as u32) & 0x0f) << 16usize);
        }
        #[doc = "Input Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn insel(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Input Selection."]
        #[inline(always)]
        pub const fn set_insel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Digital Filter."]
        #[must_use]
        #[inline(always)]
        pub const fn filt(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Digital Filter."]
        #[inline(always)]
        pub const fn set_filt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Input Capture Edge Select."]
        #[must_use]
        #[inline(always)]
        pub const fn icedge(&self) -> super::vals::Cc2CtrlIcedge {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Cc2CtrlIcedge::from_bits(val as u8)
        }
        #[doc = "Input Capture Edge Select."]
        #[inline(always)]
        pub const fn set_icedge(&mut self, val: super::vals::Cc2CtrlIcedge) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Input Capture Event Control."]
        #[must_use]
        #[inline(always)]
        pub const fn icevctrl(&self) -> super::vals::Cc2CtrlIcevctrl {
            let val = (self.0 >> 26usize) & 0x03;
            super::vals::Cc2CtrlIcevctrl::from_bits(val as u8)
        }
        #[doc = "Input Capture Event Control."]
        #[inline(always)]
        pub const fn set_icevctrl(&mut self, val: super::vals::Cc2CtrlIcevctrl) {
            self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
        }
    }
    impl Default for Cc2Ctrl {
        #[inline(always)]
        fn default() -> Cc2Ctrl {
            Cc2Ctrl(0)
        }
    }
    impl core::fmt::Debug for Cc2Ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cc2Ctrl")
                .field("mode", &self.mode())
                .field("outinv", &self.outinv())
                .field("coist", &self.coist())
                .field("cmoa", &self.cmoa())
                .field("cofoa", &self.cofoa())
                .field("cufoa", &self.cufoa())
                .field("prssel", &self.prssel())
                .field("insel", &self.insel())
                .field("filt", &self.filt())
                .field("icedge", &self.icedge())
                .field("icevctrl", &self.icevctrl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cc2Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cc2Ctrl {{ mode: {:?}, outinv: {=bool:?}, coist: {=bool:?}, cmoa: {:?}, cofoa: {:?}, cufoa: {:?}, prssel: {:?}, insel: {=bool:?}, filt: {=bool:?}, icedge: {:?}, icevctrl: {:?} }}",
                self.mode(),
                self.outinv(),
                self.coist(),
                self.cmoa(),
                self.cofoa(),
                self.cufoa(),
                self.prssel(),
                self.insel(),
                self.filt(),
                self.icedge(),
                self.icevctrl()
            )
        }
    }
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Start Timer."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Start Timer."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Stop Timer."]
        #[must_use]
        #[inline(always)]
        pub const fn stop(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Stop Timer."]
        #[inline(always)]
        pub const fn set_stop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ start: {=bool:?}, stop: {=bool:?} }}",
                self.start(),
                self.stop()
            )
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
        pub const fn cnt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Counter Value."]
        #[inline(always)]
        pub const fn set_cnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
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
            defmt::write!(f, "Cnt {{ cnt: {=u16:?} }}", self.cnt())
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Timer Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::CtrlMode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::CtrlMode::from_bits(val as u8)
        }
        #[doc = "Timer Mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::CtrlMode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Timer Start/Stop/Reload Synchronization."]
        #[must_use]
        #[inline(always)]
        pub const fn sync(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timer Start/Stop/Reload Synchronization."]
        #[inline(always)]
        pub const fn set_sync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "One-shot Mode Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn osmen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "One-shot Mode Enable."]
        #[inline(always)]
        pub const fn set_osmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Quadrature Decoder Mode Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn qdm(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Quadrature Decoder Mode Selection."]
        #[inline(always)]
        pub const fn set_qdm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Debug Mode Run Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn debugrun(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Debug Mode Run Enable."]
        #[inline(always)]
        pub const fn set_debugrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "DMA Request Clear on Active."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaclract(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "DMA Request Clear on Active."]
        #[inline(always)]
        pub const fn set_dmaclract(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Timer Rising Input Edge Action."]
        #[must_use]
        #[inline(always)]
        pub const fn risea(&self) -> super::vals::Risea {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Risea::from_bits(val as u8)
        }
        #[doc = "Timer Rising Input Edge Action."]
        #[inline(always)]
        pub const fn set_risea(&mut self, val: super::vals::Risea) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Timer Falling Input Edge Action."]
        #[must_use]
        #[inline(always)]
        pub const fn falla(&self) -> super::vals::Falla {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Falla::from_bits(val as u8)
        }
        #[doc = "Timer Falling Input Edge Action."]
        #[inline(always)]
        pub const fn set_falla(&mut self, val: super::vals::Falla) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "2x Count Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn x2cnt(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "2x Count Mode."]
        #[inline(always)]
        pub const fn set_x2cnt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Clock Source Select."]
        #[must_use]
        #[inline(always)]
        pub const fn clksel(&self) -> super::vals::Clksel {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Clksel::from_bits(val as u8)
        }
        #[doc = "Clock Source Select."]
        #[inline(always)]
        pub const fn set_clksel(&mut self, val: super::vals::Clksel) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Prescaler Setting."]
        #[must_use]
        #[inline(always)]
        pub const fn presc(&self) -> super::vals::Presc {
            let val = (self.0 >> 24usize) & 0x0f;
            super::vals::Presc::from_bits(val as u8)
        }
        #[doc = "Prescaler Setting."]
        #[inline(always)]
        pub const fn set_presc(&mut self, val: super::vals::Presc) {
            self.0 = (self.0 & !(0x0f << 24usize)) | (((val.to_bits() as u32) & 0x0f) << 24usize);
        }
        #[doc = "Always Track Inputs."]
        #[must_use]
        #[inline(always)]
        pub const fn ati(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Always Track Inputs."]
        #[inline(always)]
        pub const fn set_ati(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Reload-Start Sets Compare Output initial State."]
        #[must_use]
        #[inline(always)]
        pub const fn rsscoist(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Reload-Start Sets Compare Output initial State."]
        #[inline(always)]
        pub const fn set_rsscoist(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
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
                .field("sync", &self.sync())
                .field("osmen", &self.osmen())
                .field("qdm", &self.qdm())
                .field("debugrun", &self.debugrun())
                .field("dmaclract", &self.dmaclract())
                .field("risea", &self.risea())
                .field("falla", &self.falla())
                .field("x2cnt", &self.x2cnt())
                .field("clksel", &self.clksel())
                .field("presc", &self.presc())
                .field("ati", &self.ati())
                .field("rsscoist", &self.rsscoist())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ mode: {:?}, sync: {=bool:?}, osmen: {=bool:?}, qdm: {=bool:?}, debugrun: {=bool:?}, dmaclract: {=bool:?}, risea: {:?}, falla: {:?}, x2cnt: {=bool:?}, clksel: {:?}, presc: {:?}, ati: {=bool:?}, rsscoist: {=bool:?} }}",
                self.mode(),
                self.sync(),
                self.osmen(),
                self.qdm(),
                self.debugrun(),
                self.dmaclract(),
                self.risea(),
                self.falla(),
                self.x2cnt(),
                self.clksel(),
                self.presc(),
                self.ati(),
                self.rsscoist()
            )
        }
    }
    #[doc = "DTI Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtctrl(pub u32);
    impl Dtctrl {
        #[doc = "DTI Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dten(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Enable."]
        #[inline(always)]
        pub const fn set_dten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DTI Automatic Start-up Functionality."]
        #[must_use]
        #[inline(always)]
        pub const fn dtdas(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Automatic Start-up Functionality."]
        #[inline(always)]
        pub const fn set_dtdas(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DTI Inactive Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn dtipol(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Inactive Polarity."]
        #[inline(always)]
        pub const fn set_dtipol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "DTI Complementary Output Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn dtcinv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Complementary Output Invert."]
        #[inline(always)]
        pub const fn set_dtcinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "DTI PRS Source Channel Select."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprssel(&self) -> super::vals::Dtprssel {
            let val = (self.0 >> 4usize) & 0x0f;
            super::vals::Dtprssel::from_bits(val as u8)
        }
        #[doc = "DTI PRS Source Channel Select."]
        #[inline(always)]
        pub const fn set_dtprssel(&mut self, val: super::vals::Dtprssel) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val.to_bits() as u32) & 0x0f) << 4usize);
        }
        #[doc = "DTI PRS Source Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprsen(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "DTI PRS Source Enable."]
        #[inline(always)]
        pub const fn set_dtprsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
    }
    impl Default for Dtctrl {
        #[inline(always)]
        fn default() -> Dtctrl {
            Dtctrl(0)
        }
    }
    impl core::fmt::Debug for Dtctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtctrl")
                .field("dten", &self.dten())
                .field("dtdas", &self.dtdas())
                .field("dtipol", &self.dtipol())
                .field("dtcinv", &self.dtcinv())
                .field("dtprssel", &self.dtprssel())
                .field("dtprsen", &self.dtprsen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dtctrl {{ dten: {=bool:?}, dtdas: {=bool:?}, dtipol: {=bool:?}, dtcinv: {=bool:?}, dtprssel: {:?}, dtprsen: {=bool:?} }}",
                self.dten(),
                self.dtdas(),
                self.dtipol(),
                self.dtcinv(),
                self.dtprssel(),
                self.dtprsen()
            )
        }
    }
    #[doc = "DTI Fault Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtfault(pub u32);
    impl Dtfault {
        #[doc = "DTI PRS 0 Fault."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprs0f(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DTI PRS 0 Fault."]
        #[inline(always)]
        pub const fn set_dtprs0f(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DTI PRS 1 Fault."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprs1f(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DTI PRS 1 Fault."]
        #[inline(always)]
        pub const fn set_dtprs1f(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DTI Debugger Fault."]
        #[must_use]
        #[inline(always)]
        pub const fn dtdbgf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Debugger Fault."]
        #[inline(always)]
        pub const fn set_dtdbgf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "DTI Lockup Fault."]
        #[must_use]
        #[inline(always)]
        pub const fn dtlockupf(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Lockup Fault."]
        #[inline(always)]
        pub const fn set_dtlockupf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Dtfault {
        #[inline(always)]
        fn default() -> Dtfault {
            Dtfault(0)
        }
    }
    impl core::fmt::Debug for Dtfault {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtfault")
                .field("dtprs0f", &self.dtprs0f())
                .field("dtprs1f", &self.dtprs1f())
                .field("dtdbgf", &self.dtdbgf())
                .field("dtlockupf", &self.dtlockupf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtfault {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dtfault {{ dtprs0f: {=bool:?}, dtprs1f: {=bool:?}, dtdbgf: {=bool:?}, dtlockupf: {=bool:?} }}",
                self.dtprs0f(),
                self.dtprs1f(),
                self.dtdbgf(),
                self.dtlockupf()
            )
        }
    }
    #[doc = "DTI Fault Clear Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtfaultc(pub u32);
    impl Dtfaultc {
        #[doc = "DTI PRS0 Fault Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprs0fc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DTI PRS0 Fault Clear."]
        #[inline(always)]
        pub const fn set_dtprs0fc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DTI PRS1 Fault Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprs1fc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DTI PRS1 Fault Clear."]
        #[inline(always)]
        pub const fn set_dtprs1fc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DTI Debugger Fault Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn dtdbgfc(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Debugger Fault Clear."]
        #[inline(always)]
        pub const fn set_dtdbgfc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "DTI Lockup Fault Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn tlockupfc(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Lockup Fault Clear."]
        #[inline(always)]
        pub const fn set_tlockupfc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Dtfaultc {
        #[inline(always)]
        fn default() -> Dtfaultc {
            Dtfaultc(0)
        }
    }
    impl core::fmt::Debug for Dtfaultc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtfaultc")
                .field("dtprs0fc", &self.dtprs0fc())
                .field("dtprs1fc", &self.dtprs1fc())
                .field("dtdbgfc", &self.dtdbgfc())
                .field("tlockupfc", &self.tlockupfc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtfaultc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dtfaultc {{ dtprs0fc: {=bool:?}, dtprs1fc: {=bool:?}, dtdbgfc: {=bool:?}, tlockupfc: {=bool:?} }}",
                self.dtprs0fc(),
                self.dtprs1fc(),
                self.dtdbgfc(),
                self.tlockupfc()
            )
        }
    }
    #[doc = "DTI Fault Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtfc(pub u32);
    impl Dtfc {
        #[doc = "DTI PRS Fault Source 0 Select."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprs0fsel(&self) -> super::vals::Dtprs0fsel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Dtprs0fsel::from_bits(val as u8)
        }
        #[doc = "DTI PRS Fault Source 0 Select."]
        #[inline(always)]
        pub const fn set_dtprs0fsel(&mut self, val: super::vals::Dtprs0fsel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "DTI PRS Fault Source 1 Select."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprs1fsel(&self) -> super::vals::Dtprs1fsel {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Dtprs1fsel::from_bits(val as u8)
        }
        #[doc = "DTI PRS Fault Source 1 Select."]
        #[inline(always)]
        pub const fn set_dtprs1fsel(&mut self, val: super::vals::Dtprs1fsel) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "DTI Fault Action."]
        #[must_use]
        #[inline(always)]
        pub const fn dtfa(&self) -> super::vals::Dtfa {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Dtfa::from_bits(val as u8)
        }
        #[doc = "DTI Fault Action."]
        #[inline(always)]
        pub const fn set_dtfa(&mut self, val: super::vals::Dtfa) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "DTI PRS 0 Fault Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprs0fen(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "DTI PRS 0 Fault Enable."]
        #[inline(always)]
        pub const fn set_dtprs0fen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "DTI PRS 1 Fault Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtprs1fen(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "DTI PRS 1 Fault Enable."]
        #[inline(always)]
        pub const fn set_dtprs1fen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "DTI Debugger Fault Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtdbgfen(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Debugger Fault Enable."]
        #[inline(always)]
        pub const fn set_dtdbgfen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "DTI Lockup Fault Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtlockupfen(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "DTI Lockup Fault Enable."]
        #[inline(always)]
        pub const fn set_dtlockupfen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
    }
    impl Default for Dtfc {
        #[inline(always)]
        fn default() -> Dtfc {
            Dtfc(0)
        }
    }
    impl core::fmt::Debug for Dtfc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtfc")
                .field("dtprs0fsel", &self.dtprs0fsel())
                .field("dtprs1fsel", &self.dtprs1fsel())
                .field("dtfa", &self.dtfa())
                .field("dtprs0fen", &self.dtprs0fen())
                .field("dtprs1fen", &self.dtprs1fen())
                .field("dtdbgfen", &self.dtdbgfen())
                .field("dtlockupfen", &self.dtlockupfen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtfc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dtfc {{ dtprs0fsel: {:?}, dtprs1fsel: {:?}, dtfa: {:?}, dtprs0fen: {=bool:?}, dtprs1fen: {=bool:?}, dtdbgfen: {=bool:?}, dtlockupfen: {=bool:?} }}",
                self.dtprs0fsel(),
                self.dtprs1fsel(),
                self.dtfa(),
                self.dtprs0fen(),
                self.dtprs1fen(),
                self.dtdbgfen(),
                self.dtlockupfen()
            )
        }
    }
    #[doc = "DTI Configuration Lock Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtlock(pub u32);
    impl Dtlock {
        #[doc = "DTI Lock Key."]
        #[must_use]
        #[inline(always)]
        pub const fn lockkey(&self) -> super::vals::Lockkey {
            let val = (self.0 >> 0usize) & 0xffff;
            super::vals::Lockkey::from_bits(val as u16)
        }
        #[doc = "DTI Lock Key."]
        #[inline(always)]
        pub const fn set_lockkey(&mut self, val: super::vals::Lockkey) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val.to_bits() as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Dtlock {
        #[inline(always)]
        fn default() -> Dtlock {
            Dtlock(0)
        }
    }
    impl core::fmt::Debug for Dtlock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtlock").field("lockkey", &self.lockkey()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtlock {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dtlock {{ lockkey: {:?} }}", self.lockkey())
        }
    }
    #[doc = "DTI Output Generation Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtogen(pub u32);
    impl Dtogen {
        #[doc = "DTI CC0 Output Generation Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtogcc0en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DTI CC0 Output Generation Enable."]
        #[inline(always)]
        pub const fn set_dtogcc0en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DTI CC1 Output Generation Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtogcc1en(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DTI CC1 Output Generation Enable."]
        #[inline(always)]
        pub const fn set_dtogcc1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DTI CC2 Output Generation Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtogcc2en(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DTI CC2 Output Generation Enable."]
        #[inline(always)]
        pub const fn set_dtogcc2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "DTI CDTI0 Output Generation Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtogcdti0en(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "DTI CDTI0 Output Generation Enable."]
        #[inline(always)]
        pub const fn set_dtogcdti0en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "DTI CDTI1 Output Generation Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtogcdti1en(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "DTI CDTI1 Output Generation Enable."]
        #[inline(always)]
        pub const fn set_dtogcdti1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "DTI CDTI2 Output Generation Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dtogcdti2en(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "DTI CDTI2 Output Generation Enable."]
        #[inline(always)]
        pub const fn set_dtogcdti2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Dtogen {
        #[inline(always)]
        fn default() -> Dtogen {
            Dtogen(0)
        }
    }
    impl core::fmt::Debug for Dtogen {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtogen")
                .field("dtogcc0en", &self.dtogcc0en())
                .field("dtogcc1en", &self.dtogcc1en())
                .field("dtogcc2en", &self.dtogcc2en())
                .field("dtogcdti0en", &self.dtogcdti0en())
                .field("dtogcdti1en", &self.dtogcdti1en())
                .field("dtogcdti2en", &self.dtogcdti2en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtogen {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dtogen {{ dtogcc0en: {=bool:?}, dtogcc1en: {=bool:?}, dtogcc2en: {=bool:?}, dtogcdti0en: {=bool:?}, dtogcdti1en: {=bool:?}, dtogcdti2en: {=bool:?} }}",
                self.dtogcc0en(),
                self.dtogcc1en(),
                self.dtogcc2en(),
                self.dtogcdti0en(),
                self.dtogcdti1en(),
                self.dtogcdti2en()
            )
        }
    }
    #[doc = "DTI Time Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dttime(pub u32);
    impl Dttime {
        #[doc = "DTI Prescaler Setting."]
        #[must_use]
        #[inline(always)]
        pub const fn dtpresc(&self) -> super::vals::Dtpresc {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::Dtpresc::from_bits(val as u8)
        }
        #[doc = "DTI Prescaler Setting."]
        #[inline(always)]
        pub const fn set_dtpresc(&mut self, val: super::vals::Dtpresc) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "DTI Rise-time."]
        #[must_use]
        #[inline(always)]
        pub const fn dtriset(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "DTI Rise-time."]
        #[inline(always)]
        pub const fn set_dtriset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "DTI Fall-time."]
        #[must_use]
        #[inline(always)]
        pub const fn dtfallt(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x3f;
            val as u8
        }
        #[doc = "DTI Fall-time."]
        #[inline(always)]
        pub const fn set_dtfallt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
        }
    }
    impl Default for Dttime {
        #[inline(always)]
        fn default() -> Dttime {
            Dttime(0)
        }
    }
    impl core::fmt::Debug for Dttime {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dttime")
                .field("dtpresc", &self.dtpresc())
                .field("dtriset", &self.dtriset())
                .field("dtfallt", &self.dtfallt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dttime {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dttime {{ dtpresc: {:?}, dtriset: {=u8:?}, dtfallt: {=u8:?} }}",
                self.dtpresc(),
                self.dtriset(),
                self.dtfallt()
            )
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
        #[doc = "Underflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn uf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Underflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CC Channel 0 Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cc0(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 0 Interrupt Enable."]
        #[inline(always)]
        pub const fn set_cc0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "CC Channel 1 Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cc1(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 1 Interrupt Enable."]
        #[inline(always)]
        pub const fn set_cc1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CC Channel 2 Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cc2(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 2 Interrupt Enable."]
        #[inline(always)]
        pub const fn set_cc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "CC Channel 0 Input Capture Buffer Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn icbof0(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 0 Input Capture Buffer Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_icbof0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CC Channel 1 Input Capture Buffer Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn icbof1(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 1 Input Capture Buffer Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_icbof1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "CC Channel 2 Input Capture Buffer Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn icbof2(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 2 Input Capture Buffer Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_icbof2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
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
                .field("uf", &self.uf())
                .field("cc0", &self.cc0())
                .field("cc1", &self.cc1())
                .field("cc2", &self.cc2())
                .field("icbof0", &self.icbof0())
                .field("icbof1", &self.icbof1())
                .field("icbof2", &self.icbof2())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ of: {=bool:?}, uf: {=bool:?}, cc0: {=bool:?}, cc1: {=bool:?}, cc2: {=bool:?}, icbof0: {=bool:?}, icbof1: {=bool:?}, icbof2: {=bool:?} }}",
                self.of(),
                self.uf(),
                self.cc0(),
                self.cc1(),
                self.cc2(),
                self.icbof0(),
                self.icbof1(),
                self.icbof2()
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
        #[doc = "Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn uf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CC Channel 0 Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cc0(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 0 Interrupt Flag."]
        #[inline(always)]
        pub const fn set_cc0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "CC Channel 1 Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cc1(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 1 Interrupt Flag."]
        #[inline(always)]
        pub const fn set_cc1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CC Channel 2 Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cc2(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 2 Interrupt Flag."]
        #[inline(always)]
        pub const fn set_cc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "CC Channel 0 Input Capture Buffer Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn icbof0(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 0 Input Capture Buffer Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_icbof0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CC Channel 1 Input Capture Buffer Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn icbof1(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 1 Input Capture Buffer Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_icbof1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "CC Channel 2 Input Capture Buffer Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn icbof2(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 2 Input Capture Buffer Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_icbof2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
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
                .field("uf", &self.uf())
                .field("cc0", &self.cc0())
                .field("cc1", &self.cc1())
                .field("cc2", &self.cc2())
                .field("icbof0", &self.icbof0())
                .field("icbof1", &self.icbof1())
                .field("icbof2", &self.icbof2())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ of: {=bool:?}, uf: {=bool:?}, cc0: {=bool:?}, cc1: {=bool:?}, cc2: {=bool:?}, icbof0: {=bool:?}, icbof1: {=bool:?}, icbof2: {=bool:?} }}",
                self.of(),
                self.uf(),
                self.cc0(),
                self.cc1(),
                self.cc2(),
                self.icbof0(),
                self.icbof1(),
                self.icbof2()
            )
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "CC Channel 0 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cc0pen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 0 Pin Enable."]
        #[inline(always)]
        pub const fn set_cc0pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CC Channel 1 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cc1pen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 1 Pin Enable."]
        #[inline(always)]
        pub const fn set_cc1pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CC Channel 2 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cc2pen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 2 Pin Enable."]
        #[inline(always)]
        pub const fn set_cc2pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "CC Channel 0 Complementary Dead-Time Insertion Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cdti0pen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 0 Complementary Dead-Time Insertion Pin Enable."]
        #[inline(always)]
        pub const fn set_cdti0pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CC Channel 1 Complementary Dead-Time Insertion Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cdti1pen(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 1 Complementary Dead-Time Insertion Pin Enable."]
        #[inline(always)]
        pub const fn set_cdti1pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "CC Channel 2 Complementary Dead-Time Insertion Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cdti2pen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "CC Channel 2 Complementary Dead-Time Insertion Pin Enable."]
        #[inline(always)]
        pub const fn set_cdti2pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "I/O Location."]
        #[must_use]
        #[inline(always)]
        pub const fn location(&self) -> super::vals::Location {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Location::from_bits(val as u8)
        }
        #[doc = "I/O Location."]
        #[inline(always)]
        pub const fn set_location(&mut self, val: super::vals::Location) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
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
                .field("cc0pen", &self.cc0pen())
                .field("cc1pen", &self.cc1pen())
                .field("cc2pen", &self.cc2pen())
                .field("cdti0pen", &self.cdti0pen())
                .field("cdti1pen", &self.cdti1pen())
                .field("cdti2pen", &self.cdti2pen())
                .field("location", &self.location())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ cc0pen: {=bool:?}, cc1pen: {=bool:?}, cc2pen: {=bool:?}, cdti0pen: {=bool:?}, cdti1pen: {=bool:?}, cdti2pen: {=bool:?}, location: {:?} }}",
                self.cc0pen(),
                self.cc1pen(),
                self.cc2pen(),
                self.cdti0pen(),
                self.cdti1pen(),
                self.cdti2pen(),
                self.location()
            )
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Running."]
        #[must_use]
        #[inline(always)]
        pub const fn running(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Running."]
        #[inline(always)]
        pub const fn set_running(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn dir(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Direction."]
        #[inline(always)]
        pub const fn set_dir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "TOPB Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn topbv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "TOPB Valid."]
        #[inline(always)]
        pub const fn set_topbv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "CC0 CCVB Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn ccvbv0(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CC0 CCVB Valid."]
        #[inline(always)]
        pub const fn set_ccvbv0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CC1 CCVB Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn ccvbv1(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CC1 CCVB Valid."]
        #[inline(always)]
        pub const fn set_ccvbv1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "CC2 CCVB Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn ccvbv2(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "CC2 CCVB Valid."]
        #[inline(always)]
        pub const fn set_ccvbv2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "CC0 Input Capture Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn icv0(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "CC0 Input Capture Valid."]
        #[inline(always)]
        pub const fn set_icv0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "CC1 Input Capture Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn icv1(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "CC1 Input Capture Valid."]
        #[inline(always)]
        pub const fn set_icv1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "CC2 Input Capture Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn icv2(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "CC2 Input Capture Valid."]
        #[inline(always)]
        pub const fn set_icv2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "CC0 Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn ccpol0(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "CC0 Polarity."]
        #[inline(always)]
        pub const fn set_ccpol0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "CC1 Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn ccpol1(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "CC1 Polarity."]
        #[inline(always)]
        pub const fn set_ccpol1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "CC2 Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn ccpol2(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "CC2 Polarity."]
        #[inline(always)]
        pub const fn set_ccpol2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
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
                .field("running", &self.running())
                .field("dir", &self.dir())
                .field("topbv", &self.topbv())
                .field("ccvbv0", &self.ccvbv0())
                .field("ccvbv1", &self.ccvbv1())
                .field("ccvbv2", &self.ccvbv2())
                .field("icv0", &self.icv0())
                .field("icv1", &self.icv1())
                .field("icv2", &self.icv2())
                .field("ccpol0", &self.ccpol0())
                .field("ccpol1", &self.ccpol1())
                .field("ccpol2", &self.ccpol2())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ running: {=bool:?}, dir: {=bool:?}, topbv: {=bool:?}, ccvbv0: {=bool:?}, ccvbv1: {=bool:?}, ccvbv2: {=bool:?}, icv0: {=bool:?}, icv1: {=bool:?}, icv2: {=bool:?}, ccpol0: {=bool:?}, ccpol1: {=bool:?}, ccpol2: {=bool:?} }}",
                self.running(),
                self.dir(),
                self.topbv(),
                self.ccvbv0(),
                self.ccvbv1(),
                self.ccvbv2(),
                self.icv0(),
                self.icv1(),
                self.icv2(),
                self.ccpol0(),
                self.ccpol1(),
                self.ccpol2()
            )
        }
    }
    #[doc = "Counter Top Value Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Top(pub u32);
    impl Top {
        #[doc = "Counter Top Value."]
        #[must_use]
        #[inline(always)]
        pub const fn top(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Counter Top Value."]
        #[inline(always)]
        pub const fn set_top(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Top {
        #[inline(always)]
        fn default() -> Top {
            Top(0)
        }
    }
    impl core::fmt::Debug for Top {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Top").field("top", &self.top()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Top {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Top {{ top: {=u16:?} }}", self.top())
        }
    }
    #[doc = "Counter Top Value Buffer Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Topb(pub u32);
    impl Topb {
        #[doc = "Counter Top Value Buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn topb(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Counter Top Value Buffer."]
        #[inline(always)]
        pub const fn set_topb(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Topb {
        #[inline(always)]
        fn default() -> Topb {
            Topb(0)
        }
    }
    impl core::fmt::Debug for Topb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Topb").field("topb", &self.topb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Topb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Topb {{ topb: {=u16:?} }}", self.topb())
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc0CtrlCmoa {
        #[doc = "No action on compare match."]
        None = 0x0,
        #[doc = "Toggle output on compare match."]
        Toggle = 0x01,
        #[doc = "Clear output on compare match."]
        Clear = 0x02,
        #[doc = "Set output on compare match."]
        Set = 0x03,
    }
    impl Cc0CtrlCmoa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc0CtrlCmoa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc0CtrlCmoa {
        #[inline(always)]
        fn from(val: u8) -> Cc0CtrlCmoa {
            Cc0CtrlCmoa::from_bits(val)
        }
    }
    impl From<Cc0CtrlCmoa> for u8 {
        #[inline(always)]
        fn from(val: Cc0CtrlCmoa) -> u8 {
            Cc0CtrlCmoa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc0CtrlCofoa {
        #[doc = "No action on counter overflow."]
        None = 0x0,
        #[doc = "Toggle output on counter overflow."]
        Toggle = 0x01,
        #[doc = "Clear output on counter overflow."]
        Clear = 0x02,
        #[doc = "Set output on counter overflow."]
        Set = 0x03,
    }
    impl Cc0CtrlCofoa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc0CtrlCofoa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc0CtrlCofoa {
        #[inline(always)]
        fn from(val: u8) -> Cc0CtrlCofoa {
            Cc0CtrlCofoa::from_bits(val)
        }
    }
    impl From<Cc0CtrlCofoa> for u8 {
        #[inline(always)]
        fn from(val: Cc0CtrlCofoa) -> u8 {
            Cc0CtrlCofoa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc0CtrlCufoa {
        #[doc = "No action on counter underflow."]
        None = 0x0,
        #[doc = "Toggle output on counter underflow."]
        Toggle = 0x01,
        #[doc = "Clear output on counter underflow."]
        Clear = 0x02,
        #[doc = "Set output on counter underflow."]
        Set = 0x03,
    }
    impl Cc0CtrlCufoa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc0CtrlCufoa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc0CtrlCufoa {
        #[inline(always)]
        fn from(val: u8) -> Cc0CtrlCufoa {
            Cc0CtrlCufoa::from_bits(val)
        }
    }
    impl From<Cc0CtrlCufoa> for u8 {
        #[inline(always)]
        fn from(val: Cc0CtrlCufoa) -> u8 {
            Cc0CtrlCufoa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc0CtrlIcedge {
        #[doc = "Rising edges detected."]
        Rising = 0x0,
        #[doc = "Falling edges detected."]
        Falling = 0x01,
        #[doc = "Both edges detected."]
        Both = 0x02,
        #[doc = "No edge detection, signal is left as it is."]
        None = 0x03,
    }
    impl Cc0CtrlIcedge {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc0CtrlIcedge {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc0CtrlIcedge {
        #[inline(always)]
        fn from(val: u8) -> Cc0CtrlIcedge {
            Cc0CtrlIcedge::from_bits(val)
        }
    }
    impl From<Cc0CtrlIcedge> for u8 {
        #[inline(always)]
        fn from(val: Cc0CtrlIcedge) -> u8 {
            Cc0CtrlIcedge::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc0CtrlIcevctrl {
        #[doc = "PRS output pulse, interrupt flag and DMA request set on every capture."]
        Everyedge = 0x0,
        #[doc = "PRS output pulse, interrupt flag and DMA request set on every second capture."]
        Everysecondedge = 0x01,
        #[doc = "PRS output pulse, interrupt flag and DMA request set on rising edge only (if ICEDGE = BOTH)."]
        Rising = 0x02,
        #[doc = "PRS output pulse, interrupt flag and DMA request set on falling edge only (if ICEDGE = BOTH)."]
        Falling = 0x03,
    }
    impl Cc0CtrlIcevctrl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc0CtrlIcevctrl {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc0CtrlIcevctrl {
        #[inline(always)]
        fn from(val: u8) -> Cc0CtrlIcevctrl {
            Cc0CtrlIcevctrl::from_bits(val)
        }
    }
    impl From<Cc0CtrlIcevctrl> for u8 {
        #[inline(always)]
        fn from(val: Cc0CtrlIcevctrl) -> u8 {
            Cc0CtrlIcevctrl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc0CtrlMode {
        #[doc = "Compare/Capture channel turned off."]
        Off = 0x0,
        #[doc = "Input capture."]
        Inputcapture = 0x01,
        #[doc = "Output compare."]
        Outputcompare = 0x02,
        #[doc = "Pulse-Width Modulation."]
        Pwm = 0x03,
    }
    impl Cc0CtrlMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc0CtrlMode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc0CtrlMode {
        #[inline(always)]
        fn from(val: u8) -> Cc0CtrlMode {
            Cc0CtrlMode::from_bits(val)
        }
    }
    impl From<Cc0CtrlMode> for u8 {
        #[inline(always)]
        fn from(val: Cc0CtrlMode) -> u8 {
            Cc0CtrlMode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc0CtrlPrssel {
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
    impl Cc0CtrlPrssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc0CtrlPrssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc0CtrlPrssel {
        #[inline(always)]
        fn from(val: u8) -> Cc0CtrlPrssel {
            Cc0CtrlPrssel::from_bits(val)
        }
    }
    impl From<Cc0CtrlPrssel> for u8 {
        #[inline(always)]
        fn from(val: Cc0CtrlPrssel) -> u8 {
            Cc0CtrlPrssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc1CtrlCmoa {
        #[doc = "No action on compare match."]
        None = 0x0,
        #[doc = "Toggle output on compare match."]
        Toggle = 0x01,
        #[doc = "Clear output on compare match."]
        Clear = 0x02,
        #[doc = "Set output on compare match."]
        Set = 0x03,
    }
    impl Cc1CtrlCmoa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc1CtrlCmoa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc1CtrlCmoa {
        #[inline(always)]
        fn from(val: u8) -> Cc1CtrlCmoa {
            Cc1CtrlCmoa::from_bits(val)
        }
    }
    impl From<Cc1CtrlCmoa> for u8 {
        #[inline(always)]
        fn from(val: Cc1CtrlCmoa) -> u8 {
            Cc1CtrlCmoa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc1CtrlCofoa {
        #[doc = "No action on counter overflow."]
        None = 0x0,
        #[doc = "Toggle output on counter overflow."]
        Toggle = 0x01,
        #[doc = "Clear output on counter overflow."]
        Clear = 0x02,
        #[doc = "Set output on counter overflow."]
        Set = 0x03,
    }
    impl Cc1CtrlCofoa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc1CtrlCofoa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc1CtrlCofoa {
        #[inline(always)]
        fn from(val: u8) -> Cc1CtrlCofoa {
            Cc1CtrlCofoa::from_bits(val)
        }
    }
    impl From<Cc1CtrlCofoa> for u8 {
        #[inline(always)]
        fn from(val: Cc1CtrlCofoa) -> u8 {
            Cc1CtrlCofoa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc1CtrlCufoa {
        #[doc = "No action on counter underflow."]
        None = 0x0,
        #[doc = "Toggle output on counter underflow."]
        Toggle = 0x01,
        #[doc = "Clear output on counter underflow."]
        Clear = 0x02,
        #[doc = "Set output on counter underflow."]
        Set = 0x03,
    }
    impl Cc1CtrlCufoa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc1CtrlCufoa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc1CtrlCufoa {
        #[inline(always)]
        fn from(val: u8) -> Cc1CtrlCufoa {
            Cc1CtrlCufoa::from_bits(val)
        }
    }
    impl From<Cc1CtrlCufoa> for u8 {
        #[inline(always)]
        fn from(val: Cc1CtrlCufoa) -> u8 {
            Cc1CtrlCufoa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc1CtrlIcedge {
        #[doc = "Rising edges detected."]
        Rising = 0x0,
        #[doc = "Falling edges detected."]
        Falling = 0x01,
        #[doc = "Both edges detected."]
        Both = 0x02,
        #[doc = "No edge detection, signal is left as it is."]
        None = 0x03,
    }
    impl Cc1CtrlIcedge {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc1CtrlIcedge {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc1CtrlIcedge {
        #[inline(always)]
        fn from(val: u8) -> Cc1CtrlIcedge {
            Cc1CtrlIcedge::from_bits(val)
        }
    }
    impl From<Cc1CtrlIcedge> for u8 {
        #[inline(always)]
        fn from(val: Cc1CtrlIcedge) -> u8 {
            Cc1CtrlIcedge::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc1CtrlIcevctrl {
        #[doc = "PRS output pulse, interrupt flag and DMA request set on every capture."]
        Everyedge = 0x0,
        #[doc = "PRS output pulse, interrupt flag and DMA request set on every second capture."]
        Everysecondedge = 0x01,
        #[doc = "PRS output pulse, interrupt flag and DMA request set on rising edge only (if ICEDGE = BOTH)."]
        Rising = 0x02,
        #[doc = "PRS output pulse, interrupt flag and DMA request set on falling edge only (if ICEDGE = BOTH)."]
        Falling = 0x03,
    }
    impl Cc1CtrlIcevctrl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc1CtrlIcevctrl {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc1CtrlIcevctrl {
        #[inline(always)]
        fn from(val: u8) -> Cc1CtrlIcevctrl {
            Cc1CtrlIcevctrl::from_bits(val)
        }
    }
    impl From<Cc1CtrlIcevctrl> for u8 {
        #[inline(always)]
        fn from(val: Cc1CtrlIcevctrl) -> u8 {
            Cc1CtrlIcevctrl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc1CtrlMode {
        #[doc = "Compare/Capture channel turned off."]
        Off = 0x0,
        #[doc = "Input capture."]
        Inputcapture = 0x01,
        #[doc = "Output compare."]
        Outputcompare = 0x02,
        #[doc = "Pulse-Width Modulation."]
        Pwm = 0x03,
    }
    impl Cc1CtrlMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc1CtrlMode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc1CtrlMode {
        #[inline(always)]
        fn from(val: u8) -> Cc1CtrlMode {
            Cc1CtrlMode::from_bits(val)
        }
    }
    impl From<Cc1CtrlMode> for u8 {
        #[inline(always)]
        fn from(val: Cc1CtrlMode) -> u8 {
            Cc1CtrlMode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc1CtrlPrssel {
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
    impl Cc1CtrlPrssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc1CtrlPrssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc1CtrlPrssel {
        #[inline(always)]
        fn from(val: u8) -> Cc1CtrlPrssel {
            Cc1CtrlPrssel::from_bits(val)
        }
    }
    impl From<Cc1CtrlPrssel> for u8 {
        #[inline(always)]
        fn from(val: Cc1CtrlPrssel) -> u8 {
            Cc1CtrlPrssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc2CtrlCmoa {
        #[doc = "No action on compare match."]
        None = 0x0,
        #[doc = "Toggle output on compare match."]
        Toggle = 0x01,
        #[doc = "Clear output on compare match."]
        Clear = 0x02,
        #[doc = "Set output on compare match."]
        Set = 0x03,
    }
    impl Cc2CtrlCmoa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc2CtrlCmoa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc2CtrlCmoa {
        #[inline(always)]
        fn from(val: u8) -> Cc2CtrlCmoa {
            Cc2CtrlCmoa::from_bits(val)
        }
    }
    impl From<Cc2CtrlCmoa> for u8 {
        #[inline(always)]
        fn from(val: Cc2CtrlCmoa) -> u8 {
            Cc2CtrlCmoa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc2CtrlCofoa {
        #[doc = "No action on counter overflow."]
        None = 0x0,
        #[doc = "Toggle output on counter overflow."]
        Toggle = 0x01,
        #[doc = "Clear output on counter overflow."]
        Clear = 0x02,
        #[doc = "Set output on counter overflow."]
        Set = 0x03,
    }
    impl Cc2CtrlCofoa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc2CtrlCofoa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc2CtrlCofoa {
        #[inline(always)]
        fn from(val: u8) -> Cc2CtrlCofoa {
            Cc2CtrlCofoa::from_bits(val)
        }
    }
    impl From<Cc2CtrlCofoa> for u8 {
        #[inline(always)]
        fn from(val: Cc2CtrlCofoa) -> u8 {
            Cc2CtrlCofoa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc2CtrlCufoa {
        #[doc = "No action on counter underflow."]
        None = 0x0,
        #[doc = "Toggle output on counter underflow."]
        Toggle = 0x01,
        #[doc = "Clear output on counter underflow."]
        Clear = 0x02,
        #[doc = "Set output on counter underflow."]
        Set = 0x03,
    }
    impl Cc2CtrlCufoa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc2CtrlCufoa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc2CtrlCufoa {
        #[inline(always)]
        fn from(val: u8) -> Cc2CtrlCufoa {
            Cc2CtrlCufoa::from_bits(val)
        }
    }
    impl From<Cc2CtrlCufoa> for u8 {
        #[inline(always)]
        fn from(val: Cc2CtrlCufoa) -> u8 {
            Cc2CtrlCufoa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc2CtrlIcedge {
        #[doc = "Rising edges detected."]
        Rising = 0x0,
        #[doc = "Falling edges detected."]
        Falling = 0x01,
        #[doc = "Both edges detected."]
        Both = 0x02,
        #[doc = "No edge detection, signal is left as it is."]
        None = 0x03,
    }
    impl Cc2CtrlIcedge {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc2CtrlIcedge {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc2CtrlIcedge {
        #[inline(always)]
        fn from(val: u8) -> Cc2CtrlIcedge {
            Cc2CtrlIcedge::from_bits(val)
        }
    }
    impl From<Cc2CtrlIcedge> for u8 {
        #[inline(always)]
        fn from(val: Cc2CtrlIcedge) -> u8 {
            Cc2CtrlIcedge::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc2CtrlIcevctrl {
        #[doc = "PRS output pulse, interrupt flag and DMA request set on every capture."]
        Everyedge = 0x0,
        #[doc = "PRS output pulse, interrupt flag and DMA request set on every second capture."]
        Everysecondedge = 0x01,
        #[doc = "PRS output pulse, interrupt flag and DMA request set on rising edge only (if ICEDGE = BOTH)."]
        Rising = 0x02,
        #[doc = "PRS output pulse, interrupt flag and DMA request set on falling edge only (if ICEDGE = BOTH)."]
        Falling = 0x03,
    }
    impl Cc2CtrlIcevctrl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc2CtrlIcevctrl {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc2CtrlIcevctrl {
        #[inline(always)]
        fn from(val: u8) -> Cc2CtrlIcevctrl {
            Cc2CtrlIcevctrl::from_bits(val)
        }
    }
    impl From<Cc2CtrlIcevctrl> for u8 {
        #[inline(always)]
        fn from(val: Cc2CtrlIcevctrl) -> u8 {
            Cc2CtrlIcevctrl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc2CtrlMode {
        #[doc = "Compare/Capture channel turned off."]
        Off = 0x0,
        #[doc = "Input capture."]
        Inputcapture = 0x01,
        #[doc = "Output compare."]
        Outputcompare = 0x02,
        #[doc = "Pulse-Width Modulation."]
        Pwm = 0x03,
    }
    impl Cc2CtrlMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc2CtrlMode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc2CtrlMode {
        #[inline(always)]
        fn from(val: u8) -> Cc2CtrlMode {
            Cc2CtrlMode::from_bits(val)
        }
    }
    impl From<Cc2CtrlMode> for u8 {
        #[inline(always)]
        fn from(val: Cc2CtrlMode) -> u8 {
            Cc2CtrlMode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cc2CtrlPrssel {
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
    impl Cc2CtrlPrssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cc2CtrlPrssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cc2CtrlPrssel {
        #[inline(always)]
        fn from(val: u8) -> Cc2CtrlPrssel {
            Cc2CtrlPrssel::from_bits(val)
        }
    }
    impl From<Cc2CtrlPrssel> for u8 {
        #[inline(always)]
        fn from(val: Cc2CtrlPrssel) -> u8 {
            Cc2CtrlPrssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clksel {
        #[doc = "Prescaled HFPERCLK."]
        Preschfperclk = 0x0,
        #[doc = "Compare/Capture Channel 1 Input."]
        Cc1 = 0x01,
        #[doc = "Timer is clocked by underflow(down-count) or overflow(up-count) in the lower numbered neighbor Timer."]
        Timerouf = 0x02,
        _RESERVED_3 = 0x03,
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
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum CtrlMode {
        #[doc = "Up-count mode."]
        Up = 0x0,
        #[doc = "Down-count mode."]
        Down = 0x01,
        #[doc = "Up/down-count mode."]
        Updown = 0x02,
        #[doc = "Quadrature decoder mode."]
        Qdec = 0x03,
    }
    impl CtrlMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> CtrlMode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for CtrlMode {
        #[inline(always)]
        fn from(val: u8) -> CtrlMode {
            CtrlMode::from_bits(val)
        }
    }
    impl From<CtrlMode> for u8 {
        #[inline(always)]
        fn from(val: CtrlMode) -> u8 {
            CtrlMode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dtfa {
        #[doc = "No action on fault."]
        None = 0x0,
        #[doc = "Set outputs inactive."]
        Inactive = 0x01,
        #[doc = "Clear outputs."]
        Clear = 0x02,
        #[doc = "Tristate outputs."]
        Tristate = 0x03,
    }
    impl Dtfa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dtfa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dtfa {
        #[inline(always)]
        fn from(val: u8) -> Dtfa {
            Dtfa::from_bits(val)
        }
    }
    impl From<Dtfa> for u8 {
        #[inline(always)]
        fn from(val: Dtfa) -> u8 {
            Dtfa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dtpresc {
        #[doc = "The HFPERCLK is undivided."]
        Div1 = 0x0,
        #[doc = "The HFPERCLK is divided by 2."]
        Div2 = 0x01,
        #[doc = "The HFPERCLK is divided by 4."]
        Div4 = 0x02,
        #[doc = "The HFPERCLK is divided by 8."]
        Div8 = 0x03,
        #[doc = "The HFPERCLK is divided by 16."]
        Div16 = 0x04,
        #[doc = "The HFPERCLK is divided by 32."]
        Div32 = 0x05,
        #[doc = "The HFPERCLK is divided by 64."]
        Div64 = 0x06,
        #[doc = "The HFPERCLK is divided by 128."]
        Div128 = 0x07,
        #[doc = "The HFPERCLK is divided by 256."]
        Div256 = 0x08,
        #[doc = "The HFPERCLK is divided by 512."]
        Div512 = 0x09,
        #[doc = "The HFPERCLK is divided by 1024."]
        Div1024 = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Dtpresc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dtpresc {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dtpresc {
        #[inline(always)]
        fn from(val: u8) -> Dtpresc {
            Dtpresc::from_bits(val)
        }
    }
    impl From<Dtpresc> for u8 {
        #[inline(always)]
        fn from(val: Dtpresc) -> u8 {
            Dtpresc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dtprs0fsel {
        #[doc = "PRS Channel 0 selected as fault source 0."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected as fault source 0."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected as fault source 0."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected as fault source 0."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected as fault source 0."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected as fault source 0."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected as fault source 0."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected as fault source 0."]
        Prsch7 = 0x07,
    }
    impl Dtprs0fsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dtprs0fsel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dtprs0fsel {
        #[inline(always)]
        fn from(val: u8) -> Dtprs0fsel {
            Dtprs0fsel::from_bits(val)
        }
    }
    impl From<Dtprs0fsel> for u8 {
        #[inline(always)]
        fn from(val: Dtprs0fsel) -> u8 {
            Dtprs0fsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dtprs1fsel {
        #[doc = "PRS Channel 0 selected as fault source 1."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected as fault source 1."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected as fault source 1."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected as fault source 1."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected as fault source 1."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected as fault source 1."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected as fault source 1."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected as fault source 1."]
        Prsch7 = 0x07,
    }
    impl Dtprs1fsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dtprs1fsel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dtprs1fsel {
        #[inline(always)]
        fn from(val: u8) -> Dtprs1fsel {
            Dtprs1fsel::from_bits(val)
        }
    }
    impl From<Dtprs1fsel> for u8 {
        #[inline(always)]
        fn from(val: Dtprs1fsel) -> u8 {
            Dtprs1fsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dtprssel {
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
    impl Dtprssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dtprssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dtprssel {
        #[inline(always)]
        fn from(val: u8) -> Dtprssel {
            Dtprssel::from_bits(val)
        }
    }
    impl From<Dtprssel> for u8 {
        #[inline(always)]
        fn from(val: Dtprssel) -> u8 {
            Dtprssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Falla {
        #[doc = "No action."]
        None = 0x0,
        #[doc = "Start counter without reload."]
        Start = 0x01,
        #[doc = "Stop counter without reload."]
        Stop = 0x02,
        #[doc = "Reload and start counter."]
        Reloadstart = 0x03,
    }
    impl Falla {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Falla {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Falla {
        #[inline(always)]
        fn from(val: u8) -> Falla {
            Falla::from_bits(val)
        }
    }
    impl From<Falla> for u8 {
        #[inline(always)]
        fn from(val: Falla) -> u8 {
            Falla::to_bits(val)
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
        #[doc = "Location 2."]
        Loc2 = 0x02,
        #[doc = "Location 3."]
        Loc3 = 0x03,
        #[doc = "Location 4."]
        Loc4 = 0x04,
        #[doc = "Location 5."]
        Loc5 = 0x05,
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
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Lockkey(u16);
    impl Lockkey {
        pub const Unlocked: Self = Self(0x0);
        pub const Locked: Self = Self(0x01);
        #[doc = "Write this key to unlock the registers. Any other value locks them."]
        pub const Unlock: Self = Self(0xce80);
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
                0xce80 => f.write_str("Unlock"),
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
                0xce80 => defmt::write!(f, "Unlock"),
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
    pub enum Presc {
        #[doc = "The HFPERCLK is undivided."]
        Div1 = 0x0,
        #[doc = "The HFPERCLK is divided by 2."]
        Div2 = 0x01,
        #[doc = "The HFPERCLK is divided by 4."]
        Div4 = 0x02,
        #[doc = "The HFPERCLK is divided by 8."]
        Div8 = 0x03,
        #[doc = "The HFPERCLK is divided by 16."]
        Div16 = 0x04,
        #[doc = "The HFPERCLK is divided by 32."]
        Div32 = 0x05,
        #[doc = "The HFPERCLK is divided by 64."]
        Div64 = 0x06,
        #[doc = "The HFPERCLK is divided by 128."]
        Div128 = 0x07,
        #[doc = "The HFPERCLK is divided by 256."]
        Div256 = 0x08,
        #[doc = "The HFPERCLK is divided by 512."]
        Div512 = 0x09,
        #[doc = "The HFPERCLK is divided by 1024."]
        Div1024 = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Presc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Presc {
            unsafe { core::mem::transmute(val & 0x0f) }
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
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Risea {
        #[doc = "No action."]
        None = 0x0,
        #[doc = "Start counter without reload."]
        Start = 0x01,
        #[doc = "Stop counter without reload."]
        Stop = 0x02,
        #[doc = "Reload and start counter."]
        Reloadstart = 0x03,
    }
    impl Risea {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Risea {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Risea {
        #[inline(always)]
        fn from(val: u8) -> Risea {
            Risea::from_bits(val)
        }
    }
    impl From<Risea> for u8 {
        #[inline(always)]
        fn from(val: Risea) -> u8 {
            Risea::to_bits(val)
        }
    }
}
