#[doc = "VCMP peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Vcmp {
    ptr: *mut u8,
}
unsafe impl Send for Vcmp {}
unsafe impl Sync for Vcmp {}
impl Vcmp {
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
    #[doc = "Input Selection Register."]
    #[inline(always)]
    pub const fn inputsel(self) -> crate::common::Reg<regs::Inputsel, crate::common::RW> {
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
}
pub mod regs {
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Voltage Supply Comparator Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage Supply Comparator Enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Inactive Value."]
        #[must_use]
        #[inline(always)]
        pub const fn inactval(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Inactive Value."]
        #[inline(always)]
        pub const fn set_inactval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Hysteresis Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hysten(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Hysteresis Enable."]
        #[inline(always)]
        pub const fn set_hysten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Warm-Up Time."]
        #[must_use]
        #[inline(always)]
        pub const fn warmtime(&self) -> super::vals::Warmtime {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Warmtime::from_bits(val as u8)
        }
        #[doc = "Warm-Up Time."]
        #[inline(always)]
        pub const fn set_warmtime(&mut self, val: super::vals::Warmtime) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "Rising Edge Interrupt Sense."]
        #[must_use]
        #[inline(always)]
        pub const fn irise(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Rising Edge Interrupt Sense."]
        #[inline(always)]
        pub const fn set_irise(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Falling Edge Interrupt Sense."]
        #[must_use]
        #[inline(always)]
        pub const fn ifall(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Falling Edge Interrupt Sense."]
        #[inline(always)]
        pub const fn set_ifall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "VCMP Bias Programming Value."]
        #[must_use]
        #[inline(always)]
        pub const fn biasprog(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x0f;
            val as u8
        }
        #[doc = "VCMP Bias Programming Value."]
        #[inline(always)]
        pub const fn set_biasprog(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 24usize)) | (((val as u32) & 0x0f) << 24usize);
        }
        #[doc = "Half Bias Current."]
        #[must_use]
        #[inline(always)]
        pub const fn halfbias(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Half Bias Current."]
        #[inline(always)]
        pub const fn set_halfbias(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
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
                .field("en", &self.en())
                .field("inactval", &self.inactval())
                .field("hysten", &self.hysten())
                .field("warmtime", &self.warmtime())
                .field("irise", &self.irise())
                .field("ifall", &self.ifall())
                .field("biasprog", &self.biasprog())
                .field("halfbias", &self.halfbias())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ en: {=bool:?}, inactval: {=bool:?}, hysten: {=bool:?}, warmtime: {:?}, irise: {=bool:?}, ifall: {=bool:?}, biasprog: {=u8:?}, halfbias: {=bool:?} }}",
                self.en(),
                self.inactval(),
                self.hysten(),
                self.warmtime(),
                self.irise(),
                self.ifall(),
                self.biasprog(),
                self.halfbias()
            )
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "Edge Trigger Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn edge(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Edge Trigger Interrupt Enable."]
        #[inline(always)]
        pub const fn set_edge(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Warm-up Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn warmup(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Warm-up Interrupt Enable."]
        #[inline(always)]
        pub const fn set_warmup(&mut self, val: bool) {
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
                .field("edge", &self.edge())
                .field("warmup", &self.warmup())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ edge: {=bool:?}, warmup: {=bool:?} }}",
                self.edge(),
                self.warmup()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Edge Triggered Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn edge(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Edge Triggered Interrupt Flag."]
        #[inline(always)]
        pub const fn set_edge(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Warm-up Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn warmup(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Warm-up Interrupt Flag."]
        #[inline(always)]
        pub const fn set_warmup(&mut self, val: bool) {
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
                .field("edge", &self.edge())
                .field("warmup", &self.warmup())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ edge: {=bool:?}, warmup: {=bool:?} }}",
                self.edge(),
                self.warmup()
            )
        }
    }
    #[doc = "Input Selection Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Inputsel(pub u32);
    impl Inputsel {
        #[doc = "Trigger Level."]
        #[must_use]
        #[inline(always)]
        pub const fn triglevel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Trigger Level."]
        #[inline(always)]
        pub const fn set_triglevel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Low Power Reference."]
        #[must_use]
        #[inline(always)]
        pub const fn lpref(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Low Power Reference."]
        #[inline(always)]
        pub const fn set_lpref(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Inputsel {
        #[inline(always)]
        fn default() -> Inputsel {
            Inputsel(0)
        }
    }
    impl core::fmt::Debug for Inputsel {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Inputsel")
                .field("triglevel", &self.triglevel())
                .field("lpref", &self.lpref())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Inputsel {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Inputsel {{ triglevel: {=u8:?}, lpref: {=bool:?} }}",
                self.triglevel(),
                self.lpref()
            )
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Voltage Supply Comparator Active."]
        #[must_use]
        #[inline(always)]
        pub const fn vcmpact(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage Supply Comparator Active."]
        #[inline(always)]
        pub const fn set_vcmpact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Voltage Supply Comparator Output."]
        #[must_use]
        #[inline(always)]
        pub const fn vcmpout(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage Supply Comparator Output."]
        #[inline(always)]
        pub const fn set_vcmpout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("vcmpact", &self.vcmpact())
                .field("vcmpout", &self.vcmpout())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ vcmpact: {=bool:?}, vcmpout: {=bool:?} }}",
                self.vcmpact(),
                self.vcmpout()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Warmtime {
        #[doc = "4 HFPERCLK cycles."]
        _4cycles = 0x0,
        #[doc = "8 HFPERCLK cycles."]
        _8cycles = 0x01,
        #[doc = "16 HFPERCLK cycles."]
        _16cycles = 0x02,
        #[doc = "32 HFPERCLK cycles."]
        _32cycles = 0x03,
        #[doc = "64 HFPERCLK cycles."]
        _64cycles = 0x04,
        #[doc = "128 HFPERCLK cycles."]
        _128cycles = 0x05,
        #[doc = "256 HFPERCLK cycles."]
        _256cycles = 0x06,
        #[doc = "512 HFPERCLK cycles."]
        _512cycles = 0x07,
    }
    impl Warmtime {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Warmtime {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Warmtime {
        #[inline(always)]
        fn from(val: u8) -> Warmtime {
            Warmtime::from_bits(val)
        }
    }
    impl From<Warmtime> for u8 {
        #[inline(always)]
        fn from(val: Warmtime) -> u8 {
            Warmtime::to_bits(val)
        }
    }
}
