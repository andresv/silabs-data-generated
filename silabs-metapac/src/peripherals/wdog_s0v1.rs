#[doc = "WDOG peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Wdog {
    ptr: *mut u8,
}
unsafe impl Send for Wdog {}
unsafe impl Sync for Wdog {}
impl Wdog {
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
    #[doc = "Synchronization Busy Register."]
    #[inline(always)]
    pub const fn syncbusy(self) -> crate::common::Reg<regs::Syncbusy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
}
pub mod regs {
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Watchdog Timer Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clear(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Watchdog Timer Clear."]
        #[inline(always)]
        pub const fn set_clear(&mut self, val: bool) {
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
            f.debug_struct("Cmd").field("clear", &self.clear()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cmd {{ clear: {=bool:?} }}", self.clear())
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Watchdog Timer Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Watchdog Timer Enable."]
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
        #[doc = "Energy Mode 2 Run Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn em2run(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Energy Mode 2 Run Enable."]
        #[inline(always)]
        pub const fn set_em2run(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Energy Mode 3 Run Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn em3run(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Energy Mode 3 Run Enable."]
        #[inline(always)]
        pub const fn set_em3run(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Configuration lock."]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Configuration lock."]
        #[inline(always)]
        pub const fn set_lock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Energy Mode 4 Block."]
        #[must_use]
        #[inline(always)]
        pub const fn em4block(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Energy Mode 4 Block."]
        #[inline(always)]
        pub const fn set_em4block(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Software Oscillator Disable Block."]
        #[must_use]
        #[inline(always)]
        pub const fn swoscblock(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Software Oscillator Disable Block."]
        #[inline(always)]
        pub const fn set_swoscblock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Watchdog Timeout Period Select."]
        #[must_use]
        #[inline(always)]
        pub const fn persel(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Watchdog Timeout Period Select."]
        #[inline(always)]
        pub const fn set_persel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Watchdog Clock Select."]
        #[must_use]
        #[inline(always)]
        pub const fn clksel(&self) -> super::vals::Clksel {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Clksel::from_bits(val as u8)
        }
        #[doc = "Watchdog Clock Select."]
        #[inline(always)]
        pub const fn set_clksel(&mut self, val: super::vals::Clksel) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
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
                .field("em2run", &self.em2run())
                .field("em3run", &self.em3run())
                .field("lock", &self.lock())
                .field("em4block", &self.em4block())
                .field("swoscblock", &self.swoscblock())
                .field("persel", &self.persel())
                .field("clksel", &self.clksel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ en: {=bool:?}, debugrun: {=bool:?}, em2run: {=bool:?}, em3run: {=bool:?}, lock: {=bool:?}, em4block: {=bool:?}, swoscblock: {=bool:?}, persel: {=u8:?}, clksel: {:?} }}",
                self.en(),
                self.debugrun(),
                self.em2run(),
                self.em3run(),
                self.lock(),
                self.em4block(),
                self.swoscblock(),
                self.persel(),
                self.clksel()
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
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Syncbusy {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Syncbusy {{ ctrl: {=bool:?}, cmd: {=bool:?} }}",
                self.ctrl(),
                self.cmd()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clksel {
        #[doc = "ULFRCO."]
        Ulfrco = 0x0,
        #[doc = "LFRCO."]
        Lfrco = 0x01,
        #[doc = "LFXO."]
        Lfxo = 0x02,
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
}
