#[doc = "LETIMER peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Letimer {
    ptr: *mut u8,
}
unsafe impl Send for Letimer {}
unsafe impl Sync for Letimer {}
impl Letimer {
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
    #[doc = "Counter Value Register."]
    #[inline(always)]
    pub const fn cnt(self) -> crate::common::Reg<regs::Cnt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Compare Value Register 0."]
    #[inline(always)]
    pub const fn comp0(self) -> crate::common::Reg<regs::Comp0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Compare Value Register 1."]
    #[inline(always)]
    pub const fn comp1(self) -> crate::common::Reg<regs::Comp1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Repeat Counter Register 0."]
    #[inline(always)]
    pub const fn rep0(self) -> crate::common::Reg<regs::Rep0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Repeat Counter Register 1."]
    #[inline(always)]
    pub const fn rep1(self) -> crate::common::Reg<regs::Rep1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Freeze Register."]
    #[inline(always)]
    pub const fn freeze(self) -> crate::common::Reg<regs::Freeze, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Synchronization Busy Register."]
    #[inline(always)]
    pub const fn syncbusy(self) -> crate::common::Reg<regs::Syncbusy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
}
pub mod regs {
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Start LETIMER."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Start LETIMER."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Stop LETIMER."]
        #[must_use]
        #[inline(always)]
        pub const fn stop(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Stop LETIMER."]
        #[inline(always)]
        pub const fn set_stop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Clear LETIMER."]
        #[must_use]
        #[inline(always)]
        pub const fn clear(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Clear LETIMER."]
        #[inline(always)]
        pub const fn set_clear(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Clear Toggle Output 0."]
        #[must_use]
        #[inline(always)]
        pub const fn cto0(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Toggle Output 0."]
        #[inline(always)]
        pub const fn set_cto0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Clear Toggle Output 1."]
        #[must_use]
        #[inline(always)]
        pub const fn cto1(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Toggle Output 1."]
        #[inline(always)]
        pub const fn set_cto1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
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
                .field("clear", &self.clear())
                .field("cto0", &self.cto0())
                .field("cto1", &self.cto1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ start: {=bool:?}, stop: {=bool:?}, clear: {=bool:?}, cto0: {=bool:?}, cto1: {=bool:?} }}",
                self.start(),
                self.stop(),
                self.clear(),
                self.cto0(),
                self.cto1()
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
    #[doc = "Compare Value Register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Comp0(pub u32);
    impl Comp0 {
        #[doc = "Compare Value 0."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Compare Value 0."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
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
            defmt::write!(f, "Comp0 {{ comp0: {=u16:?} }}", self.comp0())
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
        pub const fn comp1(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Compare Value 1."]
        #[inline(always)]
        pub const fn set_comp1(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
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
            defmt::write!(f, "Comp1 {{ comp1: {=u16:?} }}", self.comp1())
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Repeat Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn repmode(&self) -> super::vals::Repmode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Repmode::from_bits(val as u8)
        }
        #[doc = "Repeat Mode."]
        #[inline(always)]
        pub const fn set_repmode(&mut self, val: super::vals::Repmode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Underflow Output Action 0."]
        #[must_use]
        #[inline(always)]
        pub const fn ufoa0(&self) -> super::vals::Ufoa0 {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Ufoa0::from_bits(val as u8)
        }
        #[doc = "Underflow Output Action 0."]
        #[inline(always)]
        pub const fn set_ufoa0(&mut self, val: super::vals::Ufoa0) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Underflow Output Action 1."]
        #[must_use]
        #[inline(always)]
        pub const fn ufoa1(&self) -> super::vals::Ufoa1 {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Ufoa1::from_bits(val as u8)
        }
        #[doc = "Underflow Output Action 1."]
        #[inline(always)]
        pub const fn set_ufoa1(&mut self, val: super::vals::Ufoa1) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Output 0 Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn opol0(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Output 0 Polarity."]
        #[inline(always)]
        pub const fn set_opol0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Output 1 Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn opol1(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Output 1 Polarity."]
        #[inline(always)]
        pub const fn set_opol1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Buffered Top."]
        #[must_use]
        #[inline(always)]
        pub const fn buftop(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Buffered Top."]
        #[inline(always)]
        pub const fn set_buftop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Compare Value 0 Is Top Value."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0top(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Value 0 Is Top Value."]
        #[inline(always)]
        pub const fn set_comp0top(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "RTC Compare 0 Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcc0ten(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "RTC Compare 0 Trigger Enable."]
        #[inline(always)]
        pub const fn set_rtcc0ten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "RTC Compare 1 Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcc1ten(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "RTC Compare 1 Trigger Enable."]
        #[inline(always)]
        pub const fn set_rtcc1ten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Debug Mode Run Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn debugrun(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Debug Mode Run Enable."]
        #[inline(always)]
        pub const fn set_debugrun(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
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
                .field("repmode", &self.repmode())
                .field("ufoa0", &self.ufoa0())
                .field("ufoa1", &self.ufoa1())
                .field("opol0", &self.opol0())
                .field("opol1", &self.opol1())
                .field("buftop", &self.buftop())
                .field("comp0top", &self.comp0top())
                .field("rtcc0ten", &self.rtcc0ten())
                .field("rtcc1ten", &self.rtcc1ten())
                .field("debugrun", &self.debugrun())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ repmode: {:?}, ufoa0: {:?}, ufoa1: {:?}, opol0: {=bool:?}, opol1: {=bool:?}, buftop: {=bool:?}, comp0top: {=bool:?}, rtcc0ten: {=bool:?}, rtcc1ten: {=bool:?}, debugrun: {=bool:?} }}",
                self.repmode(),
                self.ufoa0(),
                self.ufoa1(),
                self.opol0(),
                self.opol1(),
                self.buftop(),
                self.comp0top(),
                self.rtcc0ten(),
                self.rtcc1ten(),
                self.debugrun()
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
        #[doc = "Compare Match 0 Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Match 0 Interrupt Enable."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Compare Match 1 Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn comp1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Match 1 Interrupt Enable."]
        #[inline(always)]
        pub const fn set_comp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Underflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn uf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Underflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Repeat Counter 0 Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rep0(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Repeat Counter 0 Interrupt Enable."]
        #[inline(always)]
        pub const fn set_rep0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Repeat Counter 1 Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rep1(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Repeat Counter 1 Interrupt Enable."]
        #[inline(always)]
        pub const fn set_rep1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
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
                .field("comp0", &self.comp0())
                .field("comp1", &self.comp1())
                .field("uf", &self.uf())
                .field("rep0", &self.rep0())
                .field("rep1", &self.rep1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ comp0: {=bool:?}, comp1: {=bool:?}, uf: {=bool:?}, rep0: {=bool:?}, rep1: {=bool:?} }}",
                self.comp0(),
                self.comp1(),
                self.uf(),
                self.rep0(),
                self.rep1()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Compare Match 0 Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Match 0 Interrupt Flag."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Compare Match 1 Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn comp1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Compare Match 1 Interrupt Flag."]
        #[inline(always)]
        pub const fn set_comp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn uf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Repeat Counter 0 Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rep0(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Repeat Counter 0 Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rep0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Repeat Counter 1 Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rep1(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Repeat Counter 1 Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rep1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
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
                .field("comp0", &self.comp0())
                .field("comp1", &self.comp1())
                .field("uf", &self.uf())
                .field("rep0", &self.rep0())
                .field("rep1", &self.rep1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ comp0: {=bool:?}, comp1: {=bool:?}, uf: {=bool:?}, rep0: {=bool:?}, rep1: {=bool:?} }}",
                self.comp0(),
                self.comp1(),
                self.uf(),
                self.rep0(),
                self.rep1()
            )
        }
    }
    #[doc = "Repeat Counter Register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rep0(pub u32);
    impl Rep0 {
        #[doc = "Repeat Counter 0."]
        #[must_use]
        #[inline(always)]
        pub const fn rep0(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Repeat Counter 0."]
        #[inline(always)]
        pub const fn set_rep0(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Rep0 {
        #[inline(always)]
        fn default() -> Rep0 {
            Rep0(0)
        }
    }
    impl core::fmt::Debug for Rep0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rep0").field("rep0", &self.rep0()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rep0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Rep0 {{ rep0: {=u8:?} }}", self.rep0())
        }
    }
    #[doc = "Repeat Counter Register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rep1(pub u32);
    impl Rep1 {
        #[doc = "Repeat Counter 1."]
        #[must_use]
        #[inline(always)]
        pub const fn rep1(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Repeat Counter 1."]
        #[inline(always)]
        pub const fn set_rep1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Rep1 {
        #[inline(always)]
        fn default() -> Rep1 {
            Rep1(0)
        }
    }
    impl core::fmt::Debug for Rep1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rep1").field("rep1", &self.rep1()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rep1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Rep1 {{ rep1: {=u8:?} }}", self.rep1())
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "Output 0 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn out0pen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Output 0 Pin Enable."]
        #[inline(always)]
        pub const fn set_out0pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Output 1 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn out1pen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Output 1 Pin Enable."]
        #[inline(always)]
        pub const fn set_out1pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("out0pen", &self.out0pen())
                .field("out1pen", &self.out1pen())
                .field("location", &self.location())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ out0pen: {=bool:?}, out1pen: {=bool:?}, location: {:?} }}",
                self.out0pen(),
                self.out1pen(),
                self.location()
            )
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "LETIMER Running."]
        #[must_use]
        #[inline(always)]
        pub const fn running(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LETIMER Running."]
        #[inline(always)]
        pub const fn set_running(&mut self, val: bool) {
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
            f.debug_struct("Status").field("running", &self.running()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Status {{ running: {=bool:?} }}", self.running())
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
        #[doc = "CMD Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn cmd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CMD Register Busy."]
        #[inline(always)]
        pub const fn set_cmd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "COMP0 Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn comp0(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "COMP0 Register Busy."]
        #[inline(always)]
        pub const fn set_comp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "COMP1 Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn comp1(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "COMP1 Register Busy."]
        #[inline(always)]
        pub const fn set_comp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "REP0 Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn rep0(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "REP0 Register Busy."]
        #[inline(always)]
        pub const fn set_rep0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "REP1 Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn rep1(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "REP1 Register Busy."]
        #[inline(always)]
        pub const fn set_rep1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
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
                .field("cmd", &self.cmd())
                .field("comp0", &self.comp0())
                .field("comp1", &self.comp1())
                .field("rep0", &self.rep0())
                .field("rep1", &self.rep1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Syncbusy {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Syncbusy {{ ctrl: {=bool:?}, cmd: {=bool:?}, comp0: {=bool:?}, comp1: {=bool:?}, rep0: {=bool:?}, rep1: {=bool:?} }}",
                self.ctrl(),
                self.cmd(),
                self.comp0(),
                self.comp1(),
                self.rep0(),
                self.rep1()
            )
        }
    }
}
pub mod vals {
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
    pub enum Repmode {
        #[doc = "When started, the LETIMER counts down until it is stopped by software."]
        Free = 0x0,
        #[doc = "The counter counts REP0 times. When REP0 reaches zero, the counter stops."]
        Oneshot = 0x01,
        #[doc = "The counter counts REP0 times. If REP1 has been written, it is loaded into REP0 when REP0 reaches zero. Else the counter stops."]
        Buffered = 0x02,
        #[doc = "Both REP0 and REP1 are decremented when the LETIMER wraps around. The LETIMER counts until both REP0 and REP1 are zero."]
        Double = 0x03,
    }
    impl Repmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Repmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Repmode {
        #[inline(always)]
        fn from(val: u8) -> Repmode {
            Repmode::from_bits(val)
        }
    }
    impl From<Repmode> for u8 {
        #[inline(always)]
        fn from(val: Repmode) -> u8 {
            Repmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ufoa0 {
        #[doc = "LETn_O0 is held at its idle value as defined by OPOL0."]
        None = 0x0,
        #[doc = "LETn_O0 is toggled on CNT underflow."]
        Toggle = 0x01,
        #[doc = "LETn_O0 is held active for one LFACLKLETIMER0 clock cycle on CNT underflow. The output then returns to its idle value as defined by OPOL0."]
        Pulse = 0x02,
        #[doc = "LETn_O0 is set idle on CNT underflow, and active on compare match with COMP1."]
        Pwm = 0x03,
    }
    impl Ufoa0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ufoa0 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ufoa0 {
        #[inline(always)]
        fn from(val: u8) -> Ufoa0 {
            Ufoa0::from_bits(val)
        }
    }
    impl From<Ufoa0> for u8 {
        #[inline(always)]
        fn from(val: Ufoa0) -> u8 {
            Ufoa0::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ufoa1 {
        #[doc = "LETn_O1 is held at its idle value as defined by OPOL1."]
        None = 0x0,
        #[doc = "LETn_O1 is toggled on CNT underflow."]
        Toggle = 0x01,
        #[doc = "LETn_O1 is held active for one LFACLKLETIMER0 clock cycle on CNT underflow. The output then returns to its idle value as defined by OPOL1."]
        Pulse = 0x02,
        #[doc = "LETn_O1 is set idle on CNT underflow, and active on compare match with COMP1."]
        Pwm = 0x03,
    }
    impl Ufoa1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ufoa1 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ufoa1 {
        #[inline(always)]
        fn from(val: u8) -> Ufoa1 {
            Ufoa1::from_bits(val)
        }
    }
    impl From<Ufoa1> for u8 {
        #[inline(always)]
        fn from(val: Ufoa1) -> u8 {
            Ufoa1::to_bits(val)
        }
    }
}
