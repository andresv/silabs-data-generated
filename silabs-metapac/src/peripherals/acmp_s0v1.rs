#[doc = "ACMP peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Acmp {
    ptr: *mut u8,
}
unsafe impl Send for Acmp {}
unsafe impl Sync for Acmp {}
impl Acmp {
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
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
}
pub mod regs {
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Analog Comparator Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Analog Comparator Enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Input Mux Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn muxen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Input Mux Enable."]
        #[inline(always)]
        pub const fn set_muxen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
        #[doc = "Comparator GPIO Output Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn gpioinv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Comparator GPIO Output Invert."]
        #[inline(always)]
        pub const fn set_gpioinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Hysteresis Select."]
        #[must_use]
        #[inline(always)]
        pub const fn hystsel(&self) -> super::vals::Hystsel {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Hystsel::from_bits(val as u8)
        }
        #[doc = "Hysteresis Select."]
        #[inline(always)]
        pub const fn set_hystsel(&mut self, val: super::vals::Hystsel) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Warm-up Time."]
        #[must_use]
        #[inline(always)]
        pub const fn warmtime(&self) -> super::vals::Warmtime {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Warmtime::from_bits(val as u8)
        }
        #[doc = "Warm-up Time."]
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
        #[doc = "Bias Configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn biasprog(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x0f;
            val as u8
        }
        #[doc = "Bias Configuration."]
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
        #[doc = "Full Bias Current."]
        #[must_use]
        #[inline(always)]
        pub const fn fullbias(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Full Bias Current."]
        #[inline(always)]
        pub const fn set_fullbias(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("muxen", &self.muxen())
                .field("inactval", &self.inactval())
                .field("gpioinv", &self.gpioinv())
                .field("hystsel", &self.hystsel())
                .field("warmtime", &self.warmtime())
                .field("irise", &self.irise())
                .field("ifall", &self.ifall())
                .field("biasprog", &self.biasprog())
                .field("halfbias", &self.halfbias())
                .field("fullbias", &self.fullbias())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ en: {=bool:?}, muxen: {=bool:?}, inactval: {=bool:?}, gpioinv: {=bool:?}, hystsel: {:?}, warmtime: {:?}, irise: {=bool:?}, ifall: {=bool:?}, biasprog: {=u8:?}, halfbias: {=bool:?}, fullbias: {=bool:?} }}",
                self.en(),
                self.muxen(),
                self.inactval(),
                self.gpioinv(),
                self.hystsel(),
                self.warmtime(),
                self.irise(),
                self.ifall(),
                self.biasprog(),
                self.halfbias(),
                self.fullbias()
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
        #[doc = "Positive Input Select."]
        #[must_use]
        #[inline(always)]
        pub const fn possel(&self) -> super::vals::Possel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Possel::from_bits(val as u8)
        }
        #[doc = "Positive Input Select."]
        #[inline(always)]
        pub const fn set_possel(&mut self, val: super::vals::Possel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Negative Input Select."]
        #[must_use]
        #[inline(always)]
        pub const fn negsel(&self) -> super::vals::Negsel {
            let val = (self.0 >> 4usize) & 0x0f;
            super::vals::Negsel::from_bits(val as u8)
        }
        #[doc = "Negative Input Select."]
        #[inline(always)]
        pub const fn set_negsel(&mut self, val: super::vals::Negsel) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val.to_bits() as u32) & 0x0f) << 4usize);
        }
        #[doc = "VDD Reference Level."]
        #[must_use]
        #[inline(always)]
        pub const fn vddlevel(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "VDD Reference Level."]
        #[inline(always)]
        pub const fn set_vddlevel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Low Power Reference Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn lpref(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Low Power Reference Mode."]
        #[inline(always)]
        pub const fn set_lpref(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Capacitive Sense Mode Internal Resistor Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn csresen(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Capacitive Sense Mode Internal Resistor Enable."]
        #[inline(always)]
        pub const fn set_csresen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Capacitive Sense Mode Internal Resistor Select."]
        #[must_use]
        #[inline(always)]
        pub const fn csressel(&self) -> super::vals::Csressel {
            let val = (self.0 >> 28usize) & 0x03;
            super::vals::Csressel::from_bits(val as u8)
        }
        #[doc = "Capacitive Sense Mode Internal Resistor Select."]
        #[inline(always)]
        pub const fn set_csressel(&mut self, val: super::vals::Csressel) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val.to_bits() as u32) & 0x03) << 28usize);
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
                .field("possel", &self.possel())
                .field("negsel", &self.negsel())
                .field("vddlevel", &self.vddlevel())
                .field("lpref", &self.lpref())
                .field("csresen", &self.csresen())
                .field("csressel", &self.csressel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Inputsel {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Inputsel {{ possel: {:?}, negsel: {:?}, vddlevel: {=u8:?}, lpref: {=bool:?}, csresen: {=bool:?}, csressel: {:?} }}",
                self.possel(),
                self.negsel(),
                self.vddlevel(),
                self.lpref(),
                self.csresen(),
                self.csressel()
            )
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "ACMP Output Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn acmppen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "ACMP Output Pin Enable."]
        #[inline(always)]
        pub const fn set_acmppen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
                .field("acmppen", &self.acmppen())
                .field("location", &self.location())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ acmppen: {=bool:?}, location: {:?} }}",
                self.acmppen(),
                self.location()
            )
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Analog Comparator Active."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpact(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Analog Comparator Active."]
        #[inline(always)]
        pub const fn set_acmpact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Analog Comparator Output."]
        #[must_use]
        #[inline(always)]
        pub const fn acmpout(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Analog Comparator Output."]
        #[inline(always)]
        pub const fn set_acmpout(&mut self, val: bool) {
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
                .field("acmpact", &self.acmpact())
                .field("acmpout", &self.acmpout())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ acmpact: {=bool:?}, acmpout: {=bool:?} }}",
                self.acmpact(),
                self.acmpout()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Csressel {
        #[doc = "Internal capacitive sense resistor value 0."]
        Res0 = 0x0,
        #[doc = "Internal capacitive sense resistor value 1."]
        Res1 = 0x01,
        #[doc = "Internal capacitive sense resistor value 2."]
        Res2 = 0x02,
        #[doc = "Internal capacitive sense resistor value 3."]
        Res3 = 0x03,
    }
    impl Csressel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Csressel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Csressel {
        #[inline(always)]
        fn from(val: u8) -> Csressel {
            Csressel::from_bits(val)
        }
    }
    impl From<Csressel> for u8 {
        #[inline(always)]
        fn from(val: Csressel) -> u8 {
            Csressel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hystsel {
        #[doc = "No hysteresis."]
        Hyst0 = 0x0,
        #[doc = "~15 mV hysteresis."]
        Hyst1 = 0x01,
        #[doc = "~22 mV hysteresis."]
        Hyst2 = 0x02,
        #[doc = "~29 mV hysteresis."]
        Hyst3 = 0x03,
        #[doc = "~36 mV hysteresis."]
        Hyst4 = 0x04,
        #[doc = "~43 mV hysteresis."]
        Hyst5 = 0x05,
        #[doc = "~50 mV hysteresis."]
        Hyst6 = 0x06,
        #[doc = "~57 mV hysteresis."]
        Hyst7 = 0x07,
    }
    impl Hystsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hystsel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hystsel {
        #[inline(always)]
        fn from(val: u8) -> Hystsel {
            Hystsel::from_bits(val)
        }
    }
    impl From<Hystsel> for u8 {
        #[inline(always)]
        fn from(val: Hystsel) -> u8 {
            Hystsel::to_bits(val)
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
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Negsel {
        #[doc = "Channel 0 as negative input."]
        Ch0 = 0x0,
        #[doc = "Channel 1 as negative input."]
        Ch1 = 0x01,
        #[doc = "Channel 2 as negative input."]
        Ch2 = 0x02,
        #[doc = "Channel 3 as negative input."]
        Ch3 = 0x03,
        #[doc = "Channel 4 as negative input."]
        Ch4 = 0x04,
        #[doc = "Channel 5 as negative input."]
        Ch5 = 0x05,
        #[doc = "Channel 6 as negative input."]
        Ch6 = 0x06,
        #[doc = "Channel 7 as negative input."]
        Ch7 = 0x07,
        #[doc = "1.25 V as negative input."]
        _1v25 = 0x08,
        #[doc = "2.5 V as negative input."]
        _2v5 = 0x09,
        #[doc = "Scaled VDD as negative input."]
        Vdd = 0x0a,
        #[doc = "Capacitive sense mode."]
        Capsense = 0x0b,
        #[doc = "DAC0 channel 0."]
        Dac0ch0 = 0x0c,
        #[doc = "DAC0 channel 1."]
        Dac0ch1 = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Negsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Negsel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Negsel {
        #[inline(always)]
        fn from(val: u8) -> Negsel {
            Negsel::from_bits(val)
        }
    }
    impl From<Negsel> for u8 {
        #[inline(always)]
        fn from(val: Negsel) -> u8 {
            Negsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Possel {
        #[doc = "Channel 0 as positive input."]
        Ch0 = 0x0,
        #[doc = "Channel 1 as positive input."]
        Ch1 = 0x01,
        #[doc = "Channel 2 as positive input."]
        Ch2 = 0x02,
        #[doc = "Channel 3 as positive input."]
        Ch3 = 0x03,
        #[doc = "Channel 4 as positive input."]
        Ch4 = 0x04,
        #[doc = "Channel 5 as positive input."]
        Ch5 = 0x05,
        #[doc = "Channel 6 as positive input."]
        Ch6 = 0x06,
        #[doc = "Channel 7 as positive input."]
        Ch7 = 0x07,
    }
    impl Possel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Possel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Possel {
        #[inline(always)]
        fn from(val: u8) -> Possel {
            Possel::from_bits(val)
        }
    }
    impl From<Possel> for u8 {
        #[inline(always)]
        fn from(val: Possel) -> u8 {
            Possel::to_bits(val)
        }
    }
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
