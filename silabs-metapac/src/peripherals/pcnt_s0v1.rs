#[doc = "PCNT peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pcnt {
    ptr: *mut u8,
}
unsafe impl Send for Pcnt {}
unsafe impl Sync for Pcnt {}
impl Pcnt {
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
    pub const fn cnt(self) -> crate::common::Reg<regs::Cnt, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Top Value Register."]
    #[inline(always)]
    pub const fn top(self) -> crate::common::Reg<regs::Top, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Top Value Buffer Register."]
    #[inline(always)]
    pub const fn topb(self) -> crate::common::Reg<regs::Topb, crate::common::RW> {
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
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Freeze Register."]
    #[inline(always)]
    pub const fn freeze(self) -> crate::common::Reg<regs::Freeze, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Synchronization Busy Register."]
    #[inline(always)]
    pub const fn syncbusy(self) -> crate::common::Reg<regs::Syncbusy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Auxiliary Counter Value Register."]
    #[inline(always)]
    pub const fn auxcnt(self) -> crate::common::Reg<regs::Auxcnt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "PCNT Input Register."]
    #[inline(always)]
    pub const fn input(self) -> crate::common::Reg<regs::Input, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
}
pub mod regs {
    #[doc = "Auxiliary Counter Value Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Auxcnt(pub u32);
    impl Auxcnt {
        #[doc = "Auxiliary Counter Value."]
        #[must_use]
        #[inline(always)]
        pub const fn auxcnt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Auxiliary Counter Value."]
        #[inline(always)]
        pub const fn set_auxcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Auxcnt {
        #[inline(always)]
        fn default() -> Auxcnt {
            Auxcnt(0)
        }
    }
    impl core::fmt::Debug for Auxcnt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Auxcnt").field("auxcnt", &self.auxcnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Auxcnt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Auxcnt {{ auxcnt: {=u16:?} }}", self.auxcnt())
        }
    }
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Load CNT Immediately."]
        #[must_use]
        #[inline(always)]
        pub const fn lcntim(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Load CNT Immediately."]
        #[inline(always)]
        pub const fn set_lcntim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Load TOPB Immediately."]
        #[must_use]
        #[inline(always)]
        pub const fn ltopbim(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Load TOPB Immediately."]
        #[inline(always)]
        pub const fn set_ltopbim(&mut self, val: bool) {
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
                .field("lcntim", &self.lcntim())
                .field("ltopbim", &self.ltopbim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ lcntim: {=bool:?}, ltopbim: {=bool:?} }}",
                self.lcntim(),
                self.ltopbim()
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
        #[doc = "Mode Select."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Mode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "Mode Select."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Mode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Non-Quadrature Mode Counter Direction Control."]
        #[must_use]
        #[inline(always)]
        pub const fn cntdir(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Non-Quadrature Mode Counter Direction Control."]
        #[inline(always)]
        pub const fn set_cntdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Edge Select."]
        #[must_use]
        #[inline(always)]
        pub const fn edge(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Edge Select."]
        #[inline(always)]
        pub const fn set_edge(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Enable Digital Pulse Width Filter."]
        #[must_use]
        #[inline(always)]
        pub const fn filt(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Enable Digital Pulse Width Filter."]
        #[inline(always)]
        pub const fn set_filt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Enable PCNT Clock Domain Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn rsten(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Enable PCNT Clock Domain Reset."]
        #[inline(always)]
        pub const fn set_rsten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Enable Hysteresis."]
        #[must_use]
        #[inline(always)]
        pub const fn hyst(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Enable Hysteresis."]
        #[inline(always)]
        pub const fn set_hyst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Count direction determined by S1."]
        #[must_use]
        #[inline(always)]
        pub const fn s1cdir(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Count direction determined by S1."]
        #[inline(always)]
        pub const fn set_s1cdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Controls when the counter counts."]
        #[must_use]
        #[inline(always)]
        pub const fn cntev(&self) -> super::vals::Cntev {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Cntev::from_bits(val as u8)
        }
        #[doc = "Controls when the counter counts."]
        #[inline(always)]
        pub const fn set_cntev(&mut self, val: super::vals::Cntev) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "Controls when the auxiliary counter counts."]
        #[must_use]
        #[inline(always)]
        pub const fn auxcntev(&self) -> super::vals::Auxcntev {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Auxcntev::from_bits(val as u8)
        }
        #[doc = "Controls when the auxiliary counter counts."]
        #[inline(always)]
        pub const fn set_auxcntev(&mut self, val: super::vals::Auxcntev) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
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
                .field("cntdir", &self.cntdir())
                .field("edge", &self.edge())
                .field("filt", &self.filt())
                .field("rsten", &self.rsten())
                .field("hyst", &self.hyst())
                .field("s1cdir", &self.s1cdir())
                .field("cntev", &self.cntev())
                .field("auxcntev", &self.auxcntev())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ mode: {:?}, cntdir: {=bool:?}, edge: {=bool:?}, filt: {=bool:?}, rsten: {=bool:?}, hyst: {=bool:?}, s1cdir: {=bool:?}, cntev: {:?}, auxcntev: {:?} }}",
                self.mode(),
                self.cntdir(),
                self.edge(),
                self.filt(),
                self.rsten(),
                self.hyst(),
                self.s1cdir(),
                self.cntev(),
                self.auxcntev()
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
        #[doc = "Underflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn uf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Underflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn of(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_of(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Direction Change Detect Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dircng(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Direction Change Detect Interrupt Enable."]
        #[inline(always)]
        pub const fn set_dircng(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Auxiliary Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn auxof(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Auxiliary Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_auxof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
                .field("uf", &self.uf())
                .field("of", &self.of())
                .field("dircng", &self.dircng())
                .field("auxof", &self.auxof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ uf: {=bool:?}, of: {=bool:?}, dircng: {=bool:?}, auxof: {=bool:?} }}",
                self.uf(),
                self.of(),
                self.dircng(),
                self.auxof()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Underflow Interrupt Read Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn uf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Underflow Interrupt Read Flag."]
        #[inline(always)]
        pub const fn set_uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Overflow Interrupt Read Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn of(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Overflow Interrupt Read Flag."]
        #[inline(always)]
        pub const fn set_of(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Direction Change Detect Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn dircng(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Direction Change Detect Interrupt Flag."]
        #[inline(always)]
        pub const fn set_dircng(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Overflow Interrupt Read Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn auxof(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Overflow Interrupt Read Flag."]
        #[inline(always)]
        pub const fn set_auxof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
                .field("uf", &self.uf())
                .field("of", &self.of())
                .field("dircng", &self.dircng())
                .field("auxof", &self.auxof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ uf: {=bool:?}, of: {=bool:?}, dircng: {=bool:?}, auxof: {=bool:?} }}",
                self.uf(),
                self.of(),
                self.dircng(),
                self.auxof()
            )
        }
    }
    #[doc = "PCNT Input Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Input(pub u32);
    impl Input {
        #[doc = "S0IN PRS Channel Select."]
        #[must_use]
        #[inline(always)]
        pub const fn s0prssel(&self) -> super::vals::S0prssel {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::S0prssel::from_bits(val as u8)
        }
        #[doc = "S0IN PRS Channel Select."]
        #[inline(always)]
        pub const fn set_s0prssel(&mut self, val: super::vals::S0prssel) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "S0IN PRS Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn s0prsen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "S0IN PRS Enable."]
        #[inline(always)]
        pub const fn set_s0prsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "S1IN PRS Channel Select."]
        #[must_use]
        #[inline(always)]
        pub const fn s1prssel(&self) -> super::vals::S1prssel {
            let val = (self.0 >> 6usize) & 0x0f;
            super::vals::S1prssel::from_bits(val as u8)
        }
        #[doc = "S1IN PRS Channel Select."]
        #[inline(always)]
        pub const fn set_s1prssel(&mut self, val: super::vals::S1prssel) {
            self.0 = (self.0 & !(0x0f << 6usize)) | (((val.to_bits() as u32) & 0x0f) << 6usize);
        }
        #[doc = "S1IN PRS Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn s1prsen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "S1IN PRS Enable."]
        #[inline(always)]
        pub const fn set_s1prsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Input {
        #[inline(always)]
        fn default() -> Input {
            Input(0)
        }
    }
    impl core::fmt::Debug for Input {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Input")
                .field("s0prssel", &self.s0prssel())
                .field("s0prsen", &self.s0prsen())
                .field("s1prssel", &self.s1prssel())
                .field("s1prsen", &self.s1prsen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Input {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Input {{ s0prssel: {:?}, s0prsen: {=bool:?}, s1prssel: {:?}, s1prsen: {=bool:?} }}",
                self.s0prssel(),
                self.s0prsen(),
                self.s1prssel(),
                self.s1prsen()
            )
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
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
            f.debug_struct("Route").field("location", &self.location()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Route {{ location: {:?} }}", self.location())
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Current Counter Direction."]
        #[must_use]
        #[inline(always)]
        pub const fn dir(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Current Counter Direction."]
        #[inline(always)]
        pub const fn set_dir(&mut self, val: bool) {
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
            f.debug_struct("Status").field("dir", &self.dir()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Status {{ dir: {=bool:?} }}", self.dir())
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
        #[doc = "TOPB Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn topb(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "TOPB Register Busy."]
        #[inline(always)]
        pub const fn set_topb(&mut self, val: bool) {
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
                .field("cmd", &self.cmd())
                .field("topb", &self.topb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Syncbusy {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Syncbusy {{ ctrl: {=bool:?}, cmd: {=bool:?}, topb: {=bool:?} }}",
                self.ctrl(),
                self.cmd(),
                self.topb()
            )
        }
    }
    #[doc = "Top Value Register."]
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
    #[doc = "Top Value Buffer Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Topb(pub u32);
    impl Topb {
        #[doc = "Counter Top Buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn topb(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Counter Top Buffer."]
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
    pub enum Auxcntev {
        #[doc = "Never counts."]
        None = 0x0,
        #[doc = "Counts up on up-count events."]
        Up = 0x01,
        #[doc = "Counts up on down-count events."]
        Down = 0x02,
        #[doc = "Counts up on both up-count and down-count events."]
        Both = 0x03,
    }
    impl Auxcntev {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Auxcntev {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Auxcntev {
        #[inline(always)]
        fn from(val: u8) -> Auxcntev {
            Auxcntev::from_bits(val)
        }
    }
    impl From<Auxcntev> for u8 {
        #[inline(always)]
        fn from(val: Auxcntev) -> u8 {
            Auxcntev::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cntev {
        #[doc = "Counts up on up-count and down on down-count events."]
        Both = 0x0,
        #[doc = "Only counts up on up-count events."]
        Up = 0x01,
        #[doc = "Only counts down on down-count events."]
        Down = 0x02,
        #[doc = "Never counts."]
        None = 0x03,
    }
    impl Cntev {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cntev {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cntev {
        #[inline(always)]
        fn from(val: u8) -> Cntev {
            Cntev::from_bits(val)
        }
    }
    impl From<Cntev> for u8 {
        #[inline(always)]
        fn from(val: Cntev) -> u8 {
            Cntev::to_bits(val)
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
    pub enum Mode {
        #[doc = "The module is disabled."]
        Disable = 0x0,
        #[doc = "Single input LFACLK oversampling mode (available in EM0-EM2)."]
        Ovssingle = 0x01,
        #[doc = "Externally clocked single input counter mode (available in EM0-EM3)."]
        Extclksingle = 0x02,
        #[doc = "Externally clocked quadrature decoder mode (available in EM0-EM3)."]
        Extclkquad = 0x03,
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
    pub enum S0prssel {
        #[doc = "PRS Channel 0 selected."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected."]
        Prsch7 = 0x07,
        #[doc = "PRS Channel 8 selected."]
        Prsch8 = 0x08,
        #[doc = "PRS Channel 9 selected."]
        Prsch9 = 0x09,
        #[doc = "PRS Channel 10 selected."]
        Prsch10 = 0x0a,
        #[doc = "PRS Channel 11 selected."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl S0prssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> S0prssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for S0prssel {
        #[inline(always)]
        fn from(val: u8) -> S0prssel {
            S0prssel::from_bits(val)
        }
    }
    impl From<S0prssel> for u8 {
        #[inline(always)]
        fn from(val: S0prssel) -> u8 {
            S0prssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum S1prssel {
        #[doc = "PRS Channel 0 selected."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected."]
        Prsch7 = 0x07,
        #[doc = "PRS Channel 8 selected."]
        Prsch8 = 0x08,
        #[doc = "PRS Channel 9 selected."]
        Prsch9 = 0x09,
        #[doc = "PRS Channel 10 selected."]
        Prsch10 = 0x0a,
        #[doc = "PRS Channel 11 selected."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl S1prssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> S1prssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for S1prssel {
        #[inline(always)]
        fn from(val: u8) -> S1prssel {
            S1prssel::from_bits(val)
        }
    }
    impl From<S1prssel> for u8 {
        #[inline(always)]
        fn from(val: S1prssel) -> u8 {
            S1prssel::to_bits(val)
        }
    }
}
