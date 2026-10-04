#[doc = "RTC peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rtc {
    ptr: *mut u8,
}
unsafe impl Send for Rtc {}
unsafe impl Sync for Rtc {}
impl Rtc {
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
    #[doc = "Counter Value Register."]
    #[inline(always)]
    pub const fn cnt(self) -> crate::common::Reg<regs::Cnt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Compare Value Register 0."]
    #[inline(always)]
    pub const fn comp0(self) -> crate::common::Reg<regs::Comp0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Compare Value Register 1."]
    #[inline(always)]
    pub const fn comp1(self) -> crate::common::Reg<regs::Comp1, crate::common::RW> {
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
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Freeze Register."]
    #[inline(always)]
    pub const fn freeze(self) -> crate::common::Reg<regs::Freeze, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Synchronization Busy Register."]
    #[inline(always)]
    pub const fn syncbusy(self) -> crate::common::Reg<regs::Syncbusy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
}
pub mod regs {
    #[doc = "Counter Value Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cnt(pub u32);
    impl Cnt {
        #[doc = "Counter Value."]
        #[must_use]
        #[inline(always)]
        pub const fn cnt(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Counter Value."]
        #[inline(always)]
        pub const fn set_cnt(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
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
    #[doc = "Compare Value Register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Comp0(pub u32);
    impl Comp0 {
        #[doc = "Compare Value 0."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Compare Value 0."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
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
    #[doc = "Compare Value Register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Comp1(pub u32);
    impl Comp1 {
        #[doc = "Compare Value 1."]
        #[must_use]
        #[inline(always)]
        pub const fn comp1(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Compare Value 1."]
        #[inline(always)]
        pub const fn set_comp1(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Comp1 {
        #[inline(always)]
        fn default() -> Comp1 {
            Comp1(0)
        }
    }
    impl core::fmt::Debug for Comp1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Comp1").field("comp1", &self.comp1()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Comp1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Comp1 {{ comp1: {=u32:?} }}", self.comp1())
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "RTC Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "RTC Enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Debug Mode Run Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn debugrun(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Debug Mode Run Enable."]
        #[inline(always)]
        pub const fn set_debugrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Compare Channel 0 is Top Value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0top(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Channel 0 is Top Value."]
        #[inline(always)]
        pub const fn set_comp0top(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("debugrun", &self.debugrun())
                .field("comp0top", &self.comp0top())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ en: {=bool:?}, debugrun: {=bool:?}, comp0top: {=bool:?} }}",
                self.en(),
                self.debugrun(),
                self.comp0top()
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
        #[doc = "Compare Match 0 Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Match 0 Interrupt Enable."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Compare Match 1 Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn comp1(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Match 1 Interrupt Enable."]
        #[inline(always)]
        pub const fn set_comp1(&mut self, val: bool) {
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
                .field("comp1", &self.comp1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ of: {=bool:?}, comp0: {=bool:?}, comp1: {=bool:?} }}",
                self.of(),
                self.comp0(),
                self.comp1()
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
        #[doc = "Compare Match 0 Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Match 0 Interrupt Flag."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Compare Match 1 Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn comp1(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Match 1 Interrupt Flag."]
        #[inline(always)]
        pub const fn set_comp1(&mut self, val: bool) {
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
                .field("comp1", &self.comp1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ of: {=bool:?}, comp0: {=bool:?}, comp1: {=bool:?} }}",
                self.of(),
                self.comp0(),
                self.comp1()
            )
        }
    }
    #[doc = "Synchronization Busy Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Syncbusy(pub u32);
    impl Syncbusy {
        #[doc = "CTRL Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn ctrl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CTRL Register Busy."]
        #[inline(always)]
        pub const fn set_ctrl(&mut self, val: bool) {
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
        #[doc = "COMP1 Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn comp1(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "COMP1 Register Busy."]
        #[inline(always)]
        pub const fn set_comp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("comp0", &self.comp0())
                .field("comp1", &self.comp1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Syncbusy {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Syncbusy {{ ctrl: {=bool:?}, comp0: {=bool:?}, comp1: {=bool:?} }}",
                self.ctrl(),
                self.comp0(),
                self.comp1()
            )
        }
    }
}
