#[doc = "LCD peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lcd {
    ptr: *mut u8,
}
unsafe impl Send for Lcd {}
unsafe impl Sync for Lcd {}
impl Lcd {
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
    #[doc = "Display Control Register."]
    #[inline(always)]
    pub const fn dispctrl(self) -> crate::common::Reg<regs::Dispctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Segment Enable Register."]
    #[inline(always)]
    pub const fn segen(self) -> crate::common::Reg<regs::Segen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Blink and Animation Control Register."]
    #[inline(always)]
    pub const fn bactrl(self) -> crate::common::Reg<regs::Bactrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Animation Register A."]
    #[inline(always)]
    pub const fn arega(self) -> crate::common::Reg<regs::Arega, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Animation Register B."]
    #[inline(always)]
    pub const fn aregb(self) -> crate::common::Reg<regs::Aregb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Segment Data Low Register 0."]
    #[inline(always)]
    pub const fn segd0l(self) -> crate::common::Reg<regs::Segd0l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Segment Data Low Register 1."]
    #[inline(always)]
    pub const fn segd1l(self) -> crate::common::Reg<regs::Segd1l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Segment Data Low Register 2."]
    #[inline(always)]
    pub const fn segd2l(self) -> crate::common::Reg<regs::Segd2l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Segment Data Low Register 3."]
    #[inline(always)]
    pub const fn segd3l(self) -> crate::common::Reg<regs::Segd3l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Segment Data High Register 0."]
    #[inline(always)]
    pub const fn segd0h(self) -> crate::common::Reg<regs::Segd0h, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Segment Data High Register 1."]
    #[inline(always)]
    pub const fn segd1h(self) -> crate::common::Reg<regs::Segd1h, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Segment Data High Register 2."]
    #[inline(always)]
    pub const fn segd2h(self) -> crate::common::Reg<regs::Segd2h, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Segment Data High Register 3."]
    #[inline(always)]
    pub const fn segd3h(self) -> crate::common::Reg<regs::Segd3h, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "Freeze Register."]
    #[inline(always)]
    pub const fn freeze(self) -> crate::common::Reg<regs::Freeze, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Synchronization Busy Register."]
    #[inline(always)]
    pub const fn syncbusy(self) -> crate::common::Reg<regs::Syncbusy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "Segment Data High Register 4."]
    #[inline(always)]
    pub const fn segd4h(self) -> crate::common::Reg<regs::Segd4h, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb4usize) as _) }
    }
    #[doc = "Segment Data High Register 5."]
    #[inline(always)]
    pub const fn segd5h(self) -> crate::common::Reg<regs::Segd5h, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb8usize) as _) }
    }
    #[doc = "Segment Data High Register 6."]
    #[inline(always)]
    pub const fn segd6h(self) -> crate::common::Reg<regs::Segd6h, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xbcusize) as _) }
    }
    #[doc = "Segment Data High Register 7."]
    #[inline(always)]
    pub const fn segd7h(self) -> crate::common::Reg<regs::Segd7h, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc0usize) as _) }
    }
    #[doc = "Segment Data Low Register 4."]
    #[inline(always)]
    pub const fn segd4l(self) -> crate::common::Reg<regs::Segd4l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xccusize) as _) }
    }
    #[doc = "Segment Data Low Register 5."]
    #[inline(always)]
    pub const fn segd5l(self) -> crate::common::Reg<regs::Segd5l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd0usize) as _) }
    }
    #[doc = "Segment Data Low Register 6."]
    #[inline(always)]
    pub const fn segd6l(self) -> crate::common::Reg<regs::Segd6l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd4usize) as _) }
    }
    #[doc = "Segment Data Low Register 7."]
    #[inline(always)]
    pub const fn segd7l(self) -> crate::common::Reg<regs::Segd7l, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd8usize) as _) }
    }
}
pub mod regs {
    #[doc = "Animation Register A."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Arega(pub u32);
    impl Arega {
        #[doc = "Animation Register A Data."]
        #[must_use]
        #[inline(always)]
        pub const fn arega(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Animation Register A Data."]
        #[inline(always)]
        pub const fn set_arega(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Arega {
        #[inline(always)]
        fn default() -> Arega {
            Arega(0)
        }
    }
    impl core::fmt::Debug for Arega {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Arega").field("arega", &self.arega()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Arega {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Arega {{ arega: {=u8:?} }}", self.arega())
        }
    }
    #[doc = "Animation Register B."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Aregb(pub u32);
    impl Aregb {
        #[doc = "Animation Register B Data."]
        #[must_use]
        #[inline(always)]
        pub const fn aregb(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Animation Register B Data."]
        #[inline(always)]
        pub const fn set_aregb(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Aregb {
        #[inline(always)]
        fn default() -> Aregb {
            Aregb(0)
        }
    }
    impl core::fmt::Debug for Aregb {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Aregb").field("aregb", &self.aregb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Aregb {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Aregb {{ aregb: {=u8:?} }}", self.aregb())
        }
    }
    #[doc = "Blink and Animation Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bactrl(pub u32);
    impl Bactrl {
        #[doc = "Blink Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn blinken(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Blink Enable."]
        #[inline(always)]
        pub const fn set_blinken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Blank Display."]
        #[must_use]
        #[inline(always)]
        pub const fn blank(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Blank Display."]
        #[inline(always)]
        pub const fn set_blank(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Animation Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Animation Enable."]
        #[inline(always)]
        pub const fn set_aen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Animate Register A Shift Control."]
        #[must_use]
        #[inline(always)]
        pub const fn aregasc(&self) -> super::vals::Aregasc {
            let val = (self.0 >> 3usize) & 0x03;
            super::vals::Aregasc::from_bits(val as u8)
        }
        #[doc = "Animate Register A Shift Control."]
        #[inline(always)]
        pub const fn set_aregasc(&mut self, val: super::vals::Aregasc) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
        }
        #[doc = "Animate Register B Shift Control."]
        #[must_use]
        #[inline(always)]
        pub const fn aregbsc(&self) -> super::vals::Aregbsc {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::Aregbsc::from_bits(val as u8)
        }
        #[doc = "Animate Register B Shift Control."]
        #[inline(always)]
        pub const fn set_aregbsc(&mut self, val: super::vals::Aregbsc) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
        #[doc = "Animate Logic Function Select."]
        #[must_use]
        #[inline(always)]
        pub const fn alogsel(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Animate Logic Function Select."]
        #[inline(always)]
        pub const fn set_alogsel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Frame Counter Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn fcen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Counter Enable."]
        #[inline(always)]
        pub const fn set_fcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame Counter Prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn fcpresc(&self) -> super::vals::Fcpresc {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Fcpresc::from_bits(val as u8)
        }
        #[doc = "Frame Counter Prescaler."]
        #[inline(always)]
        pub const fn set_fcpresc(&mut self, val: super::vals::Fcpresc) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Frame Counter Top Value."]
        #[must_use]
        #[inline(always)]
        pub const fn fctop(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0x3f;
            val as u8
        }
        #[doc = "Frame Counter Top Value."]
        #[inline(always)]
        pub const fn set_fctop(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 18usize)) | (((val as u32) & 0x3f) << 18usize);
        }
        #[doc = "Animation Location."]
        #[must_use]
        #[inline(always)]
        pub const fn aloc(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Animation Location."]
        #[inline(always)]
        pub const fn set_aloc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for Bactrl {
        #[inline(always)]
        fn default() -> Bactrl {
            Bactrl(0)
        }
    }
    impl core::fmt::Debug for Bactrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bactrl")
                .field("blinken", &self.blinken())
                .field("blank", &self.blank())
                .field("aen", &self.aen())
                .field("aregasc", &self.aregasc())
                .field("aregbsc", &self.aregbsc())
                .field("alogsel", &self.alogsel())
                .field("fcen", &self.fcen())
                .field("fcpresc", &self.fcpresc())
                .field("fctop", &self.fctop())
                .field("aloc", &self.aloc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bactrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bactrl {{ blinken: {=bool:?}, blank: {=bool:?}, aen: {=bool:?}, aregasc: {:?}, aregbsc: {:?}, alogsel: {=bool:?}, fcen: {=bool:?}, fcpresc: {:?}, fctop: {=u8:?}, aloc: {=bool:?} }}",
                self.blinken(),
                self.blank(),
                self.aen(),
                self.aregasc(),
                self.aregbsc(),
                self.alogsel(),
                self.fcen(),
                self.fcpresc(),
                self.fctop(),
                self.aloc()
            )
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "LCD Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LCD Enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Update Data Control."]
        #[must_use]
        #[inline(always)]
        pub const fn udctrl(&self) -> super::vals::Udctrl {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Udctrl::from_bits(val as u8)
        }
        #[doc = "Update Data Control."]
        #[inline(always)]
        pub const fn set_udctrl(&mut self, val: super::vals::Udctrl) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "Direct Segment Control."]
        #[must_use]
        #[inline(always)]
        pub const fn dsc(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Direct Segment Control."]
        #[inline(always)]
        pub const fn set_dsc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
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
                .field("udctrl", &self.udctrl())
                .field("dsc", &self.dsc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ en: {=bool:?}, udctrl: {:?}, dsc: {=bool:?} }}",
                self.en(),
                self.udctrl(),
                self.dsc()
            )
        }
    }
    #[doc = "Display Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dispctrl(pub u32);
    impl Dispctrl {
        #[doc = "Mux Configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn mux(&self) -> super::vals::Mux {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Mux::from_bits(val as u8)
        }
        #[doc = "Mux Configuration."]
        #[inline(always)]
        pub const fn set_mux(&mut self, val: super::vals::Mux) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Bias Configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn bias(&self) -> super::vals::Bias {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Bias::from_bits(val as u8)
        }
        #[doc = "Bias Configuration."]
        #[inline(always)]
        pub const fn set_bias(&mut self, val: super::vals::Bias) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Waveform Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn wave(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Waveform Selection."]
        #[inline(always)]
        pub const fn set_wave(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Contrast Level."]
        #[must_use]
        #[inline(always)]
        pub const fn conlev(&self) -> super::vals::Conlev {
            let val = (self.0 >> 8usize) & 0x1f;
            super::vals::Conlev::from_bits(val as u8)
        }
        #[doc = "Contrast Level."]
        #[inline(always)]
        pub const fn set_conlev(&mut self, val: super::vals::Conlev) {
            self.0 = (self.0 & !(0x1f << 8usize)) | (((val.to_bits() as u32) & 0x1f) << 8usize);
        }
        #[doc = "Contrast Configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn conconf(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Contrast Configuration."]
        #[inline(always)]
        pub const fn set_conconf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "VLCD Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vlcdsel(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "VLCD Selection."]
        #[inline(always)]
        pub const fn set_vlcdsel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Voltage Boost Level."]
        #[must_use]
        #[inline(always)]
        pub const fn vblev(&self) -> super::vals::Vblev {
            let val = (self.0 >> 18usize) & 0x07;
            super::vals::Vblev::from_bits(val as u8)
        }
        #[doc = "Voltage Boost Level."]
        #[inline(always)]
        pub const fn set_vblev(&mut self, val: super::vals::Vblev) {
            self.0 = (self.0 & !(0x07 << 18usize)) | (((val.to_bits() as u32) & 0x07) << 18usize);
        }
        #[doc = "Extended Mux Configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn muxe(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Extended Mux Configuration."]
        #[inline(always)]
        pub const fn set_muxe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Dispctrl {
        #[inline(always)]
        fn default() -> Dispctrl {
            Dispctrl(0)
        }
    }
    impl core::fmt::Debug for Dispctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dispctrl")
                .field("mux", &self.mux())
                .field("bias", &self.bias())
                .field("wave", &self.wave())
                .field("conlev", &self.conlev())
                .field("conconf", &self.conconf())
                .field("vlcdsel", &self.vlcdsel())
                .field("vblev", &self.vblev())
                .field("muxe", &self.muxe())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dispctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dispctrl {{ mux: {:?}, bias: {:?}, wave: {=bool:?}, conlev: {:?}, conconf: {=bool:?}, vlcdsel: {=bool:?}, vblev: {:?}, muxe: {=bool:?} }}",
                self.mux(),
                self.bias(),
                self.wave(),
                self.conlev(),
                self.conconf(),
                self.vlcdsel(),
                self.vblev(),
                self.muxe()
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
        #[doc = "Frame Counter Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn fc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Counter Interrupt Enable."]
        #[inline(always)]
        pub const fn set_fc(&mut self, val: bool) {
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
            f.debug_struct("Ien").field("fc", &self.fc()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ien {{ fc: {=bool:?} }}", self.fc())
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Frame Counter Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn fc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Frame Counter Interrupt Flag."]
        #[inline(always)]
        pub const fn set_fc(&mut self, val: bool) {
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
            f.debug_struct("If").field("fc", &self.fc()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "If {{ fc: {=bool:?} }}", self.fc())
        }
    }
    #[doc = "Segment Data High Register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd0h(pub u32);
    impl Segd0h {
        #[doc = "COM0 Segment Data High."]
        #[must_use]
        #[inline(always)]
        pub const fn segd0h(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "COM0 Segment Data High."]
        #[inline(always)]
        pub const fn set_segd0h(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Segd0h {
        #[inline(always)]
        fn default() -> Segd0h {
            Segd0h(0)
        }
    }
    impl core::fmt::Debug for Segd0h {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd0h").field("segd0h", &self.segd0h()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd0h {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd0h {{ segd0h: {=u8:?} }}", self.segd0h())
        }
    }
    #[doc = "Segment Data Low Register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd0l(pub u32);
    impl Segd0l {
        #[doc = "COM0 Segment Data Low."]
        #[must_use]
        #[inline(always)]
        pub const fn segd0l(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "COM0 Segment Data Low."]
        #[inline(always)]
        pub const fn set_segd0l(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Segd0l {
        #[inline(always)]
        fn default() -> Segd0l {
            Segd0l(0)
        }
    }
    impl core::fmt::Debug for Segd0l {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd0l").field("segd0l", &self.segd0l()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd0l {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd0l {{ segd0l: {=u32:?} }}", self.segd0l())
        }
    }
    #[doc = "Segment Data High Register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd1h(pub u32);
    impl Segd1h {
        #[doc = "COM1 Segment Data High."]
        #[must_use]
        #[inline(always)]
        pub const fn segd1h(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "COM1 Segment Data High."]
        #[inline(always)]
        pub const fn set_segd1h(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Segd1h {
        #[inline(always)]
        fn default() -> Segd1h {
            Segd1h(0)
        }
    }
    impl core::fmt::Debug for Segd1h {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd1h").field("segd1h", &self.segd1h()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd1h {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd1h {{ segd1h: {=u8:?} }}", self.segd1h())
        }
    }
    #[doc = "Segment Data Low Register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd1l(pub u32);
    impl Segd1l {
        #[doc = "COM1 Segment Data Low."]
        #[must_use]
        #[inline(always)]
        pub const fn segd1l(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "COM1 Segment Data Low."]
        #[inline(always)]
        pub const fn set_segd1l(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Segd1l {
        #[inline(always)]
        fn default() -> Segd1l {
            Segd1l(0)
        }
    }
    impl core::fmt::Debug for Segd1l {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd1l").field("segd1l", &self.segd1l()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd1l {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd1l {{ segd1l: {=u32:?} }}", self.segd1l())
        }
    }
    #[doc = "Segment Data High Register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd2h(pub u32);
    impl Segd2h {
        #[doc = "COM2 Segment Data High."]
        #[must_use]
        #[inline(always)]
        pub const fn segd2h(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "COM2 Segment Data High."]
        #[inline(always)]
        pub const fn set_segd2h(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Segd2h {
        #[inline(always)]
        fn default() -> Segd2h {
            Segd2h(0)
        }
    }
    impl core::fmt::Debug for Segd2h {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd2h").field("segd2h", &self.segd2h()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd2h {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd2h {{ segd2h: {=u8:?} }}", self.segd2h())
        }
    }
    #[doc = "Segment Data Low Register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd2l(pub u32);
    impl Segd2l {
        #[doc = "COM2 Segment Data Low."]
        #[must_use]
        #[inline(always)]
        pub const fn segd2l(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "COM2 Segment Data Low."]
        #[inline(always)]
        pub const fn set_segd2l(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Segd2l {
        #[inline(always)]
        fn default() -> Segd2l {
            Segd2l(0)
        }
    }
    impl core::fmt::Debug for Segd2l {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd2l").field("segd2l", &self.segd2l()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd2l {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd2l {{ segd2l: {=u32:?} }}", self.segd2l())
        }
    }
    #[doc = "Segment Data High Register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd3h(pub u32);
    impl Segd3h {
        #[doc = "COM3 Segment Data High."]
        #[must_use]
        #[inline(always)]
        pub const fn segd3h(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "COM3 Segment Data High."]
        #[inline(always)]
        pub const fn set_segd3h(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Segd3h {
        #[inline(always)]
        fn default() -> Segd3h {
            Segd3h(0)
        }
    }
    impl core::fmt::Debug for Segd3h {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd3h").field("segd3h", &self.segd3h()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd3h {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd3h {{ segd3h: {=u8:?} }}", self.segd3h())
        }
    }
    #[doc = "Segment Data Low Register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd3l(pub u32);
    impl Segd3l {
        #[doc = "COM3 Segment Data Low."]
        #[must_use]
        #[inline(always)]
        pub const fn segd3l(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "COM3 Segment Data Low."]
        #[inline(always)]
        pub const fn set_segd3l(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Segd3l {
        #[inline(always)]
        fn default() -> Segd3l {
            Segd3l(0)
        }
    }
    impl core::fmt::Debug for Segd3l {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd3l").field("segd3l", &self.segd3l()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd3l {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd3l {{ segd3l: {=u32:?} }}", self.segd3l())
        }
    }
    #[doc = "Segment Data High Register 4."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd4h(pub u32);
    impl Segd4h {
        #[doc = "COM0 Segment Data High."]
        #[must_use]
        #[inline(always)]
        pub const fn segd4h(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "COM0 Segment Data High."]
        #[inline(always)]
        pub const fn set_segd4h(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Segd4h {
        #[inline(always)]
        fn default() -> Segd4h {
            Segd4h(0)
        }
    }
    impl core::fmt::Debug for Segd4h {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd4h").field("segd4h", &self.segd4h()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd4h {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd4h {{ segd4h: {=u8:?} }}", self.segd4h())
        }
    }
    #[doc = "Segment Data Low Register 4."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd4l(pub u32);
    impl Segd4l {
        #[doc = "COM4 Segment Data."]
        #[must_use]
        #[inline(always)]
        pub const fn segd4l(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "COM4 Segment Data."]
        #[inline(always)]
        pub const fn set_segd4l(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Segd4l {
        #[inline(always)]
        fn default() -> Segd4l {
            Segd4l(0)
        }
    }
    impl core::fmt::Debug for Segd4l {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd4l").field("segd4l", &self.segd4l()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd4l {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd4l {{ segd4l: {=u32:?} }}", self.segd4l())
        }
    }
    #[doc = "Segment Data High Register 5."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd5h(pub u32);
    impl Segd5h {
        #[doc = "COM1 Segment Data High."]
        #[must_use]
        #[inline(always)]
        pub const fn segd5h(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "COM1 Segment Data High."]
        #[inline(always)]
        pub const fn set_segd5h(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Segd5h {
        #[inline(always)]
        fn default() -> Segd5h {
            Segd5h(0)
        }
    }
    impl core::fmt::Debug for Segd5h {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd5h").field("segd5h", &self.segd5h()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd5h {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd5h {{ segd5h: {=u8:?} }}", self.segd5h())
        }
    }
    #[doc = "Segment Data Low Register 5."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd5l(pub u32);
    impl Segd5l {
        #[doc = "COM5 Segment Data."]
        #[must_use]
        #[inline(always)]
        pub const fn segd5l(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "COM5 Segment Data."]
        #[inline(always)]
        pub const fn set_segd5l(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Segd5l {
        #[inline(always)]
        fn default() -> Segd5l {
            Segd5l(0)
        }
    }
    impl core::fmt::Debug for Segd5l {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd5l").field("segd5l", &self.segd5l()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd5l {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd5l {{ segd5l: {=u32:?} }}", self.segd5l())
        }
    }
    #[doc = "Segment Data High Register 6."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd6h(pub u32);
    impl Segd6h {
        #[doc = "COM2 Segment Data High."]
        #[must_use]
        #[inline(always)]
        pub const fn segd6h(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "COM2 Segment Data High."]
        #[inline(always)]
        pub const fn set_segd6h(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Segd6h {
        #[inline(always)]
        fn default() -> Segd6h {
            Segd6h(0)
        }
    }
    impl core::fmt::Debug for Segd6h {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd6h").field("segd6h", &self.segd6h()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd6h {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd6h {{ segd6h: {=u8:?} }}", self.segd6h())
        }
    }
    #[doc = "Segment Data Low Register 6."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd6l(pub u32);
    impl Segd6l {
        #[doc = "COM6 Segment Data."]
        #[must_use]
        #[inline(always)]
        pub const fn segd6l(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "COM6 Segment Data."]
        #[inline(always)]
        pub const fn set_segd6l(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Segd6l {
        #[inline(always)]
        fn default() -> Segd6l {
            Segd6l(0)
        }
    }
    impl core::fmt::Debug for Segd6l {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd6l").field("segd6l", &self.segd6l()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd6l {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd6l {{ segd6l: {=u32:?} }}", self.segd6l())
        }
    }
    #[doc = "Segment Data High Register 7."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd7h(pub u32);
    impl Segd7h {
        #[doc = "COM3 Segment Data High."]
        #[must_use]
        #[inline(always)]
        pub const fn segd7h(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "COM3 Segment Data High."]
        #[inline(always)]
        pub const fn set_segd7h(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Segd7h {
        #[inline(always)]
        fn default() -> Segd7h {
            Segd7h(0)
        }
    }
    impl core::fmt::Debug for Segd7h {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd7h").field("segd7h", &self.segd7h()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd7h {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd7h {{ segd7h: {=u8:?} }}", self.segd7h())
        }
    }
    #[doc = "Segment Data Low Register 7."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segd7l(pub u32);
    impl Segd7l {
        #[doc = "COM7 Segment Data."]
        #[must_use]
        #[inline(always)]
        pub const fn segd7l(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "COM7 Segment Data."]
        #[inline(always)]
        pub const fn set_segd7l(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Segd7l {
        #[inline(always)]
        fn default() -> Segd7l {
            Segd7l(0)
        }
    }
    impl core::fmt::Debug for Segd7l {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segd7l").field("segd7l", &self.segd7l()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segd7l {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segd7l {{ segd7l: {=u32:?} }}", self.segd7l())
        }
    }
    #[doc = "Segment Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Segen(pub u32);
    impl Segen {
        #[doc = "Segment Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn segen(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x03ff;
            val as u16
        }
        #[doc = "Segment Enable."]
        #[inline(always)]
        pub const fn set_segen(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
        }
    }
    impl Default for Segen {
        #[inline(always)]
        fn default() -> Segen {
            Segen(0)
        }
    }
    impl core::fmt::Debug for Segen {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Segen").field("segen", &self.segen()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Segen {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Segen {{ segen: {=u16:?} }}", self.segen())
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Current Animation State."]
        #[must_use]
        #[inline(always)]
        pub const fn astate(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Current Animation State."]
        #[inline(always)]
        pub const fn set_astate(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Blink State."]
        #[must_use]
        #[inline(always)]
        pub const fn blink(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Blink State."]
        #[inline(always)]
        pub const fn set_blink(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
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
                .field("astate", &self.astate())
                .field("blink", &self.blink())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ astate: {=u8:?}, blink: {=bool:?} }}",
                self.astate(),
                self.blink()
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
        #[doc = "BACTRL Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn bactrl(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "BACTRL Register Busy."]
        #[inline(always)]
        pub const fn set_bactrl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AREGA Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn arega(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AREGA Register Busy."]
        #[inline(always)]
        pub const fn set_arega(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "AREGB Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn aregb(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "AREGB Register Busy."]
        #[inline(always)]
        pub const fn set_aregb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "SEGD0L Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd0l(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD0L Register Busy."]
        #[inline(always)]
        pub const fn set_segd0l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "SEGD1L Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd1l(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD1L Register Busy."]
        #[inline(always)]
        pub const fn set_segd1l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "SEGD2L Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd2l(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD2L Register Busy."]
        #[inline(always)]
        pub const fn set_segd2l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "SEGD3L Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd3l(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD3L Register Busy."]
        #[inline(always)]
        pub const fn set_segd3l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "SEGD0H Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd0h(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD0H Register Busy."]
        #[inline(always)]
        pub const fn set_segd0h(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "SEGD1H Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd1h(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD1H Register Busy."]
        #[inline(always)]
        pub const fn set_segd1h(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "SEGD2H Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd2h(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD2H Register Busy."]
        #[inline(always)]
        pub const fn set_segd2h(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SEGD3H Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd3h(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD3H Register Busy."]
        #[inline(always)]
        pub const fn set_segd3h(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "SEGD4H Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd4h(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD4H Register Busy."]
        #[inline(always)]
        pub const fn set_segd4h(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "SEGD5H Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd5h(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD5H Register Busy."]
        #[inline(always)]
        pub const fn set_segd5h(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "SEGD6H Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd6h(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD6H Register Busy."]
        #[inline(always)]
        pub const fn set_segd6h(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "SEGD7H Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd7h(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD7H Register Busy."]
        #[inline(always)]
        pub const fn set_segd7h(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "SEGD4L Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd4l(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD4L Register Busy."]
        #[inline(always)]
        pub const fn set_segd4l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "SEGD5L Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd5l(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD5L Register Busy."]
        #[inline(always)]
        pub const fn set_segd5l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "SEGD6L Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd6l(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD6L Register Busy."]
        #[inline(always)]
        pub const fn set_segd6l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "SEGD7L Register Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn segd7l(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "SEGD7L Register Busy."]
        #[inline(always)]
        pub const fn set_segd7l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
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
                .field("bactrl", &self.bactrl())
                .field("arega", &self.arega())
                .field("aregb", &self.aregb())
                .field("segd0l", &self.segd0l())
                .field("segd1l", &self.segd1l())
                .field("segd2l", &self.segd2l())
                .field("segd3l", &self.segd3l())
                .field("segd0h", &self.segd0h())
                .field("segd1h", &self.segd1h())
                .field("segd2h", &self.segd2h())
                .field("segd3h", &self.segd3h())
                .field("segd4h", &self.segd4h())
                .field("segd5h", &self.segd5h())
                .field("segd6h", &self.segd6h())
                .field("segd7h", &self.segd7h())
                .field("segd4l", &self.segd4l())
                .field("segd5l", &self.segd5l())
                .field("segd6l", &self.segd6l())
                .field("segd7l", &self.segd7l())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Syncbusy {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Syncbusy {{ ctrl: {=bool:?}, bactrl: {=bool:?}, arega: {=bool:?}, aregb: {=bool:?}, segd0l: {=bool:?}, segd1l: {=bool:?}, segd2l: {=bool:?}, segd3l: {=bool:?}, segd0h: {=bool:?}, segd1h: {=bool:?}, segd2h: {=bool:?}, segd3h: {=bool:?}, segd4h: {=bool:?}, segd5h: {=bool:?}, segd6h: {=bool:?}, segd7h: {=bool:?}, segd4l: {=bool:?}, segd5l: {=bool:?}, segd6l: {=bool:?}, segd7l: {=bool:?} }}",
                self.ctrl(),
                self.bactrl(),
                self.arega(),
                self.aregb(),
                self.segd0l(),
                self.segd1l(),
                self.segd2l(),
                self.segd3l(),
                self.segd0h(),
                self.segd1h(),
                self.segd2h(),
                self.segd3h(),
                self.segd4h(),
                self.segd5h(),
                self.segd6h(),
                self.segd7h(),
                self.segd4l(),
                self.segd5l(),
                self.segd6l(),
                self.segd7l()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Aregasc {
        #[doc = "No Shift operation on Animation Register A."]
        Noshift = 0x0,
        #[doc = "Animation Register A is shifted left."]
        Shiftleft = 0x01,
        #[doc = "Animation Register A is shifted right."]
        Shiftright = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Aregasc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Aregasc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Aregasc {
        #[inline(always)]
        fn from(val: u8) -> Aregasc {
            Aregasc::from_bits(val)
        }
    }
    impl From<Aregasc> for u8 {
        #[inline(always)]
        fn from(val: Aregasc) -> u8 {
            Aregasc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Aregbsc {
        #[doc = "No Shift operation on Animation Register B."]
        Noshift = 0x0,
        #[doc = "Animation Register B is shifted left."]
        Shiftleft = 0x01,
        #[doc = "Animation Register B is shifted right."]
        Shiftright = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Aregbsc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Aregbsc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Aregbsc {
        #[inline(always)]
        fn from(val: u8) -> Aregbsc {
            Aregbsc::from_bits(val)
        }
    }
    impl From<Aregbsc> for u8 {
        #[inline(always)]
        fn from(val: Aregbsc) -> u8 {
            Aregbsc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bias {
        #[doc = "Static."]
        Static = 0x0,
        #[doc = "1/2 Bias."]
        Onehalf = 0x01,
        #[doc = "1/3 Bias."]
        Onethird = 0x02,
        #[doc = "1/4 Bias."]
        Onefourth = 0x03,
    }
    impl Bias {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bias {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bias {
        #[inline(always)]
        fn from(val: u8) -> Bias {
            Bias::from_bits(val)
        }
    }
    impl From<Bias> for u8 {
        #[inline(always)]
        fn from(val: Bias) -> u8 {
            Bias::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Conlev {
        #[doc = "Minimum contrast."]
        Min = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        _RESERVED_10 = 0x10,
        _RESERVED_11 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        #[doc = "Maximum contrast."]
        Max = 0x1f,
    }
    impl Conlev {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Conlev {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Conlev {
        #[inline(always)]
        fn from(val: u8) -> Conlev {
            Conlev::from_bits(val)
        }
    }
    impl From<Conlev> for u8 {
        #[inline(always)]
        fn from(val: Conlev) -> u8 {
            Conlev::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Fcpresc {
        #[doc = "CLKFC = CLKFRAME / 1."]
        Div1 = 0x0,
        #[doc = "CLKFC = CLKFRAME / 2."]
        Div2 = 0x01,
        #[doc = "CLKFC = CLKFRAME / 4."]
        Div4 = 0x02,
        #[doc = "CLKFC = CLKFRAME / 8."]
        Div8 = 0x03,
    }
    impl Fcpresc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Fcpresc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Fcpresc {
        #[inline(always)]
        fn from(val: u8) -> Fcpresc {
            Fcpresc::from_bits(val)
        }
    }
    impl From<Fcpresc> for u8 {
        #[inline(always)]
        fn from(val: Fcpresc) -> u8 {
            Fcpresc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mux {
        #[doc = "Static."]
        Static = 0x0,
        #[doc = "Duplex."]
        Duplex = 0x01,
        #[doc = "Triplex."]
        Triplex = 0x02,
        #[doc = "Quadruplex."]
        Quadruplex = 0x03,
    }
    impl Mux {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mux {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mux {
        #[inline(always)]
        fn from(val: u8) -> Mux {
            Mux::from_bits(val)
        }
    }
    impl From<Mux> for u8 {
        #[inline(always)]
        fn from(val: Mux) -> u8 {
            Mux::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Udctrl {
        #[doc = "The data transfer is controlled by SW. Transfer is performed as soon as possible."]
        Regular = 0x0,
        #[doc = "The data transfer is done at the next event triggered by the Frame Counter."]
        Fcevent = 0x01,
        #[doc = "The data transfer is done continuously at every LCD frame start."]
        Framestart = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Udctrl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Udctrl {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Udctrl {
        #[inline(always)]
        fn from(val: u8) -> Udctrl {
            Udctrl::from_bits(val)
        }
    }
    impl From<Udctrl> for u8 {
        #[inline(always)]
        fn from(val: Udctrl) -> u8 {
            Udctrl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Vblev {
        #[doc = "Minimum boost level."]
        Level0 = 0x0,
        Level1 = 0x01,
        Level2 = 0x02,
        Level3 = 0x03,
        Level4 = 0x04,
        Level5 = 0x05,
        Level6 = 0x06,
        #[doc = "Maximum boost level."]
        Level7 = 0x07,
    }
    impl Vblev {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Vblev {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Vblev {
        #[inline(always)]
        fn from(val: u8) -> Vblev {
            Vblev::from_bits(val)
        }
    }
    impl From<Vblev> for u8 {
        #[inline(always)]
        fn from(val: Vblev) -> u8 {
            Vblev::to_bits(val)
        }
    }
}
