#[doc = "EBI peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ebi {
    ptr: *mut u8,
}
unsafe impl Send for Ebi {}
unsafe impl Sync for Ebi {}
impl Ebi {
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
    #[doc = "Address Timing Register."]
    #[inline(always)]
    pub const fn addrtiming(self) -> crate::common::Reg<regs::Addrtiming, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Read Timing Register."]
    #[inline(always)]
    pub const fn rdtiming(self) -> crate::common::Reg<regs::Rdtiming, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Write Timing Register."]
    #[inline(always)]
    pub const fn wrtiming(self) -> crate::common::Reg<regs::Wrtiming, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Polarity Register."]
    #[inline(always)]
    pub const fn polarity(self) -> crate::common::Reg<regs::Polarity, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Address Timing Register 1."]
    #[inline(always)]
    pub const fn addrtiming1(self) -> crate::common::Reg<regs::Addrtiming1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Read Timing Register 1."]
    #[inline(always)]
    pub const fn rdtiming1(self) -> crate::common::Reg<regs::Rdtiming1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Write Timing Register 1."]
    #[inline(always)]
    pub const fn wrtiming1(self) -> crate::common::Reg<regs::Wrtiming1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Polarity Register 1."]
    #[inline(always)]
    pub const fn polarity1(self) -> crate::common::Reg<regs::Polarity1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Address Timing Register 2."]
    #[inline(always)]
    pub const fn addrtiming2(self) -> crate::common::Reg<regs::Addrtiming2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Read Timing Register 2."]
    #[inline(always)]
    pub const fn rdtiming2(self) -> crate::common::Reg<regs::Rdtiming2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Write Timing Register 2."]
    #[inline(always)]
    pub const fn wrtiming2(self) -> crate::common::Reg<regs::Wrtiming2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Polarity Register 2."]
    #[inline(always)]
    pub const fn polarity2(self) -> crate::common::Reg<regs::Polarity2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Address Timing Register 3."]
    #[inline(always)]
    pub const fn addrtiming3(self) -> crate::common::Reg<regs::Addrtiming3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Read Timing Register 3."]
    #[inline(always)]
    pub const fn rdtiming3(self) -> crate::common::Reg<regs::Rdtiming3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Write Timing Register 3."]
    #[inline(always)]
    pub const fn wrtiming3(self) -> crate::common::Reg<regs::Wrtiming3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Polarity Register 3."]
    #[inline(always)]
    pub const fn polarity3(self) -> crate::common::Reg<regs::Polarity3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Page Control Register."]
    #[inline(always)]
    pub const fn pagectrl(self) -> crate::common::Reg<regs::Pagectrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "NAND Control Register."]
    #[inline(always)]
    pub const fn nandctrl(self) -> crate::common::Reg<regs::Nandctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "ECC Parity register."]
    #[inline(always)]
    pub const fn eccparity(self) -> crate::common::Reg<regs::Eccparity, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "TFT Control Register."]
    #[inline(always)]
    pub const fn tftctrl(self) -> crate::common::Reg<regs::Tftctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "TFT Status Register."]
    #[inline(always)]
    pub const fn tftstatus(self) -> crate::common::Reg<regs::Tftstatus, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "TFT Frame Base Register."]
    #[inline(always)]
    pub const fn tftframebase(self) -> crate::common::Reg<regs::Tftframebase, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "TFT Stride Register."]
    #[inline(always)]
    pub const fn tftstride(self) -> crate::common::Reg<regs::Tftstride, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "TFT Size Register."]
    #[inline(always)]
    pub const fn tftsize(self) -> crate::common::Reg<regs::Tftsize, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "TFT Horizontal Porch Register."]
    #[inline(always)]
    pub const fn tfthporch(self) -> crate::common::Reg<regs::Tfthporch, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "TFT Vertical Porch Register."]
    #[inline(always)]
    pub const fn tftvporch(self) -> crate::common::Reg<regs::Tftvporch, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
    #[doc = "TFT Timing Register."]
    #[inline(always)]
    pub const fn tfttiming(self) -> crate::common::Reg<regs::Tfttiming, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "TFT Polarity Register."]
    #[inline(always)]
    pub const fn tftpolarity(self) -> crate::common::Reg<regs::Tftpolarity, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
    #[doc = "TFT Direct Drive Data Register."]
    #[inline(always)]
    pub const fn tftdd(self) -> crate::common::Reg<regs::Tftdd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "TFT Alpha Blending Register."]
    #[inline(always)]
    pub const fn tftalpha(self) -> crate::common::Reg<regs::Tftalpha, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "TFT Pixel 0 Register."]
    #[inline(always)]
    pub const fn tftpixel0(self) -> crate::common::Reg<regs::Tftpixel0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "TFT Pixel 1 Register."]
    #[inline(always)]
    pub const fn tftpixel1(self) -> crate::common::Reg<regs::Tftpixel1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x8cusize) as _) }
    }
    #[doc = "TFT Alpha Blending Result Pixel Register."]
    #[inline(always)]
    pub const fn tftpixel(self) -> crate::common::Reg<regs::Tftpixel, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "TFT Masking Register."]
    #[inline(always)]
    pub const fn tftmask(self) -> crate::common::Reg<regs::Tftmask, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x9cusize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa0usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa4usize) as _) }
    }
}
pub mod regs {
    #[doc = "Address Timing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Addrtiming(pub u32);
    impl Addrtiming {
        #[doc = "Address Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn addrsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Address Setup Time."]
        #[inline(always)]
        pub const fn set_addrsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Address Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn addrhold(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x03;
            val as u8
        }
        #[doc = "Address Hold Time."]
        #[inline(always)]
        pub const fn set_addrhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val as u32) & 0x03) << 8usize);
        }
        #[doc = "Half Cycle ALE Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfale(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle ALE Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfale(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for Addrtiming {
        #[inline(always)]
        fn default() -> Addrtiming {
            Addrtiming(0)
        }
    }
    impl core::fmt::Debug for Addrtiming {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Addrtiming")
                .field("addrsetup", &self.addrsetup())
                .field("addrhold", &self.addrhold())
                .field("halfale", &self.halfale())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Addrtiming {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Addrtiming {{ addrsetup: {=u8:?}, addrhold: {=u8:?}, halfale: {=bool:?} }}",
                self.addrsetup(),
                self.addrhold(),
                self.halfale()
            )
        }
    }
    #[doc = "Address Timing Register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Addrtiming1(pub u32);
    impl Addrtiming1 {
        #[doc = "Address Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn addrsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Address Setup Time."]
        #[inline(always)]
        pub const fn set_addrsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Address Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn addrhold(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x03;
            val as u8
        }
        #[doc = "Address Hold Time."]
        #[inline(always)]
        pub const fn set_addrhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val as u32) & 0x03) << 8usize);
        }
        #[doc = "Half Cycle ALE Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfale(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle ALE Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfale(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for Addrtiming1 {
        #[inline(always)]
        fn default() -> Addrtiming1 {
            Addrtiming1(0)
        }
    }
    impl core::fmt::Debug for Addrtiming1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Addrtiming1")
                .field("addrsetup", &self.addrsetup())
                .field("addrhold", &self.addrhold())
                .field("halfale", &self.halfale())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Addrtiming1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Addrtiming1 {{ addrsetup: {=u8:?}, addrhold: {=u8:?}, halfale: {=bool:?} }}",
                self.addrsetup(),
                self.addrhold(),
                self.halfale()
            )
        }
    }
    #[doc = "Address Timing Register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Addrtiming2(pub u32);
    impl Addrtiming2 {
        #[doc = "Address Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn addrsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Address Setup Time."]
        #[inline(always)]
        pub const fn set_addrsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Address Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn addrhold(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x03;
            val as u8
        }
        #[doc = "Address Hold Time."]
        #[inline(always)]
        pub const fn set_addrhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val as u32) & 0x03) << 8usize);
        }
        #[doc = "Half Cycle ALE Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfale(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle ALE Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfale(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for Addrtiming2 {
        #[inline(always)]
        fn default() -> Addrtiming2 {
            Addrtiming2(0)
        }
    }
    impl core::fmt::Debug for Addrtiming2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Addrtiming2")
                .field("addrsetup", &self.addrsetup())
                .field("addrhold", &self.addrhold())
                .field("halfale", &self.halfale())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Addrtiming2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Addrtiming2 {{ addrsetup: {=u8:?}, addrhold: {=u8:?}, halfale: {=bool:?} }}",
                self.addrsetup(),
                self.addrhold(),
                self.halfale()
            )
        }
    }
    #[doc = "Address Timing Register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Addrtiming3(pub u32);
    impl Addrtiming3 {
        #[doc = "Address Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn addrsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Address Setup Time."]
        #[inline(always)]
        pub const fn set_addrsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Address Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn addrhold(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x03;
            val as u8
        }
        #[doc = "Address Hold Time."]
        #[inline(always)]
        pub const fn set_addrhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val as u32) & 0x03) << 8usize);
        }
        #[doc = "Half Cycle ALE Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfale(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle ALE Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfale(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for Addrtiming3 {
        #[inline(always)]
        fn default() -> Addrtiming3 {
            Addrtiming3(0)
        }
    }
    impl core::fmt::Debug for Addrtiming3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Addrtiming3")
                .field("addrsetup", &self.addrsetup())
                .field("addrhold", &self.addrhold())
                .field("halfale", &self.halfale())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Addrtiming3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Addrtiming3 {{ addrsetup: {=u8:?}, addrhold: {=u8:?}, halfale: {=bool:?} }}",
                self.addrsetup(),
                self.addrhold(),
                self.halfale()
            )
        }
    }
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Error Correction Code Generation Start."]
        #[must_use]
        #[inline(always)]
        pub const fn eccstart(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Error Correction Code Generation Start."]
        #[inline(always)]
        pub const fn set_eccstart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Error Correction Code Generation Stop."]
        #[must_use]
        #[inline(always)]
        pub const fn eccstop(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Error Correction Code Generation Stop."]
        #[inline(always)]
        pub const fn set_eccstop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Error Correction Code Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn eccclear(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Error Correction Code Clear."]
        #[inline(always)]
        pub const fn set_eccclear(&mut self, val: bool) {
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
                .field("eccstart", &self.eccstart())
                .field("eccstop", &self.eccstop())
                .field("eccclear", &self.eccclear())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ eccstart: {=bool:?}, eccstop: {=bool:?}, eccclear: {=bool:?} }}",
                self.eccstart(),
                self.eccstop(),
                self.eccclear()
            )
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Mode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "Mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Mode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Mode 1."]
        #[must_use]
        #[inline(always)]
        pub const fn mode1(&self) -> super::vals::Mode1 {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Mode1::from_bits(val as u8)
        }
        #[doc = "Mode 1."]
        #[inline(always)]
        pub const fn set_mode1(&mut self, val: super::vals::Mode1) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Mode 2."]
        #[must_use]
        #[inline(always)]
        pub const fn mode2(&self) -> super::vals::Mode2 {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Mode2::from_bits(val as u8)
        }
        #[doc = "Mode 2."]
        #[inline(always)]
        pub const fn set_mode2(&mut self, val: super::vals::Mode2) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Mode 3."]
        #[must_use]
        #[inline(always)]
        pub const fn mode3(&self) -> super::vals::Mode3 {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Mode3::from_bits(val as u8)
        }
        #[doc = "Mode 3."]
        #[inline(always)]
        pub const fn set_mode3(&mut self, val: super::vals::Mode3) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "Bank 0 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bank0en(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 0 Enable."]
        #[inline(always)]
        pub const fn set_bank0en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Bank 1 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bank1en(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 Enable."]
        #[inline(always)]
        pub const fn set_bank1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Bank 2 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bank2en(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 2 Enable."]
        #[inline(always)]
        pub const fn set_bank2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Bank 3 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bank3en(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 3 Enable."]
        #[inline(always)]
        pub const fn set_bank3en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "No idle cycle insertion on bank 0."]
        #[must_use]
        #[inline(always)]
        pub const fn noidle(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "No idle cycle insertion on bank 0."]
        #[inline(always)]
        pub const fn set_noidle(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "No idle cycle insertion on bank 1."]
        #[must_use]
        #[inline(always)]
        pub const fn noidle1(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "No idle cycle insertion on bank 1."]
        #[inline(always)]
        pub const fn set_noidle1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "No idle cycle insertion on bank 2."]
        #[must_use]
        #[inline(always)]
        pub const fn noidle2(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "No idle cycle insertion on bank 2."]
        #[inline(always)]
        pub const fn set_noidle2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "No idle cycle insertion on bank 3."]
        #[must_use]
        #[inline(always)]
        pub const fn noidle3(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "No idle cycle insertion on bank 3."]
        #[inline(always)]
        pub const fn set_noidle3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "ARDY Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ardyen(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Enable."]
        #[inline(always)]
        pub const fn set_ardyen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "ARDY Timeout Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn ardytodis(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Timeout Disable."]
        #[inline(always)]
        pub const fn set_ardytodis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "ARDY Enable for bank 1."]
        #[must_use]
        #[inline(always)]
        pub const fn ardy1en(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Enable for bank 1."]
        #[inline(always)]
        pub const fn set_ardy1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ARDY Timeout Disable for bank 1."]
        #[must_use]
        #[inline(always)]
        pub const fn ardyto1dis(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Timeout Disable for bank 1."]
        #[inline(always)]
        pub const fn set_ardyto1dis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "ARDY Enable for bank 2."]
        #[must_use]
        #[inline(always)]
        pub const fn ardy2en(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Enable for bank 2."]
        #[inline(always)]
        pub const fn set_ardy2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "ARDY Timeout Disable for bank 2."]
        #[must_use]
        #[inline(always)]
        pub const fn ardyto2dis(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Timeout Disable for bank 2."]
        #[inline(always)]
        pub const fn set_ardyto2dis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "ARDY Enable for bank 3."]
        #[must_use]
        #[inline(always)]
        pub const fn ardy3en(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Enable for bank 3."]
        #[inline(always)]
        pub const fn set_ardy3en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "ARDY Timeout Disable for bank 3."]
        #[must_use]
        #[inline(always)]
        pub const fn ardyto3dis(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Timeout Disable for bank 3."]
        #[inline(always)]
        pub const fn set_ardyto3dis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Byte Lane Enable for bank 0."]
        #[must_use]
        #[inline(always)]
        pub const fn bl(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Byte Lane Enable for bank 0."]
        #[inline(always)]
        pub const fn set_bl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Byte Lane Enable for bank 1."]
        #[must_use]
        #[inline(always)]
        pub const fn bl1(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Byte Lane Enable for bank 1."]
        #[inline(always)]
        pub const fn set_bl1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Byte Lane Enable for bank 2."]
        #[must_use]
        #[inline(always)]
        pub const fn bl2(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Byte Lane Enable for bank 2."]
        #[inline(always)]
        pub const fn set_bl2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Byte Lane Enable for bank 3."]
        #[must_use]
        #[inline(always)]
        pub const fn bl3(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Byte Lane Enable for bank 3."]
        #[inline(always)]
        pub const fn set_bl3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Individual Timing Set, Line Polarity and Mode Definition Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn its(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Individual Timing Set, Line Polarity and Mode Definition Enable."]
        #[inline(always)]
        pub const fn set_its(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Alternative Address Map Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn altmap(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Alternative Address Map Enable."]
        #[inline(always)]
        pub const fn set_altmap(&mut self, val: bool) {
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
                .field("mode", &self.mode())
                .field("mode1", &self.mode1())
                .field("mode2", &self.mode2())
                .field("mode3", &self.mode3())
                .field("bank0en", &self.bank0en())
                .field("bank1en", &self.bank1en())
                .field("bank2en", &self.bank2en())
                .field("bank3en", &self.bank3en())
                .field("noidle", &self.noidle())
                .field("noidle1", &self.noidle1())
                .field("noidle2", &self.noidle2())
                .field("noidle3", &self.noidle3())
                .field("ardyen", &self.ardyen())
                .field("ardytodis", &self.ardytodis())
                .field("ardy1en", &self.ardy1en())
                .field("ardyto1dis", &self.ardyto1dis())
                .field("ardy2en", &self.ardy2en())
                .field("ardyto2dis", &self.ardyto2dis())
                .field("ardy3en", &self.ardy3en())
                .field("ardyto3dis", &self.ardyto3dis())
                .field("bl", &self.bl())
                .field("bl1", &self.bl1())
                .field("bl2", &self.bl2())
                .field("bl3", &self.bl3())
                .field("its", &self.its())
                .field("altmap", &self.altmap())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ mode: {:?}, mode1: {:?}, mode2: {:?}, mode3: {:?}, bank0en: {=bool:?}, bank1en: {=bool:?}, bank2en: {=bool:?}, bank3en: {=bool:?}, noidle: {=bool:?}, noidle1: {=bool:?}, noidle2: {=bool:?}, noidle3: {=bool:?}, ardyen: {=bool:?}, ardytodis: {=bool:?}, ardy1en: {=bool:?}, ardyto1dis: {=bool:?}, ardy2en: {=bool:?}, ardyto2dis: {=bool:?}, ardy3en: {=bool:?}, ardyto3dis: {=bool:?}, bl: {=bool:?}, bl1: {=bool:?}, bl2: {=bool:?}, bl3: {=bool:?}, its: {=bool:?}, altmap: {=bool:?} }}",
                self.mode(),
                self.mode1(),
                self.mode2(),
                self.mode3(),
                self.bank0en(),
                self.bank1en(),
                self.bank2en(),
                self.bank3en(),
                self.noidle(),
                self.noidle1(),
                self.noidle2(),
                self.noidle3(),
                self.ardyen(),
                self.ardytodis(),
                self.ardy1en(),
                self.ardyto1dis(),
                self.ardy2en(),
                self.ardyto2dis(),
                self.ardy3en(),
                self.ardyto3dis(),
                self.bl(),
                self.bl1(),
                self.bl2(),
                self.bl3(),
                self.its(),
                self.altmap()
            )
        }
    }
    #[doc = "ECC Parity register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Eccparity(pub u32);
    impl Eccparity {
        #[doc = "ECC Parity Data."]
        #[must_use]
        #[inline(always)]
        pub const fn eccparity(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "ECC Parity Data."]
        #[inline(always)]
        pub const fn set_eccparity(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Eccparity {
        #[inline(always)]
        fn default() -> Eccparity {
            Eccparity(0)
        }
    }
    impl core::fmt::Debug for Eccparity {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Eccparity")
                .field("eccparity", &self.eccparity())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Eccparity {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Eccparity {{ eccparity: {=u32:?} }}", self.eccparity())
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "Vertical Sync Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vsync(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical Sync Interrupt Enable."]
        #[inline(always)]
        pub const fn set_vsync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Horizontal Sync Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hsync(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Horizontal Sync Interrupt Enable."]
        #[inline(always)]
        pub const fn set_hsync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Vertical Back Porch Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vbporch(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical Back Porch Interrupt Enable."]
        #[inline(always)]
        pub const fn set_vbporch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Vertical Front Porch Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vfporch(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical Front Porch Interrupt Enable."]
        #[inline(always)]
        pub const fn set_vfporch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Direct Drive Data Empty Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ddempty(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Direct Drive Data Empty Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ddempty(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Direct Drive Jitter Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ddjit(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Direct Drive Jitter Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ddjit(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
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
                .field("vsync", &self.vsync())
                .field("hsync", &self.hsync())
                .field("vbporch", &self.vbporch())
                .field("vfporch", &self.vfporch())
                .field("ddempty", &self.ddempty())
                .field("ddjit", &self.ddjit())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ vsync: {=bool:?}, hsync: {=bool:?}, vbporch: {=bool:?}, vfporch: {=bool:?}, ddempty: {=bool:?}, ddjit: {=bool:?} }}",
                self.vsync(),
                self.hsync(),
                self.vbporch(),
                self.vfporch(),
                self.ddempty(),
                self.ddjit()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Vertical Sync Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn vsync(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical Sync Interrupt Flag."]
        #[inline(always)]
        pub const fn set_vsync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Horizontal Sync Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn hsync(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Horizontal Sync Interrupt Flag."]
        #[inline(always)]
        pub const fn set_hsync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Vertical Back Porch Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn vbporch(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical Back Porch Interrupt Flag."]
        #[inline(always)]
        pub const fn set_vbporch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Vertical Front Porch Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn vfporch(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Vertical Front Porch Interrupt Flag."]
        #[inline(always)]
        pub const fn set_vfporch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Direct Drive Data Empty Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ddempty(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Direct Drive Data Empty Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ddempty(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Direct Drive Jitter Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ddjit(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Direct Drive Jitter Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ddjit(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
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
                .field("vsync", &self.vsync())
                .field("hsync", &self.hsync())
                .field("vbporch", &self.vbporch())
                .field("vfporch", &self.vfporch())
                .field("ddempty", &self.ddempty())
                .field("ddjit", &self.ddjit())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ vsync: {=bool:?}, hsync: {=bool:?}, vbporch: {=bool:?}, vfporch: {=bool:?}, ddempty: {=bool:?}, ddjit: {=bool:?} }}",
                self.vsync(),
                self.hsync(),
                self.vbporch(),
                self.vfporch(),
                self.ddempty(),
                self.ddjit()
            )
        }
    }
    #[doc = "NAND Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nandctrl(pub u32);
    impl Nandctrl {
        #[doc = "NAND Flash control enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "NAND Flash control enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "NAND Flash Bank."]
        #[must_use]
        #[inline(always)]
        pub const fn banksel(&self) -> super::vals::NandctrlBanksel {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::NandctrlBanksel::from_bits(val as u8)
        }
        #[doc = "NAND Flash Bank."]
        #[inline(always)]
        pub const fn set_banksel(&mut self, val: super::vals::NandctrlBanksel) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
    }
    impl Default for Nandctrl {
        #[inline(always)]
        fn default() -> Nandctrl {
            Nandctrl(0)
        }
    }
    impl core::fmt::Debug for Nandctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Nandctrl")
                .field("en", &self.en())
                .field("banksel", &self.banksel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Nandctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Nandctrl {{ en: {=bool:?}, banksel: {:?} }}",
                self.en(),
                self.banksel()
            )
        }
    }
    #[doc = "Page Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pagectrl(pub u32);
    impl Pagectrl {
        #[doc = "Page Length."]
        #[must_use]
        #[inline(always)]
        pub const fn pagelen(&self) -> super::vals::Pagelen {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Pagelen::from_bits(val as u8)
        }
        #[doc = "Page Length."]
        #[inline(always)]
        pub const fn set_pagelen(&mut self, val: super::vals::Pagelen) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Intrapage hit only on incremental addresses."]
        #[must_use]
        #[inline(always)]
        pub const fn inchit(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Intrapage hit only on incremental addresses."]
        #[inline(always)]
        pub const fn set_inchit(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Page Read Access Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdpa(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x07;
            val as u8
        }
        #[doc = "Page Read Access Time."]
        #[inline(always)]
        pub const fn set_rdpa(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val as u32) & 0x07) << 8usize);
        }
        #[doc = "Maximum Page Open Time."]
        #[must_use]
        #[inline(always)]
        pub const fn keepopen(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x7f;
            val as u8
        }
        #[doc = "Maximum Page Open Time."]
        #[inline(always)]
        pub const fn set_keepopen(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 20usize)) | (((val as u32) & 0x7f) << 20usize);
        }
    }
    impl Default for Pagectrl {
        #[inline(always)]
        fn default() -> Pagectrl {
            Pagectrl(0)
        }
    }
    impl core::fmt::Debug for Pagectrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pagectrl")
                .field("pagelen", &self.pagelen())
                .field("inchit", &self.inchit())
                .field("rdpa", &self.rdpa())
                .field("keepopen", &self.keepopen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pagectrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pagectrl {{ pagelen: {:?}, inchit: {=bool:?}, rdpa: {=u8:?}, keepopen: {=u8:?} }}",
                self.pagelen(),
                self.inchit(),
                self.rdpa(),
                self.keepopen()
            )
        }
    }
    #[doc = "Polarity Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Polarity(pub u32);
    impl Polarity {
        #[doc = "Chip Select Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn cspol(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Chip Select Polarity."]
        #[inline(always)]
        pub const fn set_cspol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Read Enable Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn repol(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Read Enable Polarity."]
        #[inline(always)]
        pub const fn set_repol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Write Enable Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn wepol(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Write Enable Polarity."]
        #[inline(always)]
        pub const fn set_wepol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Address Latch Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn alepol(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Address Latch Polarity."]
        #[inline(always)]
        pub const fn set_alepol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "ARDY Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn ardypol(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Polarity."]
        #[inline(always)]
        pub const fn set_ardypol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "BL Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn blpol(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "BL Polarity."]
        #[inline(always)]
        pub const fn set_blpol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Polarity {
        #[inline(always)]
        fn default() -> Polarity {
            Polarity(0)
        }
    }
    impl core::fmt::Debug for Polarity {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Polarity")
                .field("cspol", &self.cspol())
                .field("repol", &self.repol())
                .field("wepol", &self.wepol())
                .field("alepol", &self.alepol())
                .field("ardypol", &self.ardypol())
                .field("blpol", &self.blpol())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Polarity {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Polarity {{ cspol: {=bool:?}, repol: {=bool:?}, wepol: {=bool:?}, alepol: {=bool:?}, ardypol: {=bool:?}, blpol: {=bool:?} }}",
                self.cspol(),
                self.repol(),
                self.wepol(),
                self.alepol(),
                self.ardypol(),
                self.blpol()
            )
        }
    }
    #[doc = "Polarity Register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Polarity1(pub u32);
    impl Polarity1 {
        #[doc = "Chip Select Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn cspol(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Chip Select Polarity."]
        #[inline(always)]
        pub const fn set_cspol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Read Enable Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn repol(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Read Enable Polarity."]
        #[inline(always)]
        pub const fn set_repol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Write Enable Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn wepol(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Write Enable Polarity."]
        #[inline(always)]
        pub const fn set_wepol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Address Latch Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn alepol(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Address Latch Polarity."]
        #[inline(always)]
        pub const fn set_alepol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "ARDY Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn ardypol(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Polarity."]
        #[inline(always)]
        pub const fn set_ardypol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "BL Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn blpol(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "BL Polarity."]
        #[inline(always)]
        pub const fn set_blpol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Polarity1 {
        #[inline(always)]
        fn default() -> Polarity1 {
            Polarity1(0)
        }
    }
    impl core::fmt::Debug for Polarity1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Polarity1")
                .field("cspol", &self.cspol())
                .field("repol", &self.repol())
                .field("wepol", &self.wepol())
                .field("alepol", &self.alepol())
                .field("ardypol", &self.ardypol())
                .field("blpol", &self.blpol())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Polarity1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Polarity1 {{ cspol: {=bool:?}, repol: {=bool:?}, wepol: {=bool:?}, alepol: {=bool:?}, ardypol: {=bool:?}, blpol: {=bool:?} }}",
                self.cspol(),
                self.repol(),
                self.wepol(),
                self.alepol(),
                self.ardypol(),
                self.blpol()
            )
        }
    }
    #[doc = "Polarity Register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Polarity2(pub u32);
    impl Polarity2 {
        #[doc = "Chip Select Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn cspol(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Chip Select Polarity."]
        #[inline(always)]
        pub const fn set_cspol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Read Enable Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn repol(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Read Enable Polarity."]
        #[inline(always)]
        pub const fn set_repol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Write Enable Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn wepol(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Write Enable Polarity."]
        #[inline(always)]
        pub const fn set_wepol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Address Latch Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn alepol(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Address Latch Polarity."]
        #[inline(always)]
        pub const fn set_alepol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "ARDY Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn ardypol(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Polarity."]
        #[inline(always)]
        pub const fn set_ardypol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "BL Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn blpol(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "BL Polarity."]
        #[inline(always)]
        pub const fn set_blpol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Polarity2 {
        #[inline(always)]
        fn default() -> Polarity2 {
            Polarity2(0)
        }
    }
    impl core::fmt::Debug for Polarity2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Polarity2")
                .field("cspol", &self.cspol())
                .field("repol", &self.repol())
                .field("wepol", &self.wepol())
                .field("alepol", &self.alepol())
                .field("ardypol", &self.ardypol())
                .field("blpol", &self.blpol())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Polarity2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Polarity2 {{ cspol: {=bool:?}, repol: {=bool:?}, wepol: {=bool:?}, alepol: {=bool:?}, ardypol: {=bool:?}, blpol: {=bool:?} }}",
                self.cspol(),
                self.repol(),
                self.wepol(),
                self.alepol(),
                self.ardypol(),
                self.blpol()
            )
        }
    }
    #[doc = "Polarity Register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Polarity3(pub u32);
    impl Polarity3 {
        #[doc = "Chip Select Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn cspol(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Chip Select Polarity."]
        #[inline(always)]
        pub const fn set_cspol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Read Enable Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn repol(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Read Enable Polarity."]
        #[inline(always)]
        pub const fn set_repol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Write Enable Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn wepol(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Write Enable Polarity."]
        #[inline(always)]
        pub const fn set_wepol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Address Latch Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn alepol(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Address Latch Polarity."]
        #[inline(always)]
        pub const fn set_alepol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "ARDY Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn ardypol(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ARDY Polarity."]
        #[inline(always)]
        pub const fn set_ardypol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "BL Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn blpol(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "BL Polarity."]
        #[inline(always)]
        pub const fn set_blpol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Polarity3 {
        #[inline(always)]
        fn default() -> Polarity3 {
            Polarity3(0)
        }
    }
    impl core::fmt::Debug for Polarity3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Polarity3")
                .field("cspol", &self.cspol())
                .field("repol", &self.repol())
                .field("wepol", &self.wepol())
                .field("alepol", &self.alepol())
                .field("ardypol", &self.ardypol())
                .field("blpol", &self.blpol())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Polarity3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Polarity3 {{ cspol: {=bool:?}, repol: {=bool:?}, wepol: {=bool:?}, alepol: {=bool:?}, ardypol: {=bool:?}, blpol: {=bool:?} }}",
                self.cspol(),
                self.repol(),
                self.wepol(),
                self.alepol(),
                self.ardypol(),
                self.blpol()
            )
        }
    }
    #[doc = "Read Timing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rdtiming(pub u32);
    impl Rdtiming {
        #[doc = "Read Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Read Setup Time."]
        #[inline(always)]
        pub const fn set_rdsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Read Strobe Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdstrb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Read Strobe Time."]
        #[inline(always)]
        pub const fn set_rdstrb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Read Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdhold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x03;
            val as u8
        }
        #[doc = "Read Hold Time."]
        #[inline(always)]
        pub const fn set_rdhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
        }
        #[doc = "Half Cycle REn Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfre(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle REn Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfre(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Prefetch Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prefetch(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Prefetch Enable."]
        #[inline(always)]
        pub const fn set_prefetch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Page Mode Access Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pagemode(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Page Mode Access Enable."]
        #[inline(always)]
        pub const fn set_pagemode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Rdtiming {
        #[inline(always)]
        fn default() -> Rdtiming {
            Rdtiming(0)
        }
    }
    impl core::fmt::Debug for Rdtiming {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rdtiming")
                .field("rdsetup", &self.rdsetup())
                .field("rdstrb", &self.rdstrb())
                .field("rdhold", &self.rdhold())
                .field("halfre", &self.halfre())
                .field("prefetch", &self.prefetch())
                .field("pagemode", &self.pagemode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rdtiming {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rdtiming {{ rdsetup: {=u8:?}, rdstrb: {=u8:?}, rdhold: {=u8:?}, halfre: {=bool:?}, prefetch: {=bool:?}, pagemode: {=bool:?} }}",
                self.rdsetup(),
                self.rdstrb(),
                self.rdhold(),
                self.halfre(),
                self.prefetch(),
                self.pagemode()
            )
        }
    }
    #[doc = "Read Timing Register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rdtiming1(pub u32);
    impl Rdtiming1 {
        #[doc = "Read Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Read Setup Time."]
        #[inline(always)]
        pub const fn set_rdsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Read Strobe Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdstrb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Read Strobe Time."]
        #[inline(always)]
        pub const fn set_rdstrb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Read Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdhold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x03;
            val as u8
        }
        #[doc = "Read Hold Time."]
        #[inline(always)]
        pub const fn set_rdhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
        }
        #[doc = "Half Cycle REn Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfre(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle REn Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfre(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Prefetch Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prefetch(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Prefetch Enable."]
        #[inline(always)]
        pub const fn set_prefetch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Page Mode Access Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pagemode(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Page Mode Access Enable."]
        #[inline(always)]
        pub const fn set_pagemode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Rdtiming1 {
        #[inline(always)]
        fn default() -> Rdtiming1 {
            Rdtiming1(0)
        }
    }
    impl core::fmt::Debug for Rdtiming1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rdtiming1")
                .field("rdsetup", &self.rdsetup())
                .field("rdstrb", &self.rdstrb())
                .field("rdhold", &self.rdhold())
                .field("halfre", &self.halfre())
                .field("prefetch", &self.prefetch())
                .field("pagemode", &self.pagemode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rdtiming1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rdtiming1 {{ rdsetup: {=u8:?}, rdstrb: {=u8:?}, rdhold: {=u8:?}, halfre: {=bool:?}, prefetch: {=bool:?}, pagemode: {=bool:?} }}",
                self.rdsetup(),
                self.rdstrb(),
                self.rdhold(),
                self.halfre(),
                self.prefetch(),
                self.pagemode()
            )
        }
    }
    #[doc = "Read Timing Register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rdtiming2(pub u32);
    impl Rdtiming2 {
        #[doc = "Read Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Read Setup Time."]
        #[inline(always)]
        pub const fn set_rdsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Read Strobe Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdstrb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Read Strobe Time."]
        #[inline(always)]
        pub const fn set_rdstrb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Read Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdhold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x03;
            val as u8
        }
        #[doc = "Read Hold Time."]
        #[inline(always)]
        pub const fn set_rdhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
        }
        #[doc = "Half Cycle REn Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfre(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle REn Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfre(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Prefetch Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prefetch(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Prefetch Enable."]
        #[inline(always)]
        pub const fn set_prefetch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Page Mode Access Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pagemode(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Page Mode Access Enable."]
        #[inline(always)]
        pub const fn set_pagemode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Rdtiming2 {
        #[inline(always)]
        fn default() -> Rdtiming2 {
            Rdtiming2(0)
        }
    }
    impl core::fmt::Debug for Rdtiming2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rdtiming2")
                .field("rdsetup", &self.rdsetup())
                .field("rdstrb", &self.rdstrb())
                .field("rdhold", &self.rdhold())
                .field("halfre", &self.halfre())
                .field("prefetch", &self.prefetch())
                .field("pagemode", &self.pagemode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rdtiming2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rdtiming2 {{ rdsetup: {=u8:?}, rdstrb: {=u8:?}, rdhold: {=u8:?}, halfre: {=bool:?}, prefetch: {=bool:?}, pagemode: {=bool:?} }}",
                self.rdsetup(),
                self.rdstrb(),
                self.rdhold(),
                self.halfre(),
                self.prefetch(),
                self.pagemode()
            )
        }
    }
    #[doc = "Read Timing Register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rdtiming3(pub u32);
    impl Rdtiming3 {
        #[doc = "Read Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Read Setup Time."]
        #[inline(always)]
        pub const fn set_rdsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Read Strobe Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdstrb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Read Strobe Time."]
        #[inline(always)]
        pub const fn set_rdstrb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Read Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn rdhold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x03;
            val as u8
        }
        #[doc = "Read Hold Time."]
        #[inline(always)]
        pub const fn set_rdhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
        }
        #[doc = "Half Cycle REn Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfre(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle REn Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfre(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Prefetch Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prefetch(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Prefetch Enable."]
        #[inline(always)]
        pub const fn set_prefetch(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Page Mode Access Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pagemode(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Page Mode Access Enable."]
        #[inline(always)]
        pub const fn set_pagemode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Rdtiming3 {
        #[inline(always)]
        fn default() -> Rdtiming3 {
            Rdtiming3(0)
        }
    }
    impl core::fmt::Debug for Rdtiming3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rdtiming3")
                .field("rdsetup", &self.rdsetup())
                .field("rdstrb", &self.rdstrb())
                .field("rdhold", &self.rdhold())
                .field("halfre", &self.halfre())
                .field("prefetch", &self.prefetch())
                .field("pagemode", &self.pagemode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rdtiming3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rdtiming3 {{ rdsetup: {=u8:?}, rdstrb: {=u8:?}, rdhold: {=u8:?}, halfre: {=bool:?}, prefetch: {=bool:?}, pagemode: {=bool:?} }}",
                self.rdsetup(),
                self.rdstrb(),
                self.rdhold(),
                self.halfre(),
                self.prefetch(),
                self.pagemode()
            )
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "EBI Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ebipen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "EBI Pin Enable."]
        #[inline(always)]
        pub const fn set_ebipen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "EBI_CS0 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cs0pen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_CS0 Pin Enable."]
        #[inline(always)]
        pub const fn set_cs0pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "EBI_CS1 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cs1pen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_CS1 Pin Enable."]
        #[inline(always)]
        pub const fn set_cs1pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "EBI_CS2 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cs2pen(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_CS2 Pin Enable."]
        #[inline(always)]
        pub const fn set_cs2pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "EBI_CS3 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cs3pen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_CS3 Pin Enable."]
        #[inline(always)]
        pub const fn set_cs3pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "EBI_ALE Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn alepen(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_ALE Pin Enable."]
        #[inline(always)]
        pub const fn set_alepen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "EBI_ARDY Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ardypen(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_ARDY Pin Enable."]
        #[inline(always)]
        pub const fn set_ardypen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "EBI_BL\\[1:0\\] Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn blpen(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_BL\\[1:0\\] Pin Enable."]
        #[inline(always)]
        pub const fn set_blpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "NANDRE and NANDWE Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn nandpen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "NANDRE and NANDWE Pin Enable."]
        #[inline(always)]
        pub const fn set_nandpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Sets the lower bound for EBI_A enabling."]
        #[must_use]
        #[inline(always)]
        pub const fn alb(&self) -> super::vals::Alb {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Alb::from_bits(val as u8)
        }
        #[doc = "Sets the lower bound for EBI_A enabling."]
        #[inline(always)]
        pub const fn set_alb(&mut self, val: super::vals::Alb) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "EBI_A Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn apen(&self) -> super::vals::Apen {
            let val = (self.0 >> 18usize) & 0x1f;
            super::vals::Apen::from_bits(val as u8)
        }
        #[doc = "EBI_A Pin Enable."]
        #[inline(always)]
        pub const fn set_apen(&mut self, val: super::vals::Apen) {
            self.0 = (self.0 & !(0x1f << 18usize)) | (((val.to_bits() as u32) & 0x1f) << 18usize);
        }
        #[doc = "EBI_TFT Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tftpen(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_TFT Pin Enable."]
        #[inline(always)]
        pub const fn set_tftpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "EBI_DATAEN Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dataenpen(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_DATAEN Pin Enable."]
        #[inline(always)]
        pub const fn set_dataenpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "EBI_CSTFT Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cstftpen(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_CSTFT Pin Enable."]
        #[inline(always)]
        pub const fn set_cstftpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "I/O Location."]
        #[must_use]
        #[inline(always)]
        pub const fn location(&self) -> super::vals::Location {
            let val = (self.0 >> 28usize) & 0x07;
            super::vals::Location::from_bits(val as u8)
        }
        #[doc = "I/O Location."]
        #[inline(always)]
        pub const fn set_location(&mut self, val: super::vals::Location) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val.to_bits() as u32) & 0x07) << 28usize);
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
                .field("ebipen", &self.ebipen())
                .field("cs0pen", &self.cs0pen())
                .field("cs1pen", &self.cs1pen())
                .field("cs2pen", &self.cs2pen())
                .field("cs3pen", &self.cs3pen())
                .field("alepen", &self.alepen())
                .field("ardypen", &self.ardypen())
                .field("blpen", &self.blpen())
                .field("nandpen", &self.nandpen())
                .field("alb", &self.alb())
                .field("apen", &self.apen())
                .field("tftpen", &self.tftpen())
                .field("dataenpen", &self.dataenpen())
                .field("cstftpen", &self.cstftpen())
                .field("location", &self.location())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ ebipen: {=bool:?}, cs0pen: {=bool:?}, cs1pen: {=bool:?}, cs2pen: {=bool:?}, cs3pen: {=bool:?}, alepen: {=bool:?}, ardypen: {=bool:?}, blpen: {=bool:?}, nandpen: {=bool:?}, alb: {:?}, apen: {:?}, tftpen: {=bool:?}, dataenpen: {=bool:?}, cstftpen: {=bool:?}, location: {:?} }}",
                self.ebipen(),
                self.cs0pen(),
                self.cs1pen(),
                self.cs2pen(),
                self.cs3pen(),
                self.alepen(),
                self.ardypen(),
                self.blpen(),
                self.nandpen(),
                self.alb(),
                self.apen(),
                self.tftpen(),
                self.dataenpen(),
                self.cstftpen(),
                self.location()
            )
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "EBI Busy with AHB Transaction."]
        #[must_use]
        #[inline(always)]
        pub const fn ahbact(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "EBI Busy with AHB Transaction."]
        #[inline(always)]
        pub const fn set_ahbact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "EBI ECC Generation Active."]
        #[must_use]
        #[inline(always)]
        pub const fn eccact(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "EBI ECC Generation Active."]
        #[inline(always)]
        pub const fn set_eccact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "EBI_TFTPIXEL0 is empty."]
        #[must_use]
        #[inline(always)]
        pub const fn tftpixel0empty(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_TFTPIXEL0 is empty."]
        #[inline(always)]
        pub const fn set_tftpixel0empty(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "EBI_TFTPIXEL1 is empty."]
        #[must_use]
        #[inline(always)]
        pub const fn tftpixel1empty(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_TFTPIXEL1 is empty."]
        #[inline(always)]
        pub const fn set_tftpixel1empty(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "EBI_TFTPIXEL0 is full."]
        #[must_use]
        #[inline(always)]
        pub const fn tftpixelfull(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_TFTPIXEL0 is full."]
        #[inline(always)]
        pub const fn set_tftpixelfull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "EBI Busy with Direct Drive Transactions."]
        #[must_use]
        #[inline(always)]
        pub const fn ddact(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "EBI Busy with Direct Drive Transactions."]
        #[inline(always)]
        pub const fn set_ddact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "EBI_TFTDD register is empty."]
        #[must_use]
        #[inline(always)]
        pub const fn tftddempty(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "EBI_TFTDD register is empty."]
        #[inline(always)]
        pub const fn set_tftddempty(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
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
                .field("ahbact", &self.ahbact())
                .field("eccact", &self.eccact())
                .field("tftpixel0empty", &self.tftpixel0empty())
                .field("tftpixel1empty", &self.tftpixel1empty())
                .field("tftpixelfull", &self.tftpixelfull())
                .field("ddact", &self.ddact())
                .field("tftddempty", &self.tftddempty())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ ahbact: {=bool:?}, eccact: {=bool:?}, tftpixel0empty: {=bool:?}, tftpixel1empty: {=bool:?}, tftpixelfull: {=bool:?}, ddact: {=bool:?}, tftddempty: {=bool:?} }}",
                self.ahbact(),
                self.eccact(),
                self.tftpixel0empty(),
                self.tftpixel1empty(),
                self.tftpixelfull(),
                self.ddact(),
                self.tftddempty()
            )
        }
    }
    #[doc = "TFT Alpha Blending Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftalpha(pub u32);
    impl Tftalpha {
        #[doc = "TFT Alpha Blending Factor."]
        #[must_use]
        #[inline(always)]
        pub const fn alpha(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "TFT Alpha Blending Factor."]
        #[inline(always)]
        pub const fn set_alpha(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
    }
    impl Default for Tftalpha {
        #[inline(always)]
        fn default() -> Tftalpha {
            Tftalpha(0)
        }
    }
    impl core::fmt::Debug for Tftalpha {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftalpha").field("alpha", &self.alpha()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftalpha {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Tftalpha {{ alpha: {=u16:?} }}", self.alpha())
        }
    }
    #[doc = "TFT Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftctrl(pub u32);
    impl Tftctrl {
        #[doc = "TFT Direct Drive Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dd(&self) -> super::vals::Dd {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Dd::from_bits(val as u8)
        }
        #[doc = "TFT Direct Drive Mode."]
        #[inline(always)]
        pub const fn set_dd(&mut self, val: super::vals::Dd) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "TFT Mask and Blend Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn maskblend(&self) -> super::vals::Maskblend {
            let val = (self.0 >> 2usize) & 0x07;
            super::vals::Maskblend::from_bits(val as u8)
        }
        #[doc = "TFT Mask and Blend Mode."]
        #[inline(always)]
        pub const fn set_maskblend(&mut self, val: super::vals::Maskblend) {
            self.0 = (self.0 & !(0x07 << 2usize)) | (((val.to_bits() as u32) & 0x07) << 2usize);
        }
        #[doc = "TFT EBI_DCLK Shift Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn shiftdclken(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "TFT EBI_DCLK Shift Enable."]
        #[inline(always)]
        pub const fn set_shiftdclken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "TFT Frame Base Copy Trigger."]
        #[must_use]
        #[inline(always)]
        pub const fn fbctrig(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "TFT Frame Base Copy Trigger."]
        #[inline(always)]
        pub const fn set_fbctrig(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Interleave Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn interleave(&self) -> super::vals::Interleave {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Interleave::from_bits(val as u8)
        }
        #[doc = "Interleave Mode."]
        #[inline(always)]
        pub const fn set_interleave(&mut self, val: super::vals::Interleave) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "Masking/Alpha Blending Color1 Source."]
        #[must_use]
        #[inline(always)]
        pub const fn color1src(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Masking/Alpha Blending Color1 Source."]
        #[inline(always)]
        pub const fn set_color1src(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "TFT Transaction Width."]
        #[must_use]
        #[inline(always)]
        pub const fn width(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "TFT Transaction Width."]
        #[inline(always)]
        pub const fn set_width(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Graphics Bank."]
        #[must_use]
        #[inline(always)]
        pub const fn banksel(&self) -> super::vals::TftctrlBanksel {
            let val = (self.0 >> 20usize) & 0x03;
            super::vals::TftctrlBanksel::from_bits(val as u8)
        }
        #[doc = "Graphics Bank."]
        #[inline(always)]
        pub const fn set_banksel(&mut self, val: super::vals::TftctrlBanksel) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
        }
        #[doc = "TFT RGB Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn rgbmode(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "TFT RGB Mode."]
        #[inline(always)]
        pub const fn set_rgbmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
    }
    impl Default for Tftctrl {
        #[inline(always)]
        fn default() -> Tftctrl {
            Tftctrl(0)
        }
    }
    impl core::fmt::Debug for Tftctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftctrl")
                .field("dd", &self.dd())
                .field("maskblend", &self.maskblend())
                .field("shiftdclken", &self.shiftdclken())
                .field("fbctrig", &self.fbctrig())
                .field("interleave", &self.interleave())
                .field("color1src", &self.color1src())
                .field("width", &self.width())
                .field("banksel", &self.banksel())
                .field("rgbmode", &self.rgbmode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tftctrl {{ dd: {:?}, maskblend: {:?}, shiftdclken: {=bool:?}, fbctrig: {=bool:?}, interleave: {:?}, color1src: {=bool:?}, width: {=bool:?}, banksel: {:?}, rgbmode: {=bool:?} }}",
                self.dd(),
                self.maskblend(),
                self.shiftdclken(),
                self.fbctrig(),
                self.interleave(),
                self.color1src(),
                self.width(),
                self.banksel(),
                self.rgbmode()
            )
        }
    }
    #[doc = "TFT Direct Drive Data Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftdd(pub u32);
    impl Tftdd {
        #[doc = "TFT Direct Drive Data from Internal Memory."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TFT Direct Drive Data from Internal Memory."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Tftdd {
        #[inline(always)]
        fn default() -> Tftdd {
            Tftdd(0)
        }
    }
    impl core::fmt::Debug for Tftdd {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftdd").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftdd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Tftdd {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "TFT Frame Base Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftframebase(pub u32);
    impl Tftframebase {
        #[doc = "Frame Base Address."]
        #[must_use]
        #[inline(always)]
        pub const fn framebase(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0fff_ffff;
            val as u32
        }
        #[doc = "Frame Base Address."]
        #[inline(always)]
        pub const fn set_framebase(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0fff_ffff << 0usize)) | (((val as u32) & 0x0fff_ffff) << 0usize);
        }
    }
    impl Default for Tftframebase {
        #[inline(always)]
        fn default() -> Tftframebase {
            Tftframebase(0)
        }
    }
    impl core::fmt::Debug for Tftframebase {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftframebase")
                .field("framebase", &self.framebase())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftframebase {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Tftframebase {{ framebase: {=u32:?} }}", self.framebase())
        }
    }
    #[doc = "TFT Horizontal Porch Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tfthporch(pub u32);
    impl Tfthporch {
        #[doc = "Horizontal Synchronization Pulse Width."]
        #[must_use]
        #[inline(always)]
        pub const fn hsync(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Horizontal Synchronization Pulse Width."]
        #[inline(always)]
        pub const fn set_hsync(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "Horizontal Front Porch Size."]
        #[must_use]
        #[inline(always)]
        pub const fn hfporch(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Horizontal Front Porch Size."]
        #[inline(always)]
        pub const fn set_hfporch(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Horizontal Back Porch Size."]
        #[must_use]
        #[inline(always)]
        pub const fn hbporch(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0xff;
            val as u8
        }
        #[doc = "Horizontal Back Porch Size."]
        #[inline(always)]
        pub const fn set_hbporch(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 18usize)) | (((val as u32) & 0xff) << 18usize);
        }
        #[doc = "HSYNC Start Delay."]
        #[must_use]
        #[inline(always)]
        pub const fn hsyncstart(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x03;
            val as u8
        }
        #[doc = "HSYNC Start Delay."]
        #[inline(always)]
        pub const fn set_hsyncstart(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val as u32) & 0x03) << 28usize);
        }
    }
    impl Default for Tfthporch {
        #[inline(always)]
        fn default() -> Tfthporch {
            Tfthporch(0)
        }
    }
    impl core::fmt::Debug for Tfthporch {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tfthporch")
                .field("hsync", &self.hsync())
                .field("hfporch", &self.hfporch())
                .field("hbporch", &self.hbporch())
                .field("hsyncstart", &self.hsyncstart())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tfthporch {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tfthporch {{ hsync: {=u8:?}, hfporch: {=u8:?}, hbporch: {=u8:?}, hsyncstart: {=u8:?} }}",
                self.hsync(),
                self.hfporch(),
                self.hbporch(),
                self.hsyncstart()
            )
        }
    }
    #[doc = "TFT Masking Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftmask(pub u32);
    impl Tftmask {
        #[doc = "TFT Mask Value."]
        #[must_use]
        #[inline(always)]
        pub const fn tftmask(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "TFT Mask Value."]
        #[inline(always)]
        pub const fn set_tftmask(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Tftmask {
        #[inline(always)]
        fn default() -> Tftmask {
            Tftmask(0)
        }
    }
    impl core::fmt::Debug for Tftmask {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftmask").field("tftmask", &self.tftmask()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftmask {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Tftmask {{ tftmask: {=u16:?} }}", self.tftmask())
        }
    }
    #[doc = "TFT Alpha Blending Result Pixel Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftpixel(pub u32);
    impl Tftpixel {
        #[doc = "Alpha Blending Result."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Alpha Blending Result."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Tftpixel {
        #[inline(always)]
        fn default() -> Tftpixel {
            Tftpixel(0)
        }
    }
    impl core::fmt::Debug for Tftpixel {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftpixel").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftpixel {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Tftpixel {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "TFT Pixel 0 Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftpixel0(pub u32);
    impl Tftpixel0 {
        #[doc = "RGB data."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "RGB data."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Tftpixel0 {
        #[inline(always)]
        fn default() -> Tftpixel0 {
            Tftpixel0(0)
        }
    }
    impl core::fmt::Debug for Tftpixel0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftpixel0").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftpixel0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Tftpixel0 {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "TFT Pixel 1 Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftpixel1(pub u32);
    impl Tftpixel1 {
        #[doc = "RGB data."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "RGB data."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Tftpixel1 {
        #[inline(always)]
        fn default() -> Tftpixel1 {
            Tftpixel1(0)
        }
    }
    impl core::fmt::Debug for Tftpixel1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftpixel1").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftpixel1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Tftpixel1 {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "TFT Polarity Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftpolarity(pub u32);
    impl Tftpolarity {
        #[doc = "TFT Chip Select Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn cspol(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TFT Chip Select Polarity."]
        #[inline(always)]
        pub const fn set_cspol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TFT DCLK Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn dclkpol(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TFT DCLK Polarity."]
        #[inline(always)]
        pub const fn set_dclkpol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "TFT DATAEN Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn dataenpol(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "TFT DATAEN Polarity."]
        #[inline(always)]
        pub const fn set_dataenpol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Address Latch Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn hsyncpol(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Address Latch Polarity."]
        #[inline(always)]
        pub const fn set_hsyncpol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "VSYNC Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn vsyncpol(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "VSYNC Polarity."]
        #[inline(always)]
        pub const fn set_vsyncpol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Tftpolarity {
        #[inline(always)]
        fn default() -> Tftpolarity {
            Tftpolarity(0)
        }
    }
    impl core::fmt::Debug for Tftpolarity {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftpolarity")
                .field("cspol", &self.cspol())
                .field("dclkpol", &self.dclkpol())
                .field("dataenpol", &self.dataenpol())
                .field("hsyncpol", &self.hsyncpol())
                .field("vsyncpol", &self.vsyncpol())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftpolarity {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tftpolarity {{ cspol: {=bool:?}, dclkpol: {=bool:?}, dataenpol: {=bool:?}, hsyncpol: {=bool:?}, vsyncpol: {=bool:?} }}",
                self.cspol(),
                self.dclkpol(),
                self.dataenpol(),
                self.hsyncpol(),
                self.vsyncpol()
            )
        }
    }
    #[doc = "TFT Size Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftsize(pub u32);
    impl Tftsize {
        #[doc = "Horizontal Size (excluding porches)."]
        #[must_use]
        #[inline(always)]
        pub const fn hsz(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Horizontal Size (excluding porches)."]
        #[inline(always)]
        pub const fn set_hsz(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
        #[doc = "Vertical Size (excluding porches)."]
        #[must_use]
        #[inline(always)]
        pub const fn vsz(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Vertical Size (excluding porches)."]
        #[inline(always)]
        pub const fn set_vsz(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Tftsize {
        #[inline(always)]
        fn default() -> Tftsize {
            Tftsize(0)
        }
    }
    impl core::fmt::Debug for Tftsize {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftsize")
                .field("hsz", &self.hsz())
                .field("vsz", &self.vsz())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftsize {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Tftsize {{ hsz: {=u16:?}, vsz: {=u16:?} }}", self.hsz(), self.vsz())
        }
    }
    #[doc = "TFT Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftstatus(pub u32);
    impl Tftstatus {
        #[doc = "Horizontal Count."]
        #[must_use]
        #[inline(always)]
        pub const fn hcnt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Horizontal Count."]
        #[inline(always)]
        pub const fn set_hcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Vertical Count."]
        #[must_use]
        #[inline(always)]
        pub const fn vcnt(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x07ff;
            val as u16
        }
        #[doc = "Vertical Count."]
        #[inline(always)]
        pub const fn set_vcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 16usize)) | (((val as u32) & 0x07ff) << 16usize);
        }
    }
    impl Default for Tftstatus {
        #[inline(always)]
        fn default() -> Tftstatus {
            Tftstatus(0)
        }
    }
    impl core::fmt::Debug for Tftstatus {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftstatus")
                .field("hcnt", &self.hcnt())
                .field("vcnt", &self.vcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftstatus {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tftstatus {{ hcnt: {=u16:?}, vcnt: {=u16:?} }}",
                self.hcnt(),
                self.vcnt()
            )
        }
    }
    #[doc = "TFT Stride Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftstride(pub u32);
    impl Tftstride {
        #[doc = "Horizontal Stride."]
        #[must_use]
        #[inline(always)]
        pub const fn hstride(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Horizontal Stride."]
        #[inline(always)]
        pub const fn set_hstride(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Tftstride {
        #[inline(always)]
        fn default() -> Tftstride {
            Tftstride(0)
        }
    }
    impl core::fmt::Debug for Tftstride {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftstride").field("hstride", &self.hstride()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftstride {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Tftstride {{ hstride: {=u16:?} }}", self.hstride())
        }
    }
    #[doc = "TFT Timing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tfttiming(pub u32);
    impl Tfttiming {
        #[doc = "TFT Direct Drive Transaction (EBI_DCLK) Period."]
        #[must_use]
        #[inline(always)]
        pub const fn dclkperiod(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "TFT Direct Drive Transaction (EBI_DCLK) Period."]
        #[inline(always)]
        pub const fn set_dclkperiod(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "TFT Direct Drive Transaction Start."]
        #[must_use]
        #[inline(always)]
        pub const fn tftstart(&self) -> u16 {
            let val = (self.0 >> 12usize) & 0x07ff;
            val as u16
        }
        #[doc = "TFT Direct Drive Transaction Start."]
        #[inline(always)]
        pub const fn set_tftstart(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 12usize)) | (((val as u32) & 0x07ff) << 12usize);
        }
        #[doc = "TFT Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn tftsetup(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x03;
            val as u8
        }
        #[doc = "TFT Setup Time."]
        #[inline(always)]
        pub const fn set_tftsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val as u32) & 0x03) << 24usize);
        }
        #[doc = "TFT Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn tfthold(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x03;
            val as u8
        }
        #[doc = "TFT Hold Time."]
        #[inline(always)]
        pub const fn set_tfthold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val as u32) & 0x03) << 28usize);
        }
    }
    impl Default for Tfttiming {
        #[inline(always)]
        fn default() -> Tfttiming {
            Tfttiming(0)
        }
    }
    impl core::fmt::Debug for Tfttiming {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tfttiming")
                .field("dclkperiod", &self.dclkperiod())
                .field("tftstart", &self.tftstart())
                .field("tftsetup", &self.tftsetup())
                .field("tfthold", &self.tfthold())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tfttiming {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tfttiming {{ dclkperiod: {=u16:?}, tftstart: {=u16:?}, tftsetup: {=u8:?}, tfthold: {=u8:?} }}",
                self.dclkperiod(),
                self.tftstart(),
                self.tftsetup(),
                self.tfthold()
            )
        }
    }
    #[doc = "TFT Vertical Porch Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tftvporch(pub u32);
    impl Tftvporch {
        #[doc = "Vertical Synchronization Pulse Width."]
        #[must_use]
        #[inline(always)]
        pub const fn vsync(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Vertical Synchronization Pulse Width."]
        #[inline(always)]
        pub const fn set_vsync(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "Vertical Front Porch Size."]
        #[must_use]
        #[inline(always)]
        pub const fn vfporch(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Vertical Front Porch Size."]
        #[inline(always)]
        pub const fn set_vfporch(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Vertical Back Porch Size."]
        #[must_use]
        #[inline(always)]
        pub const fn vbporch(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0xff;
            val as u8
        }
        #[doc = "Vertical Back Porch Size."]
        #[inline(always)]
        pub const fn set_vbporch(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 18usize)) | (((val as u32) & 0xff) << 18usize);
        }
    }
    impl Default for Tftvporch {
        #[inline(always)]
        fn default() -> Tftvporch {
            Tftvporch(0)
        }
    }
    impl core::fmt::Debug for Tftvporch {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tftvporch")
                .field("vsync", &self.vsync())
                .field("vfporch", &self.vfporch())
                .field("vbporch", &self.vbporch())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tftvporch {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tftvporch {{ vsync: {=u8:?}, vfporch: {=u8:?}, vbporch: {=u8:?} }}",
                self.vsync(),
                self.vfporch(),
                self.vbporch()
            )
        }
    }
    #[doc = "Write Timing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wrtiming(pub u32);
    impl Wrtiming {
        #[doc = "Write Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Write Setup Time."]
        #[inline(always)]
        pub const fn set_wrsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Write Strobe Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrstrb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Write Strobe Time."]
        #[inline(always)]
        pub const fn set_wrstrb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Write Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrhold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x03;
            val as u8
        }
        #[doc = "Write Hold Time."]
        #[inline(always)]
        pub const fn set_wrhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
        }
        #[doc = "Half Cycle WEn Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfwe(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle WEn Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfwe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Write Buffer Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn wbufdis(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Write Buffer Disable."]
        #[inline(always)]
        pub const fn set_wbufdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
    }
    impl Default for Wrtiming {
        #[inline(always)]
        fn default() -> Wrtiming {
            Wrtiming(0)
        }
    }
    impl core::fmt::Debug for Wrtiming {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wrtiming")
                .field("wrsetup", &self.wrsetup())
                .field("wrstrb", &self.wrstrb())
                .field("wrhold", &self.wrhold())
                .field("halfwe", &self.halfwe())
                .field("wbufdis", &self.wbufdis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wrtiming {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wrtiming {{ wrsetup: {=u8:?}, wrstrb: {=u8:?}, wrhold: {=u8:?}, halfwe: {=bool:?}, wbufdis: {=bool:?} }}",
                self.wrsetup(),
                self.wrstrb(),
                self.wrhold(),
                self.halfwe(),
                self.wbufdis()
            )
        }
    }
    #[doc = "Write Timing Register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wrtiming1(pub u32);
    impl Wrtiming1 {
        #[doc = "Write Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Write Setup Time."]
        #[inline(always)]
        pub const fn set_wrsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Write Strobe Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrstrb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Write Strobe Time."]
        #[inline(always)]
        pub const fn set_wrstrb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Write Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrhold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x03;
            val as u8
        }
        #[doc = "Write Hold Time."]
        #[inline(always)]
        pub const fn set_wrhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
        }
        #[doc = "Half Cycle WEn Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfwe(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle WEn Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfwe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Write Buffer Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn wbufdis(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Write Buffer Disable."]
        #[inline(always)]
        pub const fn set_wbufdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
    }
    impl Default for Wrtiming1 {
        #[inline(always)]
        fn default() -> Wrtiming1 {
            Wrtiming1(0)
        }
    }
    impl core::fmt::Debug for Wrtiming1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wrtiming1")
                .field("wrsetup", &self.wrsetup())
                .field("wrstrb", &self.wrstrb())
                .field("wrhold", &self.wrhold())
                .field("halfwe", &self.halfwe())
                .field("wbufdis", &self.wbufdis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wrtiming1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wrtiming1 {{ wrsetup: {=u8:?}, wrstrb: {=u8:?}, wrhold: {=u8:?}, halfwe: {=bool:?}, wbufdis: {=bool:?} }}",
                self.wrsetup(),
                self.wrstrb(),
                self.wrhold(),
                self.halfwe(),
                self.wbufdis()
            )
        }
    }
    #[doc = "Write Timing Register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wrtiming2(pub u32);
    impl Wrtiming2 {
        #[doc = "Write Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Write Setup Time."]
        #[inline(always)]
        pub const fn set_wrsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Write Strobe Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrstrb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Write Strobe Time."]
        #[inline(always)]
        pub const fn set_wrstrb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Write Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrhold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x03;
            val as u8
        }
        #[doc = "Write Hold Time."]
        #[inline(always)]
        pub const fn set_wrhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
        }
        #[doc = "Half Cycle WEn Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfwe(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle WEn Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfwe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Write Buffer Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn wbufdis(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Write Buffer Disable."]
        #[inline(always)]
        pub const fn set_wbufdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
    }
    impl Default for Wrtiming2 {
        #[inline(always)]
        fn default() -> Wrtiming2 {
            Wrtiming2(0)
        }
    }
    impl core::fmt::Debug for Wrtiming2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wrtiming2")
                .field("wrsetup", &self.wrsetup())
                .field("wrstrb", &self.wrstrb())
                .field("wrhold", &self.wrhold())
                .field("halfwe", &self.halfwe())
                .field("wbufdis", &self.wbufdis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wrtiming2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wrtiming2 {{ wrsetup: {=u8:?}, wrstrb: {=u8:?}, wrhold: {=u8:?}, halfwe: {=bool:?}, wbufdis: {=bool:?} }}",
                self.wrsetup(),
                self.wrstrb(),
                self.wrhold(),
                self.halfwe(),
                self.wbufdis()
            )
        }
    }
    #[doc = "Write Timing Register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wrtiming3(pub u32);
    impl Wrtiming3 {
        #[doc = "Write Setup Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrsetup(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Write Setup Time."]
        #[inline(always)]
        pub const fn set_wrsetup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Write Strobe Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrstrb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Write Strobe Time."]
        #[inline(always)]
        pub const fn set_wrstrb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Write Hold Time."]
        #[must_use]
        #[inline(always)]
        pub const fn wrhold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x03;
            val as u8
        }
        #[doc = "Write Hold Time."]
        #[inline(always)]
        pub const fn set_wrhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
        }
        #[doc = "Half Cycle WEn Strobe Duration Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn halfwe(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Half Cycle WEn Strobe Duration Enable."]
        #[inline(always)]
        pub const fn set_halfwe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Write Buffer Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn wbufdis(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Write Buffer Disable."]
        #[inline(always)]
        pub const fn set_wbufdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
    }
    impl Default for Wrtiming3 {
        #[inline(always)]
        fn default() -> Wrtiming3 {
            Wrtiming3(0)
        }
    }
    impl core::fmt::Debug for Wrtiming3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wrtiming3")
                .field("wrsetup", &self.wrsetup())
                .field("wrstrb", &self.wrstrb())
                .field("wrhold", &self.wrhold())
                .field("halfwe", &self.halfwe())
                .field("wbufdis", &self.wbufdis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wrtiming3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wrtiming3 {{ wrsetup: {=u8:?}, wrstrb: {=u8:?}, wrhold: {=u8:?}, halfwe: {=bool:?}, wbufdis: {=bool:?} }}",
                self.wrsetup(),
                self.wrstrb(),
                self.wrhold(),
                self.halfwe(),
                self.wbufdis()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Alb {
        #[doc = "Address lines from EBI_A\\[0\\] and upwards can be enabled via APEN."]
        A0 = 0x0,
        #[doc = "Address lines from EBI_A\\[8\\] and upwards can be enabled via APEN."]
        A8 = 0x01,
        #[doc = "Address lines from EBI_A\\[16\\] and upwards can be enabled via APEN."]
        A16 = 0x02,
        #[doc = "Address lines from EBI_A\\[24\\] and upwards can be enabled via APEN."]
        A24 = 0x03,
    }
    impl Alb {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Alb {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Alb {
        #[inline(always)]
        fn from(val: u8) -> Alb {
            Alb::from_bits(val)
        }
    }
    impl From<Alb> for u8 {
        #[inline(always)]
        fn from(val: Alb) -> u8 {
            Alb::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Apen {
        #[doc = "All EBI_A pins are disabled."]
        A0 = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        #[doc = "EBI_A\\[4:L\\] pins enabled."]
        A5 = 0x05,
        #[doc = "EBI_A\\[5:L\\] pins enabled."]
        A6 = 0x06,
        #[doc = "EBI_A\\[6:L\\] pins enabled."]
        A7 = 0x07,
        #[doc = "EBI_A\\[7:L\\] pins enabled."]
        A8 = 0x08,
        #[doc = "EBI_A\\[8:L\\] pins enabled."]
        A9 = 0x09,
        #[doc = "EBI_A\\[9:L\\] pins enabled."]
        A10 = 0x0a,
        #[doc = "EBI_A\\[10:L\\] pins enabled."]
        A11 = 0x0b,
        #[doc = "EBI_A\\[11:L\\] pins enabled."]
        A12 = 0x0c,
        #[doc = "EBI_A\\[12:L\\] pins enabled."]
        A13 = 0x0d,
        #[doc = "EBI_A\\[13:L\\] pins enabled."]
        A14 = 0x0e,
        #[doc = "EBI_A\\[14:L\\] pins enabled."]
        A15 = 0x0f,
        #[doc = "EBI_A\\[15:L\\] pins enabled."]
        A16 = 0x10,
        #[doc = "EBI_A\\[16:L\\] pins enabled."]
        A17 = 0x11,
        #[doc = "EBI_A\\[17:L\\] pins enabled."]
        A18 = 0x12,
        #[doc = "EBI_A\\[18:L\\] pins enabled."]
        A19 = 0x13,
        #[doc = "EBI_A\\[19:L\\] pins enabled."]
        A20 = 0x14,
        #[doc = "EBI_A\\[20:L\\] pins enabled."]
        A21 = 0x15,
        #[doc = "EBI_A\\[21:L\\] pins enabled."]
        A22 = 0x16,
        #[doc = "EBI_A\\[22:L\\] pins enabled."]
        A23 = 0x17,
        #[doc = "EBI_A\\[23:L\\] pins enabled."]
        A24 = 0x18,
        #[doc = "EBI_A\\[24:L\\] pins enabled."]
        A25 = 0x19,
        #[doc = "EBI_A\\[25:L\\] pins enabled."]
        A26 = 0x1a,
        #[doc = "EBI_A\\[26:L\\] pins enabled."]
        A27 = 0x1b,
        #[doc = "EBI_A\\[27:L\\] pins enabled."]
        A28 = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
    }
    impl Apen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Apen {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Apen {
        #[inline(always)]
        fn from(val: u8) -> Apen {
            Apen::from_bits(val)
        }
    }
    impl From<Apen> for u8 {
        #[inline(always)]
        fn from(val: Apen) -> u8 {
            Apen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dd {
        #[doc = "Direct Drive is disabled."]
        Disabled = 0x0,
        #[doc = "Direct Drive from internal memory enabled and started."]
        Internal = 0x01,
        #[doc = "Direct Drive from external memory enabled and started."]
        External = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Dd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dd {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dd {
        #[inline(always)]
        fn from(val: u8) -> Dd {
            Dd::from_bits(val)
        }
    }
    impl From<Dd> for u8 {
        #[inline(always)]
        fn from(val: Dd) -> u8 {
            Dd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Interleave {
        #[doc = "Allow unlimited interleaved EBI accesses per EBI_DCLK period. This can cause jitter on the EBI_DCLK."]
        Unlimited = 0x0,
        #[doc = "Allow 1 interleaved EBI access per EBI_DCLK period."]
        Oneperdclk = 0x01,
        #[doc = "Only allow EBI accesses during TFT porches."]
        Porch = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Interleave {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Interleave {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Interleave {
        #[inline(always)]
        fn from(val: u8) -> Interleave {
            Interleave::from_bits(val)
        }
    }
    impl From<Interleave> for u8 {
        #[inline(always)]
        fn from(val: Interleave) -> u8 {
            Interleave::to_bits(val)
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
    pub enum Maskblend {
        #[doc = "Masking and Blending are disabled."]
        Disabled = 0x0,
        #[doc = "Internal Masking is enabled."]
        Imask = 0x01,
        #[doc = "Internal Alpha Blending is enabled."]
        Ialpha = 0x02,
        #[doc = "Internal Masking and Alpha Blending are enabled."]
        Imaskialpha = 0x03,
        _RESERVED_4 = 0x04,
        #[doc = "External Masking is enabled."]
        Emask = 0x05,
        #[doc = "External Alpha Blending is enabled."]
        Ealpha = 0x06,
        #[doc = "External Masking and Alpha Blending are enabled."]
        Emaskealpha = 0x07,
    }
    impl Maskblend {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Maskblend {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Maskblend {
        #[inline(always)]
        fn from(val: u8) -> Maskblend {
            Maskblend::from_bits(val)
        }
    }
    impl From<Maskblend> for u8 {
        #[inline(always)]
        fn from(val: Maskblend) -> u8 {
            Maskblend::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode {
        #[doc = "EBI_AD drives 8 bit data, 8 bit address, ALE not used. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D8a8 = 0x0,
        #[doc = "EBI_AD drives 16 bit data, 16 bit address, ALE is used for address latching. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D16a16ale = 0x01,
        #[doc = "EBI_AD drives 8 bit data, 24 bit address, ALE is used for address latching. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D8a24ale = 0x02,
        #[doc = "EBI_AD drives 16 bit data, ALE not used. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D16 = 0x03,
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
    pub enum Mode1 {
        #[doc = "EBI_AD drives 8 bit data, 8 bit address, ALE not used. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D8a8 = 0x0,
        #[doc = "EBI_AD drives 16 bit data, 16 bit address, ALE is used for address latching. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D16a16ale = 0x01,
        #[doc = "EBI_AD drives 8 bit data, 24 bit address, ALE is used for address latching. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D8a24ale = 0x02,
        #[doc = "EBI_AD drives 16 bit data, ALE not used. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D16 = 0x03,
    }
    impl Mode1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode1 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mode1 {
        #[inline(always)]
        fn from(val: u8) -> Mode1 {
            Mode1::from_bits(val)
        }
    }
    impl From<Mode1> for u8 {
        #[inline(always)]
        fn from(val: Mode1) -> u8 {
            Mode1::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode2 {
        #[doc = "EBI_AD drives 8 bit data, 8 bit address, ALE not used. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D8a8 = 0x0,
        #[doc = "EBI_AD drives 16 bit data, 16 bit address, ALE is used for address latching. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D16a16ale = 0x01,
        #[doc = "EBI_AD drives 8 bit data, 24 bit address, ALE is used for address latching. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D8a24ale = 0x02,
        #[doc = "EBI_AD drives 16 bit data, ALE not used. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D16 = 0x03,
    }
    impl Mode2 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode2 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mode2 {
        #[inline(always)]
        fn from(val: u8) -> Mode2 {
            Mode2::from_bits(val)
        }
    }
    impl From<Mode2> for u8 {
        #[inline(always)]
        fn from(val: Mode2) -> u8 {
            Mode2::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode3 {
        #[doc = "EBI_AD drives 8 bit data, 8 bit address, ALE not used. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D8a8 = 0x0,
        #[doc = "EBI_AD drives 16 bit data, 16 bit address, ALE is used for address latching. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D16a16ale = 0x01,
        #[doc = "EBI_AD drives 8 bit data, 24 bit address, ALE is used for address latching. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D8a24ale = 0x02,
        #[doc = "EBI_AD drives 16 bit data, ALE not used. Extended address bits can be enabled on EBI_A in the EBI_ROUTE register."]
        D16 = 0x03,
    }
    impl Mode3 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode3 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mode3 {
        #[inline(always)]
        fn from(val: u8) -> Mode3 {
            Mode3::from_bits(val)
        }
    }
    impl From<Mode3> for u8 {
        #[inline(always)]
        fn from(val: Mode3) -> u8 {
            Mode3::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum NandctrlBanksel {
        #[doc = "Memory bank 0 is connected to a NAND Flash device."]
        Bank0 = 0x0,
        #[doc = "Memory bank 1 is connected to a NAND Flash device."]
        Bank1 = 0x01,
        #[doc = "Memory bank 2 is connected to a NAND Flash device."]
        Bank2 = 0x02,
        #[doc = "Memory bank 3 is connected to a NAND Flash device."]
        Bank3 = 0x03,
    }
    impl NandctrlBanksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> NandctrlBanksel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for NandctrlBanksel {
        #[inline(always)]
        fn from(val: u8) -> NandctrlBanksel {
            NandctrlBanksel::from_bits(val)
        }
    }
    impl From<NandctrlBanksel> for u8 {
        #[inline(always)]
        fn from(val: NandctrlBanksel) -> u8 {
            NandctrlBanksel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pagelen {
        #[doc = "4 members in a page."]
        Member4 = 0x0,
        #[doc = "8 members in a page."]
        Member8 = 0x01,
        #[doc = "16 members in a page."]
        Member16 = 0x02,
        #[doc = "32 members in a page."]
        Member32 = 0x03,
    }
    impl Pagelen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pagelen {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pagelen {
        #[inline(always)]
        fn from(val: u8) -> Pagelen {
            Pagelen::from_bits(val)
        }
    }
    impl From<Pagelen> for u8 {
        #[inline(always)]
        fn from(val: Pagelen) -> u8 {
            Pagelen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum TftctrlBanksel {
        #[doc = "Memory bank 0 is used for Direct Drive, Masking, and Alpha Blending."]
        Bank0 = 0x0,
        #[doc = "Memory bank 1 is used for Direct Drive, Masking, and Alpha Blending."]
        Bank1 = 0x01,
        #[doc = "Memory bank 2 is used for Direct Drive, Masking, and Alpha Blending."]
        Bank2 = 0x02,
        #[doc = "Memory bank 3 is used for Direct Drive, Masking, and Alpha Blending."]
        Bank3 = 0x03,
    }
    impl TftctrlBanksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> TftctrlBanksel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for TftctrlBanksel {
        #[inline(always)]
        fn from(val: u8) -> TftctrlBanksel {
            TftctrlBanksel::from_bits(val)
        }
    }
    impl From<TftctrlBanksel> for u8 {
        #[inline(always)]
        fn from(val: TftctrlBanksel) -> u8 {
            TftctrlBanksel::to_bits(val)
        }
    }
}
