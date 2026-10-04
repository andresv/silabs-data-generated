#[doc = "AES peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Aes {
    ptr: *mut u8,
}
unsafe impl Send for Aes {}
unsafe impl Sync for Aes {}
impl Aes {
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
    #[doc = "DATA Register."]
    #[inline(always)]
    pub const fn data(self) -> crate::common::Reg<regs::Data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "XORDATA Register."]
    #[inline(always)]
    pub const fn xordata(self) -> crate::common::Reg<regs::Xordata, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "KEY Low Register."]
    #[inline(always)]
    pub const fn keyla(self) -> crate::common::Reg<regs::Keyla, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "KEY Low Register."]
    #[inline(always)]
    pub const fn keylb(self) -> crate::common::Reg<regs::Keylb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "KEY Low Register."]
    #[inline(always)]
    pub const fn keylc(self) -> crate::common::Reg<regs::Keylc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "KEY Low Register."]
    #[inline(always)]
    pub const fn keyld(self) -> crate::common::Reg<regs::Keyld, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "KEY High Register."]
    #[inline(always)]
    pub const fn keyha(self) -> crate::common::Reg<regs::Keyha, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "KEY High Register."]
    #[inline(always)]
    pub const fn keyhb(self) -> crate::common::Reg<regs::Keyhb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "KEY High Register."]
    #[inline(always)]
    pub const fn keyhc(self) -> crate::common::Reg<regs::Keyhc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "KEY High Register."]
    #[inline(always)]
    pub const fn keyhd(self) -> crate::common::Reg<regs::Keyhd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
}
pub mod regs {
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Encryption/Decryption Start."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Encryption/Decryption Start."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Encryption/Decryption Stop."]
        #[must_use]
        #[inline(always)]
        pub const fn stop(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Encryption/Decryption Stop."]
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
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Decryption/Encryption Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn decrypt(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Decryption/Encryption Mode."]
        #[inline(always)]
        pub const fn set_decrypt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "AES-256 Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn aes256(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "AES-256 Mode."]
        #[inline(always)]
        pub const fn set_aes256(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Key Buffer Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn keybufen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Key Buffer Enable."]
        #[inline(always)]
        pub const fn set_keybufen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "AES_DATA Write Start."]
        #[must_use]
        #[inline(always)]
        pub const fn datastart(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "AES_DATA Write Start."]
        #[inline(always)]
        pub const fn set_datastart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "AES_XORDATA Write Start."]
        #[must_use]
        #[inline(always)]
        pub const fn xorstart(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "AES_XORDATA Write Start."]
        #[inline(always)]
        pub const fn set_xorstart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Configure byte order in data and key registers."]
        #[must_use]
        #[inline(always)]
        pub const fn byteorder(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Configure byte order in data and key registers."]
        #[inline(always)]
        pub const fn set_byteorder(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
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
                .field("decrypt", &self.decrypt())
                .field("aes256", &self.aes256())
                .field("keybufen", &self.keybufen())
                .field("datastart", &self.datastart())
                .field("xorstart", &self.xorstart())
                .field("byteorder", &self.byteorder())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ decrypt: {=bool:?}, aes256: {=bool:?}, keybufen: {=bool:?}, datastart: {=bool:?}, xorstart: {=bool:?}, byteorder: {=bool:?} }}",
                self.decrypt(),
                self.aes256(),
                self.keybufen(),
                self.datastart(),
                self.xorstart(),
                self.byteorder()
            )
        }
    }
    #[doc = "DATA Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Data(pub u32);
    impl Data {
        #[doc = "Data Access."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Data Access."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Data {
        #[inline(always)]
        fn default() -> Data {
            Data(0)
        }
    }
    impl core::fmt::Debug for Data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Data {{ data: {=u32:?} }}", self.data())
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "Encryption/Decryption Done Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn done(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Encryption/Decryption Done Interrupt Enable."]
        #[inline(always)]
        pub const fn set_done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            f.debug_struct("Ien").field("done", &self.done()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ien {{ done: {=bool:?} }}", self.done())
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Encryption/Decryption Done Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn done(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Encryption/Decryption Done Interrupt Flag."]
        #[inline(always)]
        pub const fn set_done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            f.debug_struct("If").field("done", &self.done()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "If {{ done: {=bool:?} }}", self.done())
        }
    }
    #[doc = "KEY High Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Keyha(pub u32);
    impl Keyha {
        #[doc = "Key High Access A."]
        #[must_use]
        #[inline(always)]
        pub const fn keyha(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Key High Access A."]
        #[inline(always)]
        pub const fn set_keyha(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Keyha {
        #[inline(always)]
        fn default() -> Keyha {
            Keyha(0)
        }
    }
    impl core::fmt::Debug for Keyha {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Keyha").field("keyha", &self.keyha()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Keyha {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Keyha {{ keyha: {=u32:?} }}", self.keyha())
        }
    }
    #[doc = "KEY High Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Keyhb(pub u32);
    impl Keyhb {
        #[doc = "Key High Access B."]
        #[must_use]
        #[inline(always)]
        pub const fn keyhb(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Key High Access B."]
        #[inline(always)]
        pub const fn set_keyhb(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Keyhb {
        #[inline(always)]
        fn default() -> Keyhb {
            Keyhb(0)
        }
    }
    impl core::fmt::Debug for Keyhb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Keyhb").field("keyhb", &self.keyhb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Keyhb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Keyhb {{ keyhb: {=u32:?} }}", self.keyhb())
        }
    }
    #[doc = "KEY High Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Keyhc(pub u32);
    impl Keyhc {
        #[doc = "Key High Access C."]
        #[must_use]
        #[inline(always)]
        pub const fn keyhc(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Key High Access C."]
        #[inline(always)]
        pub const fn set_keyhc(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Keyhc {
        #[inline(always)]
        fn default() -> Keyhc {
            Keyhc(0)
        }
    }
    impl core::fmt::Debug for Keyhc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Keyhc").field("keyhc", &self.keyhc()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Keyhc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Keyhc {{ keyhc: {=u32:?} }}", self.keyhc())
        }
    }
    #[doc = "KEY High Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Keyhd(pub u32);
    impl Keyhd {
        #[doc = "Key High Access D."]
        #[must_use]
        #[inline(always)]
        pub const fn keyhd(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Key High Access D."]
        #[inline(always)]
        pub const fn set_keyhd(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Keyhd {
        #[inline(always)]
        fn default() -> Keyhd {
            Keyhd(0)
        }
    }
    impl core::fmt::Debug for Keyhd {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Keyhd").field("keyhd", &self.keyhd()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Keyhd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Keyhd {{ keyhd: {=u32:?} }}", self.keyhd())
        }
    }
    #[doc = "KEY Low Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Keyla(pub u32);
    impl Keyla {
        #[doc = "Key Low Access A."]
        #[must_use]
        #[inline(always)]
        pub const fn keyla(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Key Low Access A."]
        #[inline(always)]
        pub const fn set_keyla(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Keyla {
        #[inline(always)]
        fn default() -> Keyla {
            Keyla(0)
        }
    }
    impl core::fmt::Debug for Keyla {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Keyla").field("keyla", &self.keyla()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Keyla {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Keyla {{ keyla: {=u32:?} }}", self.keyla())
        }
    }
    #[doc = "KEY Low Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Keylb(pub u32);
    impl Keylb {
        #[doc = "Key Low Access B."]
        #[must_use]
        #[inline(always)]
        pub const fn keylb(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Key Low Access B."]
        #[inline(always)]
        pub const fn set_keylb(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Keylb {
        #[inline(always)]
        fn default() -> Keylb {
            Keylb(0)
        }
    }
    impl core::fmt::Debug for Keylb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Keylb").field("keylb", &self.keylb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Keylb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Keylb {{ keylb: {=u32:?} }}", self.keylb())
        }
    }
    #[doc = "KEY Low Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Keylc(pub u32);
    impl Keylc {
        #[doc = "Key Low Access C."]
        #[must_use]
        #[inline(always)]
        pub const fn keylc(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Key Low Access C."]
        #[inline(always)]
        pub const fn set_keylc(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Keylc {
        #[inline(always)]
        fn default() -> Keylc {
            Keylc(0)
        }
    }
    impl core::fmt::Debug for Keylc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Keylc").field("keylc", &self.keylc()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Keylc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Keylc {{ keylc: {=u32:?} }}", self.keylc())
        }
    }
    #[doc = "KEY Low Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Keyld(pub u32);
    impl Keyld {
        #[doc = "Key Low Access D."]
        #[must_use]
        #[inline(always)]
        pub const fn keyld(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Key Low Access D."]
        #[inline(always)]
        pub const fn set_keyld(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Keyld {
        #[inline(always)]
        fn default() -> Keyld {
            Keyld(0)
        }
    }
    impl core::fmt::Debug for Keyld {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Keyld").field("keyld", &self.keyld()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Keyld {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Keyld {{ keyld: {=u32:?} }}", self.keyld())
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "AES Running."]
        #[must_use]
        #[inline(always)]
        pub const fn running(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "AES Running."]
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
    #[doc = "XORDATA Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Xordata(pub u32);
    impl Xordata {
        #[doc = "XOR Data Access."]
        #[must_use]
        #[inline(always)]
        pub const fn xordata(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "XOR Data Access."]
        #[inline(always)]
        pub const fn set_xordata(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Xordata {
        #[inline(always)]
        fn default() -> Xordata {
            Xordata(0)
        }
    }
    impl core::fmt::Debug for Xordata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Xordata").field("xordata", &self.xordata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Xordata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Xordata {{ xordata: {=u32:?} }}", self.xordata())
        }
    }
}
