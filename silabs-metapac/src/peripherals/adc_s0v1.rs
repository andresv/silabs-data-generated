#[doc = "ADC peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adc {
    ptr: *mut u8,
}
unsafe impl Send for Adc {}
unsafe impl Sync for Adc {}
impl Adc {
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
    #[doc = "Single Sample Control Register."]
    #[inline(always)]
    pub const fn singlectrl(self) -> crate::common::Reg<regs::Singlectrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Scan Control Register."]
    #[inline(always)]
    pub const fn scanctrl(self) -> crate::common::Reg<regs::Scanctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Single Conversion Result Data."]
    #[inline(always)]
    pub const fn singledata(self) -> crate::common::Reg<regs::Singledata, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Scan Conversion Result Data."]
    #[inline(always)]
    pub const fn scandata(self) -> crate::common::Reg<regs::Scandata, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Single Conversion Result Data Peek Register."]
    #[inline(always)]
    pub const fn singledatap(self) -> crate::common::Reg<regs::Singledatap, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Scan Sequence Result Data Peek Register."]
    #[inline(always)]
    pub const fn scandatap(self) -> crate::common::Reg<regs::Scandatap, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Calibration Register."]
    #[inline(always)]
    pub const fn cal(self) -> crate::common::Reg<regs::Cal, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Bias Programming Register."]
    #[inline(always)]
    pub const fn biasprog(self) -> crate::common::Reg<regs::Biasprog, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
}
pub mod regs {
    #[doc = "Bias Programming Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Biasprog(pub u32);
    impl Biasprog {
        #[doc = "Bias Programming Value."]
        #[must_use]
        #[inline(always)]
        pub const fn biasprog(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Bias Programming Value."]
        #[inline(always)]
        pub const fn set_biasprog(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Half Bias Current."]
        #[must_use]
        #[inline(always)]
        pub const fn halfbias(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Half Bias Current."]
        #[inline(always)]
        pub const fn set_halfbias(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Comparator Bias Value."]
        #[must_use]
        #[inline(always)]
        pub const fn compbias(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Comparator Bias Value."]
        #[inline(always)]
        pub const fn set_compbias(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
    }
    impl Default for Biasprog {
        #[inline(always)]
        fn default() -> Biasprog {
            Biasprog(0)
        }
    }
    impl core::fmt::Debug for Biasprog {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Biasprog")
                .field("biasprog", &self.biasprog())
                .field("halfbias", &self.halfbias())
                .field("compbias", &self.compbias())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Biasprog {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Biasprog {{ biasprog: {=u8:?}, halfbias: {=bool:?}, compbias: {=u8:?} }}",
                self.biasprog(),
                self.halfbias(),
                self.compbias()
            )
        }
    }
    #[doc = "Calibration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cal(pub u32);
    impl Cal {
        #[doc = "Single Mode Offset Calibration Value."]
        #[must_use]
        #[inline(always)]
        pub const fn singleoffset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Single Mode Offset Calibration Value."]
        #[inline(always)]
        pub const fn set_singleoffset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "Single Mode Gain Calibration Value."]
        #[must_use]
        #[inline(always)]
        pub const fn singlegain(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x7f;
            val as u8
        }
        #[doc = "Single Mode Gain Calibration Value."]
        #[inline(always)]
        pub const fn set_singlegain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
        }
        #[doc = "Scan Mode Offset Calibration Value."]
        #[must_use]
        #[inline(always)]
        pub const fn scanoffset(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x7f;
            val as u8
        }
        #[doc = "Scan Mode Offset Calibration Value."]
        #[inline(always)]
        pub const fn set_scanoffset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 16usize)) | (((val as u32) & 0x7f) << 16usize);
        }
        #[doc = "Scan Mode Gain Calibration Value."]
        #[must_use]
        #[inline(always)]
        pub const fn scangain(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x7f;
            val as u8
        }
        #[doc = "Scan Mode Gain Calibration Value."]
        #[inline(always)]
        pub const fn set_scangain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 24usize)) | (((val as u32) & 0x7f) << 24usize);
        }
    }
    impl Default for Cal {
        #[inline(always)]
        fn default() -> Cal {
            Cal(0)
        }
    }
    impl core::fmt::Debug for Cal {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cal")
                .field("singleoffset", &self.singleoffset())
                .field("singlegain", &self.singlegain())
                .field("scanoffset", &self.scanoffset())
                .field("scangain", &self.scangain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cal {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cal {{ singleoffset: {=u8:?}, singlegain: {=u8:?}, scanoffset: {=u8:?}, scangain: {=u8:?} }}",
                self.singleoffset(),
                self.singlegain(),
                self.scanoffset(),
                self.scangain()
            )
        }
    }
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Single Conversion Start."]
        #[must_use]
        #[inline(always)]
        pub const fn singlestart(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Single Conversion Start."]
        #[inline(always)]
        pub const fn set_singlestart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Single Conversion Stop."]
        #[must_use]
        #[inline(always)]
        pub const fn singlestop(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Single Conversion Stop."]
        #[inline(always)]
        pub const fn set_singlestop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Scan Sequence Start."]
        #[must_use]
        #[inline(always)]
        pub const fn scanstart(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Sequence Start."]
        #[inline(always)]
        pub const fn set_scanstart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Scan Sequence Stop."]
        #[must_use]
        #[inline(always)]
        pub const fn scanstop(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Sequence Stop."]
        #[inline(always)]
        pub const fn set_scanstop(&mut self, val: bool) {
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
                .field("singlestart", &self.singlestart())
                .field("singlestop", &self.singlestop())
                .field("scanstart", &self.scanstart())
                .field("scanstop", &self.scanstop())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ singlestart: {=bool:?}, singlestop: {=bool:?}, scanstart: {=bool:?}, scanstop: {=bool:?} }}",
                self.singlestart(),
                self.singlestop(),
                self.scanstart(),
                self.scanstop()
            )
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Warm-up Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn warmupmode(&self) -> super::vals::Warmupmode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Warmupmode::from_bits(val as u8)
        }
        #[doc = "Warm-up Mode."]
        #[inline(always)]
        pub const fn set_warmupmode(&mut self, val: super::vals::Warmupmode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Conversion Tailgating."]
        #[must_use]
        #[inline(always)]
        pub const fn tailgate(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Conversion Tailgating."]
        #[inline(always)]
        pub const fn set_tailgate(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Low Pass Filter Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn lpfmode(&self) -> super::vals::Lpfmode {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Lpfmode::from_bits(val as u8)
        }
        #[doc = "Low Pass Filter Mode."]
        #[inline(always)]
        pub const fn set_lpfmode(&mut self, val: super::vals::Lpfmode) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Prescaler Setting."]
        #[must_use]
        #[inline(always)]
        pub const fn presc(&self) -> super::vals::Presc {
            let val = (self.0 >> 8usize) & 0x7f;
            super::vals::Presc::from_bits(val as u8)
        }
        #[doc = "Prescaler Setting."]
        #[inline(always)]
        pub const fn set_presc(&mut self, val: super::vals::Presc) {
            self.0 = (self.0 & !(0x7f << 8usize)) | (((val.to_bits() as u32) & 0x7f) << 8usize);
        }
        #[doc = "Time Base."]
        #[must_use]
        #[inline(always)]
        pub const fn timebase(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x1f;
            val as u8
        }
        #[doc = "Time Base."]
        #[inline(always)]
        pub const fn set_timebase(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
        }
        #[doc = "Oversample Rate Select."]
        #[must_use]
        #[inline(always)]
        pub const fn ovsrsel(&self) -> super::vals::Ovsrsel {
            let val = (self.0 >> 24usize) & 0x0f;
            super::vals::Ovsrsel::from_bits(val as u8)
        }
        #[doc = "Oversample Rate Select."]
        #[inline(always)]
        pub const fn set_ovsrsel(&mut self, val: super::vals::Ovsrsel) {
            self.0 = (self.0 & !(0x0f << 24usize)) | (((val.to_bits() as u32) & 0x0f) << 24usize);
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
                .field("warmupmode", &self.warmupmode())
                .field("tailgate", &self.tailgate())
                .field("lpfmode", &self.lpfmode())
                .field("presc", &self.presc())
                .field("timebase", &self.timebase())
                .field("ovsrsel", &self.ovsrsel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ warmupmode: {:?}, tailgate: {=bool:?}, lpfmode: {:?}, presc: {:?}, timebase: {=u8:?}, ovsrsel: {:?} }}",
                self.warmupmode(),
                self.tailgate(),
                self.lpfmode(),
                self.presc(),
                self.timebase(),
                self.ovsrsel()
            )
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "Single Conversion Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn single(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Single Conversion Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_single(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Scan Conversion Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn scan(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Conversion Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_scan(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Single Result Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn singleof(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Single Result Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_singleof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Scan Result Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn scanof(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Result Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_scanof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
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
                .field("single", &self.single())
                .field("scan", &self.scan())
                .field("singleof", &self.singleof())
                .field("scanof", &self.scanof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ single: {=bool:?}, scan: {=bool:?}, singleof: {=bool:?}, scanof: {=bool:?} }}",
                self.single(),
                self.scan(),
                self.singleof(),
                self.scanof()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Single Conversion Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn single(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Single Conversion Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_single(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Scan Conversion Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn scan(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Conversion Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_scan(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Single Result Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn singleof(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Single Result Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_singleof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Scan Result Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn scanof(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Result Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_scanof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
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
                .field("single", &self.single())
                .field("scan", &self.scan())
                .field("singleof", &self.singleof())
                .field("scanof", &self.scanof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ single: {=bool:?}, scan: {=bool:?}, singleof: {=bool:?}, scanof: {=bool:?} }}",
                self.single(),
                self.scan(),
                self.singleof(),
                self.scanof()
            )
        }
    }
    #[doc = "Scan Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Scanctrl(pub u32);
    impl Scanctrl {
        #[doc = "Scan Sequence Repetitive Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn rep(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Sequence Repetitive Mode."]
        #[inline(always)]
        pub const fn set_rep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Scan Sequence Differential Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn diff(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Sequence Differential Mode."]
        #[inline(always)]
        pub const fn set_diff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Scan Sequence Result Adjustment."]
        #[must_use]
        #[inline(always)]
        pub const fn adj(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Sequence Result Adjustment."]
        #[inline(always)]
        pub const fn set_adj(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Scan Sequence Resolution Select."]
        #[must_use]
        #[inline(always)]
        pub const fn res(&self) -> super::vals::ScanctrlRes {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::ScanctrlRes::from_bits(val as u8)
        }
        #[doc = "Scan Sequence Resolution Select."]
        #[inline(always)]
        pub const fn set_res(&mut self, val: super::vals::ScanctrlRes) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Scan Sequence Input Mask."]
        #[must_use]
        #[inline(always)]
        pub const fn inputmask(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Scan Sequence Input Mask."]
        #[inline(always)]
        pub const fn set_inputmask(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Scan Sequence Reference Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn ref_(&self) -> super::vals::ScanctrlRef {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::ScanctrlRef::from_bits(val as u8)
        }
        #[doc = "Scan Sequence Reference Selection."]
        #[inline(always)]
        pub const fn set_ref_(&mut self, val: super::vals::ScanctrlRef) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "Scan Sample Acquisition Time."]
        #[must_use]
        #[inline(always)]
        pub const fn at(&self) -> super::vals::ScanctrlAt {
            let val = (self.0 >> 20usize) & 0x0f;
            super::vals::ScanctrlAt::from_bits(val as u8)
        }
        #[doc = "Scan Sample Acquisition Time."]
        #[inline(always)]
        pub const fn set_at(&mut self, val: super::vals::ScanctrlAt) {
            self.0 = (self.0 & !(0x0f << 20usize)) | (((val.to_bits() as u32) & 0x0f) << 20usize);
        }
        #[doc = "Scan Sequence PRS Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prsen(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Sequence PRS Trigger Enable."]
        #[inline(always)]
        pub const fn set_prsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Scan Sequence PRS Trigger Select."]
        #[must_use]
        #[inline(always)]
        pub const fn prssel(&self) -> super::vals::ScanctrlPrssel {
            let val = (self.0 >> 28usize) & 0x0f;
            super::vals::ScanctrlPrssel::from_bits(val as u8)
        }
        #[doc = "Scan Sequence PRS Trigger Select."]
        #[inline(always)]
        pub const fn set_prssel(&mut self, val: super::vals::ScanctrlPrssel) {
            self.0 = (self.0 & !(0x0f << 28usize)) | (((val.to_bits() as u32) & 0x0f) << 28usize);
        }
    }
    impl Default for Scanctrl {
        #[inline(always)]
        fn default() -> Scanctrl {
            Scanctrl(0)
        }
    }
    impl core::fmt::Debug for Scanctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Scanctrl")
                .field("rep", &self.rep())
                .field("diff", &self.diff())
                .field("adj", &self.adj())
                .field("res", &self.res())
                .field("inputmask", &self.inputmask())
                .field("ref_", &self.ref_())
                .field("at", &self.at())
                .field("prsen", &self.prsen())
                .field("prssel", &self.prssel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Scanctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Scanctrl {{ rep: {=bool:?}, diff: {=bool:?}, adj: {=bool:?}, res: {:?}, inputmask: {=u8:?}, ref_: {:?}, at: {:?}, prsen: {=bool:?}, prssel: {:?} }}",
                self.rep(),
                self.diff(),
                self.adj(),
                self.res(),
                self.inputmask(),
                self.ref_(),
                self.at(),
                self.prsen(),
                self.prssel()
            )
        }
    }
    #[doc = "Scan Conversion Result Data."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Scandata(pub u32);
    impl Scandata {
        #[doc = "Scan Conversion Result Data."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Scan Conversion Result Data."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Scandata {
        #[inline(always)]
        fn default() -> Scandata {
            Scandata(0)
        }
    }
    impl core::fmt::Debug for Scandata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Scandata").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Scandata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Scandata {{ data: {=u32:?} }}", self.data())
        }
    }
    #[doc = "Scan Sequence Result Data Peek Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Scandatap(pub u32);
    impl Scandatap {
        #[doc = "Scan Conversion Result Data Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn datap(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Scan Conversion Result Data Peek."]
        #[inline(always)]
        pub const fn set_datap(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Scandatap {
        #[inline(always)]
        fn default() -> Scandatap {
            Scandatap(0)
        }
    }
    impl core::fmt::Debug for Scandatap {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Scandatap").field("datap", &self.datap()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Scandatap {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Scandatap {{ datap: {=u32:?} }}", self.datap())
        }
    }
    #[doc = "Single Sample Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Singlectrl(pub u32);
    impl Singlectrl {
        #[doc = "Single Sample Repetitive Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn rep(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Single Sample Repetitive Mode."]
        #[inline(always)]
        pub const fn set_rep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Single Sample Differential Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn diff(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Single Sample Differential Mode."]
        #[inline(always)]
        pub const fn set_diff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Single Sample Result Adjustment."]
        #[must_use]
        #[inline(always)]
        pub const fn adj(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Single Sample Result Adjustment."]
        #[inline(always)]
        pub const fn set_adj(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Single Sample Resolution Select."]
        #[must_use]
        #[inline(always)]
        pub const fn res(&self) -> super::vals::SinglectrlRes {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::SinglectrlRes::from_bits(val as u8)
        }
        #[doc = "Single Sample Resolution Select."]
        #[inline(always)]
        pub const fn set_res(&mut self, val: super::vals::SinglectrlRes) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Single Sample Input Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn inputsel(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Single Sample Input Selection."]
        #[inline(always)]
        pub const fn set_inputsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Single Sample Reference Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn ref_(&self) -> super::vals::SinglectrlRef {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::SinglectrlRef::from_bits(val as u8)
        }
        #[doc = "Single Sample Reference Selection."]
        #[inline(always)]
        pub const fn set_ref_(&mut self, val: super::vals::SinglectrlRef) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "Single Sample Acquisition Time."]
        #[must_use]
        #[inline(always)]
        pub const fn at(&self) -> super::vals::SinglectrlAt {
            let val = (self.0 >> 20usize) & 0x0f;
            super::vals::SinglectrlAt::from_bits(val as u8)
        }
        #[doc = "Single Sample Acquisition Time."]
        #[inline(always)]
        pub const fn set_at(&mut self, val: super::vals::SinglectrlAt) {
            self.0 = (self.0 & !(0x0f << 20usize)) | (((val.to_bits() as u32) & 0x0f) << 20usize);
        }
        #[doc = "Single Sample PRS Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prsen(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Single Sample PRS Trigger Enable."]
        #[inline(always)]
        pub const fn set_prsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Single Sample PRS Trigger Select."]
        #[must_use]
        #[inline(always)]
        pub const fn prssel(&self) -> super::vals::SinglectrlPrssel {
            let val = (self.0 >> 28usize) & 0x0f;
            super::vals::SinglectrlPrssel::from_bits(val as u8)
        }
        #[doc = "Single Sample PRS Trigger Select."]
        #[inline(always)]
        pub const fn set_prssel(&mut self, val: super::vals::SinglectrlPrssel) {
            self.0 = (self.0 & !(0x0f << 28usize)) | (((val.to_bits() as u32) & 0x0f) << 28usize);
        }
    }
    impl Default for Singlectrl {
        #[inline(always)]
        fn default() -> Singlectrl {
            Singlectrl(0)
        }
    }
    impl core::fmt::Debug for Singlectrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Singlectrl")
                .field("rep", &self.rep())
                .field("diff", &self.diff())
                .field("adj", &self.adj())
                .field("res", &self.res())
                .field("inputsel", &self.inputsel())
                .field("ref_", &self.ref_())
                .field("at", &self.at())
                .field("prsen", &self.prsen())
                .field("prssel", &self.prssel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Singlectrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Singlectrl {{ rep: {=bool:?}, diff: {=bool:?}, adj: {=bool:?}, res: {:?}, inputsel: {=u8:?}, ref_: {:?}, at: {:?}, prsen: {=bool:?}, prssel: {:?} }}",
                self.rep(),
                self.diff(),
                self.adj(),
                self.res(),
                self.inputsel(),
                self.ref_(),
                self.at(),
                self.prsen(),
                self.prssel()
            )
        }
    }
    #[doc = "Single Conversion Result Data."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Singledata(pub u32);
    impl Singledata {
        #[doc = "Single Conversion Result Data."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Single Conversion Result Data."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Singledata {
        #[inline(always)]
        fn default() -> Singledata {
            Singledata(0)
        }
    }
    impl core::fmt::Debug for Singledata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Singledata").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Singledata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Singledata {{ data: {=u32:?} }}", self.data())
        }
    }
    #[doc = "Single Conversion Result Data Peek Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Singledatap(pub u32);
    impl Singledatap {
        #[doc = "Single Conversion Result Data Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn datap(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Single Conversion Result Data Peek."]
        #[inline(always)]
        pub const fn set_datap(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Singledatap {
        #[inline(always)]
        fn default() -> Singledatap {
            Singledatap(0)
        }
    }
    impl core::fmt::Debug for Singledatap {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Singledatap").field("datap", &self.datap()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Singledatap {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Singledatap {{ datap: {=u32:?} }}", self.datap())
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Single Conversion Active."]
        #[must_use]
        #[inline(always)]
        pub const fn singleact(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Single Conversion Active."]
        #[inline(always)]
        pub const fn set_singleact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Scan Conversion Active."]
        #[must_use]
        #[inline(always)]
        pub const fn scanact(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Conversion Active."]
        #[inline(always)]
        pub const fn set_scanact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Single Reference Warmed Up."]
        #[must_use]
        #[inline(always)]
        pub const fn singlerefwarm(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Single Reference Warmed Up."]
        #[inline(always)]
        pub const fn set_singlerefwarm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Scan Reference Warmed Up."]
        #[must_use]
        #[inline(always)]
        pub const fn scanrefwarm(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Reference Warmed Up."]
        #[inline(always)]
        pub const fn set_scanrefwarm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "ADC Warmed Up."]
        #[must_use]
        #[inline(always)]
        pub const fn warm(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "ADC Warmed Up."]
        #[inline(always)]
        pub const fn set_warm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Single Sample Data Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn singledv(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Single Sample Data Valid."]
        #[inline(always)]
        pub const fn set_singledv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Scan Data Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn scandv(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Scan Data Valid."]
        #[inline(always)]
        pub const fn set_scandv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Scan Data Source."]
        #[must_use]
        #[inline(always)]
        pub const fn scandatasrc(&self) -> super::vals::Scandatasrc {
            let val = (self.0 >> 24usize) & 0x07;
            super::vals::Scandatasrc::from_bits(val as u8)
        }
        #[doc = "Scan Data Source."]
        #[inline(always)]
        pub const fn set_scandatasrc(&mut self, val: super::vals::Scandatasrc) {
            self.0 = (self.0 & !(0x07 << 24usize)) | (((val.to_bits() as u32) & 0x07) << 24usize);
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
                .field("singleact", &self.singleact())
                .field("scanact", &self.scanact())
                .field("singlerefwarm", &self.singlerefwarm())
                .field("scanrefwarm", &self.scanrefwarm())
                .field("warm", &self.warm())
                .field("singledv", &self.singledv())
                .field("scandv", &self.scandv())
                .field("scandatasrc", &self.scandatasrc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ singleact: {=bool:?}, scanact: {=bool:?}, singlerefwarm: {=bool:?}, scanrefwarm: {=bool:?}, warm: {=bool:?}, singledv: {=bool:?}, scandv: {=bool:?}, scandatasrc: {:?} }}",
                self.singleact(),
                self.scanact(),
                self.singlerefwarm(),
                self.scanrefwarm(),
                self.warm(),
                self.singledv(),
                self.scandv(),
                self.scandatasrc()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lpfmode {
        #[doc = "No filter or decoupling capacitor."]
        Bypass = 0x0,
        #[doc = "On chip decoupling capacitor selected."]
        Decap = 0x01,
        #[doc = "On chip RC filter selected."]
        Rcfilt = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Lpfmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lpfmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lpfmode {
        #[inline(always)]
        fn from(val: u8) -> Lpfmode {
            Lpfmode::from_bits(val)
        }
    }
    impl From<Lpfmode> for u8 {
        #[inline(always)]
        fn from(val: Lpfmode) -> u8 {
            Lpfmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ovsrsel {
        #[doc = "2 samples for each conversion result."]
        X2 = 0x0,
        #[doc = "4 samples for each conversion result."]
        X4 = 0x01,
        #[doc = "8 samples for each conversion result."]
        X8 = 0x02,
        #[doc = "16 samples for each conversion result."]
        X16 = 0x03,
        #[doc = "32 samples for each conversion result."]
        X32 = 0x04,
        #[doc = "64 samples for each conversion result."]
        X64 = 0x05,
        #[doc = "128 samples for each conversion result."]
        X128 = 0x06,
        #[doc = "256 samples for each conversion result."]
        X256 = 0x07,
        #[doc = "512 samples for each conversion result."]
        X512 = 0x08,
        #[doc = "1024 samples for each conversion result."]
        X1024 = 0x09,
        #[doc = "2048 samples for each conversion result."]
        X2048 = 0x0a,
        #[doc = "4096 samples for each conversion result."]
        X4096 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Ovsrsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ovsrsel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ovsrsel {
        #[inline(always)]
        fn from(val: u8) -> Ovsrsel {
            Ovsrsel::from_bits(val)
        }
    }
    impl From<Ovsrsel> for u8 {
        #[inline(always)]
        fn from(val: Ovsrsel) -> u8 {
            Ovsrsel::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Presc(u8);
    impl Presc {
        pub const Nodivision: Self = Self(0x0);
    }
    impl Presc {
        pub const fn from_bits(val: u8) -> Presc {
            Self(val & 0x7f)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    impl core::fmt::Debug for Presc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x0 => f.write_str("Nodivision"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Presc {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x0 => defmt::write!(f, "Nodivision"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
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
    pub enum ScanctrlAt {
        #[doc = "1 ADC_CLK cycle acquisition time for scan samples."]
        _1cycle = 0x0,
        #[doc = "2 ADC_CLK cycles acquisition time for scan samples."]
        _2cycles = 0x01,
        #[doc = "4 ADC_CLK cycles acquisition time for scan samples."]
        _4cycles = 0x02,
        #[doc = "8 ADC_CLK cycles acquisition time for scan samples."]
        _8cycles = 0x03,
        #[doc = "16 ADC_CLK cycles acquisition time for scan samples."]
        _16cycles = 0x04,
        #[doc = "32 ADC_CLK cycles acquisition time for scan samples."]
        _32cycles = 0x05,
        #[doc = "64 ADC_CLK cycles acquisition time for scan samples."]
        _64cycles = 0x06,
        #[doc = "128 ADC_CLK cycles acquisition time for scan samples."]
        _128cycles = 0x07,
        #[doc = "256 ADC_CLK cycles acquisition time for scan samples."]
        _256cycles = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl ScanctrlAt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> ScanctrlAt {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for ScanctrlAt {
        #[inline(always)]
        fn from(val: u8) -> ScanctrlAt {
            ScanctrlAt::from_bits(val)
        }
    }
    impl From<ScanctrlAt> for u8 {
        #[inline(always)]
        fn from(val: ScanctrlAt) -> u8 {
            ScanctrlAt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum ScanctrlPrssel {
        #[doc = "PRS ch 0 triggers scan sequence."]
        Prsch0 = 0x0,
        #[doc = "PRS ch 1 triggers scan sequence."]
        Prsch1 = 0x01,
        #[doc = "PRS ch 2 triggers scan sequence."]
        Prsch2 = 0x02,
        #[doc = "PRS ch 3 triggers scan sequence."]
        Prsch3 = 0x03,
        #[doc = "PRS ch 4 triggers scan sequence."]
        Prsch4 = 0x04,
        #[doc = "PRS ch 5 triggers scan sequence."]
        Prsch5 = 0x05,
        #[doc = "PRS ch 6 triggers scan sequence."]
        Prsch6 = 0x06,
        #[doc = "PRS ch 7 triggers scan sequence."]
        Prsch7 = 0x07,
        #[doc = "PRS ch 8 triggers scan sequence."]
        Prsch8 = 0x08,
        #[doc = "PRS ch 9 triggers scan sequence."]
        Prsch9 = 0x09,
        #[doc = "PRS ch 10 triggers scan sequence."]
        Prsch10 = 0x0a,
        #[doc = "PRS ch 11 triggers scan sequence."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl ScanctrlPrssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> ScanctrlPrssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for ScanctrlPrssel {
        #[inline(always)]
        fn from(val: u8) -> ScanctrlPrssel {
            ScanctrlPrssel::from_bits(val)
        }
    }
    impl From<ScanctrlPrssel> for u8 {
        #[inline(always)]
        fn from(val: ScanctrlPrssel) -> u8 {
            ScanctrlPrssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum ScanctrlRef {
        #[doc = "Internal 1.25 V reference."]
        _1v25 = 0x0,
        #[doc = "Internal 2.5 V reference."]
        _2v5 = 0x01,
        #[doc = "VDD."]
        Vdd = 0x02,
        #[doc = "Internal differential 5 V reference."]
        _5vdiff = 0x03,
        #[doc = "Single ended external reference from ADCn_CH6."]
        Extsingle = 0x04,
        #[doc = "Differential external reference, 2x(ADCn_CH6 - ADCn_CH7)."]
        _2xextdiff = 0x05,
        #[doc = "Unbuffered 2xVDD."]
        _2xvdd = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl ScanctrlRef {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> ScanctrlRef {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for ScanctrlRef {
        #[inline(always)]
        fn from(val: u8) -> ScanctrlRef {
            ScanctrlRef::from_bits(val)
        }
    }
    impl From<ScanctrlRef> for u8 {
        #[inline(always)]
        fn from(val: ScanctrlRef) -> u8 {
            ScanctrlRef::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum ScanctrlRes {
        #[doc = "12-bit resolution."]
        _12bit = 0x0,
        #[doc = "8-bit resolution."]
        _8bit = 0x01,
        #[doc = "6-bit resolution."]
        _6bit = 0x02,
        #[doc = "Oversampling enabled. Oversampling rate is set in OVSRSEL."]
        Ovs = 0x03,
    }
    impl ScanctrlRes {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> ScanctrlRes {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for ScanctrlRes {
        #[inline(always)]
        fn from(val: u8) -> ScanctrlRes {
            ScanctrlRes::from_bits(val)
        }
    }
    impl From<ScanctrlRes> for u8 {
        #[inline(always)]
        fn from(val: ScanctrlRes) -> u8 {
            ScanctrlRes::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Scandatasrc {
        #[doc = "Single ended mode: SCANDATA result originates from ADCn_CH0. Differential mode: SCANDATA result originates from ADCn_CH0-ADCn_CH1."]
        Ch0 = 0x0,
        #[doc = "Single ended mode: SCANDATA result originates from ADCn_CH1. Differential mode: SCANDATA result originates from ADCn_CH2_ADCn_CH3."]
        Ch1 = 0x01,
        #[doc = "Single ended mode: SCANDATA result originates from ADCn_CH2. Differential mode: SCANDATA result originates from ADCn_CH4-ADCn_CH5."]
        Ch2 = 0x02,
        #[doc = "Single ended mode: SCANDATA result originates from ADCn_CH3. Differential mode: SCANDATA result originates from ADCn_CH6-ADCn_CH7."]
        Ch3 = 0x03,
        #[doc = "SCANDATA result originates from ADCn_CH4."]
        Ch4 = 0x04,
        #[doc = "SCANDATA result originates from ADCn_CH5."]
        Ch5 = 0x05,
        #[doc = "SCANDATA result originates from ADCn_CH6."]
        Ch6 = 0x06,
        #[doc = "SCANDATA result originates from ADCn_CH7."]
        Ch7 = 0x07,
    }
    impl Scandatasrc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Scandatasrc {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Scandatasrc {
        #[inline(always)]
        fn from(val: u8) -> Scandatasrc {
            Scandatasrc::from_bits(val)
        }
    }
    impl From<Scandatasrc> for u8 {
        #[inline(always)]
        fn from(val: Scandatasrc) -> u8 {
            Scandatasrc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SinglectrlAt {
        #[doc = "1 ADC_CLK cycle acquisition time for single sample."]
        _1cycle = 0x0,
        #[doc = "2 ADC_CLK cycles acquisition time for single sample."]
        _2cycles = 0x01,
        #[doc = "4 ADC_CLK cycles acquisition time for single sample."]
        _4cycles = 0x02,
        #[doc = "8 ADC_CLK cycles acquisition time for single sample."]
        _8cycles = 0x03,
        #[doc = "16 ADC_CLK cycles acquisition time for single sample."]
        _16cycles = 0x04,
        #[doc = "32 ADC_CLK cycles acquisition time for single sample."]
        _32cycles = 0x05,
        #[doc = "64 ADC_CLK cycles acquisition time for single sample."]
        _64cycles = 0x06,
        #[doc = "128 ADC_CLK cycles acquisition time for single sample."]
        _128cycles = 0x07,
        #[doc = "256 ADC_CLK cycles acquisition time for single sample."]
        _256cycles = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl SinglectrlAt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SinglectrlAt {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SinglectrlAt {
        #[inline(always)]
        fn from(val: u8) -> SinglectrlAt {
            SinglectrlAt::from_bits(val)
        }
    }
    impl From<SinglectrlAt> for u8 {
        #[inline(always)]
        fn from(val: SinglectrlAt) -> u8 {
            SinglectrlAt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SinglectrlPrssel {
        #[doc = "PRS ch 0 triggers single sample."]
        Prsch0 = 0x0,
        #[doc = "PRS ch 1 triggers single sample."]
        Prsch1 = 0x01,
        #[doc = "PRS ch 2 triggers single sample."]
        Prsch2 = 0x02,
        #[doc = "PRS ch 3 triggers single sample."]
        Prsch3 = 0x03,
        #[doc = "PRS ch 4 triggers single sample."]
        Prsch4 = 0x04,
        #[doc = "PRS ch 5 triggers single sample."]
        Prsch5 = 0x05,
        #[doc = "PRS ch 6 triggers single sample."]
        Prsch6 = 0x06,
        #[doc = "PRS ch 7 triggers single sample."]
        Prsch7 = 0x07,
        #[doc = "PRS ch 8 triggers single sample."]
        Prsch8 = 0x08,
        #[doc = "PRS ch 9 triggers single sample."]
        Prsch9 = 0x09,
        #[doc = "PRS ch 10 triggers single sample."]
        Prsch10 = 0x0a,
        #[doc = "PRS ch 11 triggers single sample."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl SinglectrlPrssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SinglectrlPrssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SinglectrlPrssel {
        #[inline(always)]
        fn from(val: u8) -> SinglectrlPrssel {
            SinglectrlPrssel::from_bits(val)
        }
    }
    impl From<SinglectrlPrssel> for u8 {
        #[inline(always)]
        fn from(val: SinglectrlPrssel) -> u8 {
            SinglectrlPrssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SinglectrlRef {
        #[doc = "Internal 1.25 V reference."]
        _1v25 = 0x0,
        #[doc = "Internal 2.5 V reference."]
        _2v5 = 0x01,
        #[doc = "Buffered VDD."]
        Vdd = 0x02,
        #[doc = "Internal differential 5 V reference."]
        _5vdiff = 0x03,
        #[doc = "Single ended external reference from ADCn_CH6."]
        Extsingle = 0x04,
        #[doc = "Differential external reference, 2x(ADCn_CH6 - ADCn_CH7)."]
        _2xextdiff = 0x05,
        #[doc = "Unbuffered 2xVDD."]
        _2xvdd = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl SinglectrlRef {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SinglectrlRef {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SinglectrlRef {
        #[inline(always)]
        fn from(val: u8) -> SinglectrlRef {
            SinglectrlRef::from_bits(val)
        }
    }
    impl From<SinglectrlRef> for u8 {
        #[inline(always)]
        fn from(val: SinglectrlRef) -> u8 {
            SinglectrlRef::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SinglectrlRes {
        #[doc = "12-bit resolution."]
        _12bit = 0x0,
        #[doc = "8-bit resolution."]
        _8bit = 0x01,
        #[doc = "6-bit resolution."]
        _6bit = 0x02,
        #[doc = "Oversampling enabled. Oversampling rate is set in OVSRSEL."]
        Ovs = 0x03,
    }
    impl SinglectrlRes {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SinglectrlRes {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SinglectrlRes {
        #[inline(always)]
        fn from(val: u8) -> SinglectrlRes {
            SinglectrlRes::from_bits(val)
        }
    }
    impl From<SinglectrlRes> for u8 {
        #[inline(always)]
        fn from(val: SinglectrlRes) -> u8 {
            SinglectrlRes::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Warmupmode {
        #[doc = "ADC is shut down after each conversion."]
        Normal = 0x0,
        #[doc = "Bandgap references do not need warm up, but have reduced accuracy."]
        Fastbg = 0x01,
        #[doc = "Reference selected for scan mode is kept warm."]
        Keepscanrefwarm = 0x02,
        #[doc = "ADC is kept warmed up and scan reference is kept warm."]
        Keepadcwarm = 0x03,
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
