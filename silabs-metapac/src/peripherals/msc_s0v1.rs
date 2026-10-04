#[doc = "MSC peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Msc {
    ptr: *mut u8,
}
unsafe impl Send for Msc {}
unsafe impl Sync for Msc {}
impl Msc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Memory System Control Register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Read Control Register."]
    #[inline(always)]
    pub const fn readctrl(self) -> crate::common::Reg<regs::Readctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Write Control Register."]
    #[inline(always)]
    pub const fn writectrl(self) -> crate::common::Reg<regs::Writectrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Write Command Register."]
    #[inline(always)]
    pub const fn writecmd(self) -> crate::common::Reg<regs::Writecmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Page Erase/Write Address Buffer."]
    #[inline(always)]
    pub const fn addrb(self) -> crate::common::Reg<regs::Addrb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Write Data Register."]
    #[inline(always)]
    pub const fn wdata(self) -> crate::common::Reg<regs::Wdata, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Configuration Lock Register."]
    #[inline(always)]
    pub const fn lock(self) -> crate::common::Reg<regs::Lock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Cache Hits Performance Counter."]
    #[inline(always)]
    pub const fn cachehits(self) -> crate::common::Reg<regs::Cachehits, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Cache Misses Performance Counter."]
    #[inline(always)]
    pub const fn cachemisses(self) -> crate::common::Reg<regs::Cachemisses, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Flash Write and Erase Timebase."]
    #[inline(always)]
    pub const fn timebase(self) -> crate::common::Reg<regs::Timebase, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Mass Erase Lock Register."]
    #[inline(always)]
    pub const fn masslock(self) -> crate::common::Reg<regs::Masslock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
}
pub mod regs {
    #[doc = "Page Erase/Write Address Buffer."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Addrb(pub u32);
    impl Addrb {
        #[doc = "Page Erase or Write Address Buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn addrb(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Page Erase or Write Address Buffer."]
        #[inline(always)]
        pub const fn set_addrb(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Addrb {
        #[inline(always)]
        fn default() -> Addrb {
            Addrb(0)
        }
    }
    impl core::fmt::Debug for Addrb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Addrb").field("addrb", &self.addrb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Addrb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Addrb {{ addrb: {=u32:?} }}", self.addrb())
        }
    }
    #[doc = "Cache Hits Performance Counter."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cachehits(pub u32);
    impl Cachehits {
        #[doc = "Cache hits since last performance counter start command."]
        #[must_use]
        #[inline(always)]
        pub const fn cachehits(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x000f_ffff;
            val as u32
        }
        #[doc = "Cache hits since last performance counter start command."]
        #[inline(always)]
        pub const fn set_cachehits(&mut self, val: u32) {
            self.0 = (self.0 & !(0x000f_ffff << 0usize)) | (((val as u32) & 0x000f_ffff) << 0usize);
        }
    }
    impl Default for Cachehits {
        #[inline(always)]
        fn default() -> Cachehits {
            Cachehits(0)
        }
    }
    impl core::fmt::Debug for Cachehits {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cachehits")
                .field("cachehits", &self.cachehits())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cachehits {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cachehits {{ cachehits: {=u32:?} }}", self.cachehits())
        }
    }
    #[doc = "Cache Misses Performance Counter."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cachemisses(pub u32);
    impl Cachemisses {
        #[doc = "Cache misses since last performance counter start command."]
        #[must_use]
        #[inline(always)]
        pub const fn cachemisses(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x000f_ffff;
            val as u32
        }
        #[doc = "Cache misses since last performance counter start command."]
        #[inline(always)]
        pub const fn set_cachemisses(&mut self, val: u32) {
            self.0 = (self.0 & !(0x000f_ffff << 0usize)) | (((val as u32) & 0x000f_ffff) << 0usize);
        }
    }
    impl Default for Cachemisses {
        #[inline(always)]
        fn default() -> Cachemisses {
            Cachemisses(0)
        }
    }
    impl core::fmt::Debug for Cachemisses {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cachemisses")
                .field("cachemisses", &self.cachemisses())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cachemisses {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cachemisses {{ cachemisses: {=u32:?} }}", self.cachemisses())
        }
    }
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Invalidate Instruction Cache."]
        #[must_use]
        #[inline(always)]
        pub const fn invcache(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Invalidate Instruction Cache."]
        #[inline(always)]
        pub const fn set_invcache(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Start Performance Counters."]
        #[must_use]
        #[inline(always)]
        pub const fn startpc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Start Performance Counters."]
        #[inline(always)]
        pub const fn set_startpc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Stop Performance Counters."]
        #[must_use]
        #[inline(always)]
        pub const fn stoppc(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Stop Performance Counters."]
        #[inline(always)]
        pub const fn set_stoppc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("invcache", &self.invcache())
                .field("startpc", &self.startpc())
                .field("stoppc", &self.stoppc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ invcache: {=bool:?}, startpc: {=bool:?}, stoppc: {=bool:?} }}",
                self.invcache(),
                self.startpc(),
                self.stoppc()
            )
        }
    }
    #[doc = "Memory System Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Bus Fault Response Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn busfault(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Bus Fault Response Enable."]
        #[inline(always)]
        pub const fn set_busfault(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            f.debug_struct("Ctrl").field("busfault", &self.busfault()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ctrl {{ busfault: {=bool:?} }}", self.busfault())
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "Erase Done Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn erase(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Erase Done Interrupt Enable."]
        #[inline(always)]
        pub const fn set_erase(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Write Done Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn write(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Write Done Interrupt Enable."]
        #[inline(always)]
        pub const fn set_write(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Cache Hits Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn chof(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Cache Hits Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_chof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Cache Misses Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cmof(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Cache Misses Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_cmof(&mut self, val: bool) {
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
                .field("erase", &self.erase())
                .field("write", &self.write())
                .field("chof", &self.chof())
                .field("cmof", &self.cmof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ erase: {=bool:?}, write: {=bool:?}, chof: {=bool:?}, cmof: {=bool:?} }}",
                self.erase(),
                self.write(),
                self.chof(),
                self.cmof()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Erase Done Interrupt Read Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn erase(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Erase Done Interrupt Read Flag."]
        #[inline(always)]
        pub const fn set_erase(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Write Done Interrupt Read Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn write(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Write Done Interrupt Read Flag."]
        #[inline(always)]
        pub const fn set_write(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Cache Hits Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn chof(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Cache Hits Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_chof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Cache Misses Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cmof(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Cache Misses Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_cmof(&mut self, val: bool) {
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
                .field("erase", &self.erase())
                .field("write", &self.write())
                .field("chof", &self.chof())
                .field("cmof", &self.cmof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ erase: {=bool:?}, write: {=bool:?}, chof: {=bool:?}, cmof: {=bool:?} }}",
                self.erase(),
                self.write(),
                self.chof(),
                self.cmof()
            )
        }
    }
    #[doc = "Configuration Lock Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lock(pub u32);
    impl Lock {
        #[doc = "Configuration Lock."]
        #[must_use]
        #[inline(always)]
        pub const fn lockkey(&self) -> super::vals::LockLockkey {
            let val = (self.0 >> 0usize) & 0xffff;
            super::vals::LockLockkey::from_bits(val as u16)
        }
        #[doc = "Configuration Lock."]
        #[inline(always)]
        pub const fn set_lockkey(&mut self, val: super::vals::LockLockkey) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val.to_bits() as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Lock {
        #[inline(always)]
        fn default() -> Lock {
            Lock(0)
        }
    }
    impl core::fmt::Debug for Lock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lock").field("lockkey", &self.lockkey()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lock {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lock {{ lockkey: {:?} }}", self.lockkey())
        }
    }
    #[doc = "Mass Erase Lock Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Masslock(pub u32);
    impl Masslock {
        #[doc = "Mass Erase Lock."]
        #[must_use]
        #[inline(always)]
        pub const fn lockkey(&self) -> super::vals::MasslockLockkey {
            let val = (self.0 >> 0usize) & 0xffff;
            super::vals::MasslockLockkey::from_bits(val as u16)
        }
        #[doc = "Mass Erase Lock."]
        #[inline(always)]
        pub const fn set_lockkey(&mut self, val: super::vals::MasslockLockkey) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val.to_bits() as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Masslock {
        #[inline(always)]
        fn default() -> Masslock {
            Masslock(0)
        }
    }
    impl core::fmt::Debug for Masslock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Masslock").field("lockkey", &self.lockkey()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Masslock {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Masslock {{ lockkey: {:?} }}", self.lockkey())
        }
    }
    #[doc = "Read Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Readctrl(pub u32);
    impl Readctrl {
        #[doc = "Read Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Mode {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "Read Mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Mode) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Internal Flash Cache Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn ifcdis(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Internal Flash Cache Disable."]
        #[inline(always)]
        pub const fn set_ifcdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Automatic Invalidate Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn aidis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Automatic Invalidate Disable."]
        #[inline(always)]
        pub const fn set_aidis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Interrupt Context Cache Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn iccdis(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt Context Cache Disable."]
        #[inline(always)]
        pub const fn set_iccdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "External Bus Interface Cache Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn ebicdis(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "External Bus Interface Cache Disable."]
        #[inline(always)]
        pub const fn set_ebicdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "RAM Cache Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ramcen(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "RAM Cache Enable."]
        #[inline(always)]
        pub const fn set_ramcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Prefetch Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn prefetch(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Prefetch Mode."]
        #[inline(always)]
        pub const fn set_prefetch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Strategy for bus matrix."]
        #[must_use]
        #[inline(always)]
        pub const fn busstrategy(&self) -> super::vals::Busstrategy {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Busstrategy::from_bits(val as u8)
        }
        #[doc = "Strategy for bus matrix."]
        #[inline(always)]
        pub const fn set_busstrategy(&mut self, val: super::vals::Busstrategy) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
    }
    impl Default for Readctrl {
        #[inline(always)]
        fn default() -> Readctrl {
            Readctrl(0)
        }
    }
    impl core::fmt::Debug for Readctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Readctrl")
                .field("mode", &self.mode())
                .field("ifcdis", &self.ifcdis())
                .field("aidis", &self.aidis())
                .field("iccdis", &self.iccdis())
                .field("ebicdis", &self.ebicdis())
                .field("ramcen", &self.ramcen())
                .field("prefetch", &self.prefetch())
                .field("busstrategy", &self.busstrategy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Readctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Readctrl {{ mode: {:?}, ifcdis: {=bool:?}, aidis: {=bool:?}, iccdis: {=bool:?}, ebicdis: {=bool:?}, ramcen: {=bool:?}, prefetch: {=bool:?}, busstrategy: {:?} }}",
                self.mode(),
                self.ifcdis(),
                self.aidis(),
                self.iccdis(),
                self.ebicdis(),
                self.ramcen(),
                self.prefetch(),
                self.busstrategy()
            )
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Erase/Write Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn busy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Erase/Write Busy."]
        #[inline(always)]
        pub const fn set_busy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Access Locked."]
        #[must_use]
        #[inline(always)]
        pub const fn locked(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Access Locked."]
        #[inline(always)]
        pub const fn set_locked(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Invalid Write Address or Erase Page."]
        #[must_use]
        #[inline(always)]
        pub const fn invaddr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Invalid Write Address or Erase Page."]
        #[inline(always)]
        pub const fn set_invaddr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "WDATA Write Ready."]
        #[must_use]
        #[inline(always)]
        pub const fn wdataready(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "WDATA Write Ready."]
        #[inline(always)]
        pub const fn set_wdataready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Flash Write Word Timeout."]
        #[must_use]
        #[inline(always)]
        pub const fn wordtimeout(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Flash Write Word Timeout."]
        #[inline(always)]
        pub const fn set_wordtimeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "The Current Flash Erase Operation Aborted."]
        #[must_use]
        #[inline(always)]
        pub const fn eraseaborted(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "The Current Flash Erase Operation Aborted."]
        #[inline(always)]
        pub const fn set_eraseaborted(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Performance Counters Running."]
        #[must_use]
        #[inline(always)]
        pub const fn pcrunning(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Performance Counters Running."]
        #[inline(always)]
        pub const fn set_pcrunning(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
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
                .field("busy", &self.busy())
                .field("locked", &self.locked())
                .field("invaddr", &self.invaddr())
                .field("wdataready", &self.wdataready())
                .field("wordtimeout", &self.wordtimeout())
                .field("eraseaborted", &self.eraseaborted())
                .field("pcrunning", &self.pcrunning())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ busy: {=bool:?}, locked: {=bool:?}, invaddr: {=bool:?}, wdataready: {=bool:?}, wordtimeout: {=bool:?}, eraseaborted: {=bool:?}, pcrunning: {=bool:?} }}",
                self.busy(),
                self.locked(),
                self.invaddr(),
                self.wdataready(),
                self.wordtimeout(),
                self.eraseaborted(),
                self.pcrunning()
            )
        }
    }
    #[doc = "Flash Write and Erase Timebase."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timebase(pub u32);
    impl Timebase {
        #[doc = "Timebase used by MSC to time flash writes and erases."]
        #[must_use]
        #[inline(always)]
        pub const fn base(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Timebase used by MSC to time flash writes and erases."]
        #[inline(always)]
        pub const fn set_base(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Sets the timebase period."]
        #[must_use]
        #[inline(always)]
        pub const fn period(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Sets the timebase period."]
        #[inline(always)]
        pub const fn set_period(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Timebase {
        #[inline(always)]
        fn default() -> Timebase {
            Timebase(0)
        }
    }
    impl core::fmt::Debug for Timebase {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timebase")
                .field("base", &self.base())
                .field("period", &self.period())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timebase {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Timebase {{ base: {=u8:?}, period: {=bool:?} }}",
                self.base(),
                self.period()
            )
        }
    }
    #[doc = "Write Data Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wdata(pub u32);
    impl Wdata {
        #[doc = "Write Data."]
        #[must_use]
        #[inline(always)]
        pub const fn wdata(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Write Data."]
        #[inline(always)]
        pub const fn set_wdata(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Wdata {
        #[inline(always)]
        fn default() -> Wdata {
            Wdata(0)
        }
    }
    impl core::fmt::Debug for Wdata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wdata").field("wdata", &self.wdata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wdata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Wdata {{ wdata: {=u32:?} }}", self.wdata())
        }
    }
    #[doc = "Write Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Writecmd(pub u32);
    impl Writecmd {
        #[doc = "Load MSC_ADDRB into ADDR."]
        #[must_use]
        #[inline(always)]
        pub const fn laddrim(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Load MSC_ADDRB into ADDR."]
        #[inline(always)]
        pub const fn set_laddrim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Erase Page."]
        #[must_use]
        #[inline(always)]
        pub const fn erasepage(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Erase Page."]
        #[inline(always)]
        pub const fn set_erasepage(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "End Write Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn writeend(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "End Write Mode."]
        #[inline(always)]
        pub const fn set_writeend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Word Write-Once Trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn writeonce(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Word Write-Once Trigger."]
        #[inline(always)]
        pub const fn set_writeonce(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Word Write Sequence Trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn writetrig(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Word Write Sequence Trigger."]
        #[inline(always)]
        pub const fn set_writetrig(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Abort erase sequence."]
        #[must_use]
        #[inline(always)]
        pub const fn eraseabort(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Abort erase sequence."]
        #[inline(always)]
        pub const fn set_eraseabort(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Mass erase region 0."]
        #[must_use]
        #[inline(always)]
        pub const fn erasemain0(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Mass erase region 0."]
        #[inline(always)]
        pub const fn set_erasemain0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Mass erase region 1."]
        #[must_use]
        #[inline(always)]
        pub const fn erasemain1(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Mass erase region 1."]
        #[inline(always)]
        pub const fn set_erasemain1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Clear WDATA state."]
        #[must_use]
        #[inline(always)]
        pub const fn clearwdata(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Clear WDATA state."]
        #[inline(always)]
        pub const fn set_clearwdata(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
    }
    impl Default for Writecmd {
        #[inline(always)]
        fn default() -> Writecmd {
            Writecmd(0)
        }
    }
    impl core::fmt::Debug for Writecmd {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Writecmd")
                .field("laddrim", &self.laddrim())
                .field("erasepage", &self.erasepage())
                .field("writeend", &self.writeend())
                .field("writeonce", &self.writeonce())
                .field("writetrig", &self.writetrig())
                .field("eraseabort", &self.eraseabort())
                .field("erasemain0", &self.erasemain0())
                .field("erasemain1", &self.erasemain1())
                .field("clearwdata", &self.clearwdata())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Writecmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Writecmd {{ laddrim: {=bool:?}, erasepage: {=bool:?}, writeend: {=bool:?}, writeonce: {=bool:?}, writetrig: {=bool:?}, eraseabort: {=bool:?}, erasemain0: {=bool:?}, erasemain1: {=bool:?}, clearwdata: {=bool:?} }}",
                self.laddrim(),
                self.erasepage(),
                self.writeend(),
                self.writeonce(),
                self.writetrig(),
                self.eraseabort(),
                self.erasemain0(),
                self.erasemain1(),
                self.clearwdata()
            )
        }
    }
    #[doc = "Write Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Writectrl(pub u32);
    impl Writectrl {
        #[doc = "Enable Write/Erase Controller."]
        #[must_use]
        #[inline(always)]
        pub const fn wren(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable Write/Erase Controller."]
        #[inline(always)]
        pub const fn set_wren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Abort Page Erase on Interrupt."]
        #[must_use]
        #[inline(always)]
        pub const fn irqeraseabort(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Abort Page Erase on Interrupt."]
        #[inline(always)]
        pub const fn set_irqeraseabort(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Write two words at a time."]
        #[must_use]
        #[inline(always)]
        pub const fn wdouble(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Write two words at a time."]
        #[inline(always)]
        pub const fn set_wdouble(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Low-Power Erase."]
        #[must_use]
        #[inline(always)]
        pub const fn lpwrite(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Power Erase."]
        #[inline(always)]
        pub const fn set_lpwrite(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Low-Power Erase."]
        #[must_use]
        #[inline(always)]
        pub const fn lperase(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Low-Power Erase."]
        #[inline(always)]
        pub const fn set_lperase(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Read-While-Write Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rwwen(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Read-While-Write Enable."]
        #[inline(always)]
        pub const fn set_rwwen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Writectrl {
        #[inline(always)]
        fn default() -> Writectrl {
            Writectrl(0)
        }
    }
    impl core::fmt::Debug for Writectrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Writectrl")
                .field("wren", &self.wren())
                .field("irqeraseabort", &self.irqeraseabort())
                .field("wdouble", &self.wdouble())
                .field("lpwrite", &self.lpwrite())
                .field("lperase", &self.lperase())
                .field("rwwen", &self.rwwen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Writectrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Writectrl {{ wren: {=bool:?}, irqeraseabort: {=bool:?}, wdouble: {=bool:?}, lpwrite: {=bool:?}, lperase: {=bool:?}, rwwen: {=bool:?} }}",
                self.wren(),
                self.irqeraseabort(),
                self.wdouble(),
                self.lpwrite(),
                self.lperase(),
                self.rwwen()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Busstrategy {
        Cpu = 0x0,
        Dma = 0x01,
        Dmaem1 = 0x02,
        None = 0x03,
    }
    impl Busstrategy {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Busstrategy {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Busstrategy {
        #[inline(always)]
        fn from(val: u8) -> Busstrategy {
            Busstrategy::from_bits(val)
        }
    }
    impl From<Busstrategy> for u8 {
        #[inline(always)]
        fn from(val: Busstrategy) -> u8 {
            Busstrategy::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct LockLockkey(u16);
    impl LockLockkey {
        pub const Unlocked: Self = Self(0x0);
        pub const Locked: Self = Self(0x01);
        #[doc = "Write this key to unlock the registers. Any other value locks them."]
        pub const Unlock: Self = Self(0x1b71);
    }
    impl LockLockkey {
        pub const fn from_bits(val: u16) -> LockLockkey {
            Self(val & 0xffff)
        }
        pub const fn to_bits(self) -> u16 {
            self.0
        }
    }
    impl core::fmt::Debug for LockLockkey {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x0 => f.write_str("Unlocked"),
                0x01 => f.write_str("Locked"),
                0x1b71 => f.write_str("Unlock"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for LockLockkey {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x0 => defmt::write!(f, "Unlocked"),
                0x01 => defmt::write!(f, "Locked"),
                0x1b71 => defmt::write!(f, "Unlock"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u16> for LockLockkey {
        #[inline(always)]
        fn from(val: u16) -> LockLockkey {
            LockLockkey::from_bits(val)
        }
    }
    impl From<LockLockkey> for u16 {
        #[inline(always)]
        fn from(val: LockLockkey) -> u16 {
            LockLockkey::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct MasslockLockkey(u16);
    impl MasslockLockkey {
        #[doc = "Mass erase unlocked."]
        pub const Unlocked: Self = Self(0x0);
        #[doc = "Mass erase locked."]
        pub const Locked: Self = Self(0x01);
        #[doc = "Write this key to unlock the registers. Any other value locks them."]
        pub const Unlock: Self = Self(0x631a);
    }
    impl MasslockLockkey {
        pub const fn from_bits(val: u16) -> MasslockLockkey {
            Self(val & 0xffff)
        }
        pub const fn to_bits(self) -> u16 {
            self.0
        }
    }
    impl core::fmt::Debug for MasslockLockkey {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x0 => f.write_str("Unlocked"),
                0x01 => f.write_str("Locked"),
                0x631a => f.write_str("Unlock"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for MasslockLockkey {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x0 => defmt::write!(f, "Unlocked"),
                0x01 => defmt::write!(f, "Locked"),
                0x631a => defmt::write!(f, "Unlock"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u16> for MasslockLockkey {
        #[inline(always)]
        fn from(val: u16) -> MasslockLockkey {
            MasslockLockkey::from_bits(val)
        }
    }
    impl From<MasslockLockkey> for u16 {
        #[inline(always)]
        fn from(val: MasslockLockkey) -> u16 {
            MasslockLockkey::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode {
        #[doc = "Zero wait-states inserted in fetch or read transfers."]
        Ws0 = 0x0,
        #[doc = "One wait-state inserted for each fetch or read transfer. This mode is required for a core frequency above 16 MHz."]
        Ws1 = 0x01,
        #[doc = "Zero wait-states inserted with the Suppressed Conditional Branch Target Prefetch (SCBTP) function enabled. SCBTP saves energy by delaying the Cortex' conditional branch target prefetches until the conditional branch instruction is in the execute stage. When the instruction reaches this stage, the evaluation of the branch condition is completed and the core does not perform a speculative prefetch of both the branch target address and the next sequential address. With the SCBTP function enabled, one instruction fetch is saved for each branch not taken, with a negligible performance penalty."]
        Ws0scbtp = 0x02,
        #[doc = "One wait-state access with SCBTP enabled."]
        Ws1scbtp = 0x03,
        #[doc = "Two wait-states inserted for each fetch or read transfer. This mode is required for a core frequency above 32 MHz."]
        Ws2 = 0x04,
        #[doc = "Two wait-state access with SCBTP enabled."]
        Ws2scbtp = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode {
            unsafe { core::mem::transmute(val & 0x07) }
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
}
