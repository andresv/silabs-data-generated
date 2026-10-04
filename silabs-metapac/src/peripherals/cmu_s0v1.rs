#[doc = "CMU peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmu {
    ptr: *mut u8,
}
unsafe impl Send for Cmu {}
unsafe impl Sync for Cmu {}
impl Cmu {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "CMU Control Register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "High Frequency Core Clock Division Register."]
    #[inline(always)]
    pub const fn hfcoreclkdiv(self) -> crate::common::Reg<regs::Hfcoreclkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "High Frequency Peripheral Clock Division Register."]
    #[inline(always)]
    pub const fn hfperclkdiv(self) -> crate::common::Reg<regs::Hfperclkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "HFRCO Control Register."]
    #[inline(always)]
    pub const fn hfrcoctrl(self) -> crate::common::Reg<regs::Hfrcoctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "LFRCO Control Register."]
    #[inline(always)]
    pub const fn lfrcoctrl(self) -> crate::common::Reg<regs::Lfrcoctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "AUXHFRCO Control Register."]
    #[inline(always)]
    pub const fn auxhfrcoctrl(self) -> crate::common::Reg<regs::Auxhfrcoctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Calibration Control Register."]
    #[inline(always)]
    pub const fn calctrl(self) -> crate::common::Reg<regs::Calctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Calibration Counter Register."]
    #[inline(always)]
    pub const fn calcnt(self) -> crate::common::Reg<regs::Calcnt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Oscillator Enable/Disable Command Register."]
    #[inline(always)]
    pub const fn oscencmd(self) -> crate::common::Reg<regs::Oscencmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Low Frequency Clock Select Register."]
    #[inline(always)]
    pub const fn lfclksel(self) -> crate::common::Reg<regs::Lfclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "High Frequency Core Clock Enable Register 0."]
    #[inline(always)]
    pub const fn hfcoreclken0(self) -> crate::common::Reg<regs::Hfcoreclken0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "High Frequency Peripheral Clock Enable Register 0."]
    #[inline(always)]
    pub const fn hfperclken0(self) -> crate::common::Reg<regs::Hfperclken0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Synchronization Busy Register."]
    #[inline(always)]
    pub const fn syncbusy(self) -> crate::common::Reg<regs::Syncbusy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Freeze Register."]
    #[inline(always)]
    pub const fn freeze(self) -> crate::common::Reg<regs::Freeze, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Low Frequency A Clock Enable Register 0 (Async Reg)."]
    #[inline(always)]
    pub const fn lfaclken0(self) -> crate::common::Reg<regs::Lfaclken0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Low Frequency B Clock Enable Register 0 (Async Reg)."]
    #[inline(always)]
    pub const fn lfbclken0(self) -> crate::common::Reg<regs::Lfbclken0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Low Frequency A Prescaler Register 0 (Async Reg)."]
    #[inline(always)]
    pub const fn lfapresc0(self) -> crate::common::Reg<regs::Lfapresc0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "Low Frequency B Prescaler Register 0 (Async Reg)."]
    #[inline(always)]
    pub const fn lfbpresc0(self) -> crate::common::Reg<regs::Lfbpresc0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "PCNT Control Register."]
    #[inline(always)]
    pub const fn pcntctrl(self) -> crate::common::Reg<regs::Pcntctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "LCD Control Register."]
    #[inline(always)]
    pub const fn lcdctrl(self) -> crate::common::Reg<regs::Lcdctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "Configuration Lock Register."]
    #[inline(always)]
    pub const fn lock(self) -> crate::common::Reg<regs::Lock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
}
pub mod regs {
    #[doc = "AUXHFRCO Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Auxhfrcoctrl(pub u32);
    impl Auxhfrcoctrl {
        #[doc = "AUXHFRCO Tuning Value."]
        #[must_use]
        #[inline(always)]
        pub const fn tuning(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "AUXHFRCO Tuning Value."]
        #[inline(always)]
        pub const fn set_tuning(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "AUXHFRCO Band Select."]
        #[must_use]
        #[inline(always)]
        pub const fn band(&self) -> super::vals::AuxhfrcoctrlBand {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::AuxhfrcoctrlBand::from_bits(val as u8)
        }
        #[doc = "AUXHFRCO Band Select."]
        #[inline(always)]
        pub const fn set_band(&mut self, val: super::vals::AuxhfrcoctrlBand) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
    }
    impl Default for Auxhfrcoctrl {
        #[inline(always)]
        fn default() -> Auxhfrcoctrl {
            Auxhfrcoctrl(0)
        }
    }
    impl core::fmt::Debug for Auxhfrcoctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Auxhfrcoctrl")
                .field("tuning", &self.tuning())
                .field("band", &self.band())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Auxhfrcoctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Auxhfrcoctrl {{ tuning: {=u8:?}, band: {:?} }}",
                self.tuning(),
                self.band()
            )
        }
    }
    #[doc = "Calibration Counter Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Calcnt(pub u32);
    impl Calcnt {
        #[doc = "Calibration Counter."]
        #[must_use]
        #[inline(always)]
        pub const fn calcnt(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x000f_ffff;
            val as u32
        }
        #[doc = "Calibration Counter."]
        #[inline(always)]
        pub const fn set_calcnt(&mut self, val: u32) {
            self.0 = (self.0 & !(0x000f_ffff << 0usize)) | (((val as u32) & 0x000f_ffff) << 0usize);
        }
    }
    impl Default for Calcnt {
        #[inline(always)]
        fn default() -> Calcnt {
            Calcnt(0)
        }
    }
    impl core::fmt::Debug for Calcnt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Calcnt").field("calcnt", &self.calcnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Calcnt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Calcnt {{ calcnt: {=u32:?} }}", self.calcnt())
        }
    }
    #[doc = "Calibration Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Calctrl(pub u32);
    impl Calctrl {
        #[doc = "Calibration Up-counter Select."]
        #[must_use]
        #[inline(always)]
        pub const fn upsel(&self) -> super::vals::Upsel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Upsel::from_bits(val as u8)
        }
        #[doc = "Calibration Up-counter Select."]
        #[inline(always)]
        pub const fn set_upsel(&mut self, val: super::vals::Upsel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Calibration Down-counter Select."]
        #[must_use]
        #[inline(always)]
        pub const fn downsel(&self) -> super::vals::Downsel {
            let val = (self.0 >> 3usize) & 0x07;
            super::vals::Downsel::from_bits(val as u8)
        }
        #[doc = "Calibration Down-counter Select."]
        #[inline(always)]
        pub const fn set_downsel(&mut self, val: super::vals::Downsel) {
            self.0 = (self.0 & !(0x07 << 3usize)) | (((val.to_bits() as u32) & 0x07) << 3usize);
        }
        #[doc = "Continuous Calibration."]
        #[must_use]
        #[inline(always)]
        pub const fn cont(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Continuous Calibration."]
        #[inline(always)]
        pub const fn set_cont(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for Calctrl {
        #[inline(always)]
        fn default() -> Calctrl {
            Calctrl(0)
        }
    }
    impl core::fmt::Debug for Calctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Calctrl")
                .field("upsel", &self.upsel())
                .field("downsel", &self.downsel())
                .field("cont", &self.cont())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Calctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Calctrl {{ upsel: {:?}, downsel: {:?}, cont: {=bool:?} }}",
                self.upsel(),
                self.downsel(),
                self.cont()
            )
        }
    }
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "HFCLK Select."]
        #[must_use]
        #[inline(always)]
        pub const fn hfclksel(&self) -> super::vals::Hfclksel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Hfclksel::from_bits(val as u8)
        }
        #[doc = "HFCLK Select."]
        #[inline(always)]
        pub const fn set_hfclksel(&mut self, val: super::vals::Hfclksel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Calibration Start."]
        #[must_use]
        #[inline(always)]
        pub const fn calstart(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Calibration Start."]
        #[inline(always)]
        pub const fn set_calstart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Calibration Stop."]
        #[must_use]
        #[inline(always)]
        pub const fn calstop(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Calibration Stop."]
        #[inline(always)]
        pub const fn set_calstop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "USB Core Clock Select."]
        #[must_use]
        #[inline(always)]
        pub const fn usbcclksel(&self) -> super::vals::Usbcclksel {
            let val = (self.0 >> 5usize) & 0x07;
            super::vals::Usbcclksel::from_bits(val as u8)
        }
        #[doc = "USB Core Clock Select."]
        #[inline(always)]
        pub const fn set_usbcclksel(&mut self, val: super::vals::Usbcclksel) {
            self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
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
                .field("hfclksel", &self.hfclksel())
                .field("calstart", &self.calstart())
                .field("calstop", &self.calstop())
                .field("usbcclksel", &self.usbcclksel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ hfclksel: {:?}, calstart: {=bool:?}, calstop: {=bool:?}, usbcclksel: {:?} }}",
                self.hfclksel(),
                self.calstart(),
                self.calstop(),
                self.usbcclksel()
            )
        }
    }
    #[doc = "CMU Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "HFXO Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxomode(&self) -> super::vals::Hfxomode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Hfxomode::from_bits(val as u8)
        }
        #[doc = "HFXO Mode."]
        #[inline(always)]
        pub const fn set_hfxomode(&mut self, val: super::vals::Hfxomode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "HFXO Start-up Boost Current."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxoboost(&self) -> super::vals::Hfxoboost {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Hfxoboost::from_bits(val as u8)
        }
        #[doc = "HFXO Start-up Boost Current."]
        #[inline(always)]
        pub const fn set_hfxoboost(&mut self, val: super::vals::Hfxoboost) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "HFXO Boost Buffer Current."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxobufcur(&self) -> super::vals::Hfxobufcur {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::Hfxobufcur::from_bits(val as u8)
        }
        #[doc = "HFXO Boost Buffer Current."]
        #[inline(always)]
        pub const fn set_hfxobufcur(&mut self, val: super::vals::Hfxobufcur) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
        #[doc = "HFXO Glitch Detector Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxoglitchdeten(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "HFXO Glitch Detector Enable."]
        #[inline(always)]
        pub const fn set_hfxoglitchdeten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "HFXO Timeout."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxotimeout(&self) -> super::vals::Hfxotimeout {
            let val = (self.0 >> 9usize) & 0x03;
            super::vals::Hfxotimeout::from_bits(val as u8)
        }
        #[doc = "HFXO Timeout."]
        #[inline(always)]
        pub const fn set_hfxotimeout(&mut self, val: super::vals::Hfxotimeout) {
            self.0 = (self.0 & !(0x03 << 9usize)) | (((val.to_bits() as u32) & 0x03) << 9usize);
        }
        #[doc = "LFXO Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxomode(&self) -> super::vals::Lfxomode {
            let val = (self.0 >> 11usize) & 0x03;
            super::vals::Lfxomode::from_bits(val as u8)
        }
        #[doc = "LFXO Mode."]
        #[inline(always)]
        pub const fn set_lfxomode(&mut self, val: super::vals::Lfxomode) {
            self.0 = (self.0 & !(0x03 << 11usize)) | (((val.to_bits() as u32) & 0x03) << 11usize);
        }
        #[doc = "LFXO Start-up Boost Current."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxoboost(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO Start-up Boost Current."]
        #[inline(always)]
        pub const fn set_lfxoboost(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "HFCLK Division."]
        #[must_use]
        #[inline(always)]
        pub const fn hfclkdiv(&self) -> u8 {
            let val = (self.0 >> 14usize) & 0x07;
            val as u8
        }
        #[doc = "HFCLK Division."]
        #[inline(always)]
        pub const fn set_hfclkdiv(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 14usize)) | (((val as u32) & 0x07) << 14usize);
        }
        #[doc = "LFXO Boost Buffer Current."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxobufcur(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO Boost Buffer Current."]
        #[inline(always)]
        pub const fn set_lfxobufcur(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "LFXO Timeout."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxotimeout(&self) -> super::vals::Lfxotimeout {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Lfxotimeout::from_bits(val as u8)
        }
        #[doc = "LFXO Timeout."]
        #[inline(always)]
        pub const fn set_lfxotimeout(&mut self, val: super::vals::Lfxotimeout) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Clock Output Select 0."]
        #[must_use]
        #[inline(always)]
        pub const fn clkoutsel0(&self) -> super::vals::Clkoutsel0 {
            let val = (self.0 >> 20usize) & 0x07;
            super::vals::Clkoutsel0::from_bits(val as u8)
        }
        #[doc = "Clock Output Select 0."]
        #[inline(always)]
        pub const fn set_clkoutsel0(&mut self, val: super::vals::Clkoutsel0) {
            self.0 = (self.0 & !(0x07 << 20usize)) | (((val.to_bits() as u32) & 0x07) << 20usize);
        }
        #[doc = "Clock Output Select 1."]
        #[must_use]
        #[inline(always)]
        pub const fn clkoutsel1(&self) -> super::vals::Clkoutsel1 {
            let val = (self.0 >> 23usize) & 0x0f;
            super::vals::Clkoutsel1::from_bits(val as u8)
        }
        #[doc = "Clock Output Select 1."]
        #[inline(always)]
        pub const fn set_clkoutsel1(&mut self, val: super::vals::Clkoutsel1) {
            self.0 = (self.0 & !(0x0f << 23usize)) | (((val.to_bits() as u32) & 0x0f) << 23usize);
        }
        #[doc = "Debug Clock."]
        #[must_use]
        #[inline(always)]
        pub const fn dbgclk(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Debug Clock."]
        #[inline(always)]
        pub const fn set_dbgclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "High-Frequency LE Interface."]
        #[must_use]
        #[inline(always)]
        pub const fn hfle(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "High-Frequency LE Interface."]
        #[inline(always)]
        pub const fn set_hfle(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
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
                .field("hfxomode", &self.hfxomode())
                .field("hfxoboost", &self.hfxoboost())
                .field("hfxobufcur", &self.hfxobufcur())
                .field("hfxoglitchdeten", &self.hfxoglitchdeten())
                .field("hfxotimeout", &self.hfxotimeout())
                .field("lfxomode", &self.lfxomode())
                .field("lfxoboost", &self.lfxoboost())
                .field("hfclkdiv", &self.hfclkdiv())
                .field("lfxobufcur", &self.lfxobufcur())
                .field("lfxotimeout", &self.lfxotimeout())
                .field("clkoutsel0", &self.clkoutsel0())
                .field("clkoutsel1", &self.clkoutsel1())
                .field("dbgclk", &self.dbgclk())
                .field("hfle", &self.hfle())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ hfxomode: {:?}, hfxoboost: {:?}, hfxobufcur: {:?}, hfxoglitchdeten: {=bool:?}, hfxotimeout: {:?}, lfxomode: {:?}, lfxoboost: {=bool:?}, hfclkdiv: {=u8:?}, lfxobufcur: {=bool:?}, lfxotimeout: {:?}, clkoutsel0: {:?}, clkoutsel1: {:?}, dbgclk: {=bool:?}, hfle: {=bool:?} }}",
                self.hfxomode(),
                self.hfxoboost(),
                self.hfxobufcur(),
                self.hfxoglitchdeten(),
                self.hfxotimeout(),
                self.lfxomode(),
                self.lfxoboost(),
                self.hfclkdiv(),
                self.lfxobufcur(),
                self.lfxotimeout(),
                self.clkoutsel0(),
                self.clkoutsel1(),
                self.dbgclk(),
                self.hfle()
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
    #[doc = "High Frequency Core Clock Division Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfcoreclkdiv(pub u32);
    impl Hfcoreclkdiv {
        #[doc = "HFCORECLK Divider."]
        #[must_use]
        #[inline(always)]
        pub const fn hfcoreclkdiv(&self) -> super::vals::Hfcoreclkdiv {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::Hfcoreclkdiv::from_bits(val as u8)
        }
        #[doc = "HFCORECLK Divider."]
        #[inline(always)]
        pub const fn set_hfcoreclkdiv(&mut self, val: super::vals::Hfcoreclkdiv) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "Additional Division Factor For HFCORECLKLE."]
        #[must_use]
        #[inline(always)]
        pub const fn hfcoreclklediv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Additional Division Factor For HFCORECLKLE."]
        #[inline(always)]
        pub const fn set_hfcoreclklediv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Hfcoreclkdiv {
        #[inline(always)]
        fn default() -> Hfcoreclkdiv {
            Hfcoreclkdiv(0)
        }
    }
    impl core::fmt::Debug for Hfcoreclkdiv {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfcoreclkdiv")
                .field("hfcoreclkdiv", &self.hfcoreclkdiv())
                .field("hfcoreclklediv", &self.hfcoreclklediv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfcoreclkdiv {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfcoreclkdiv {{ hfcoreclkdiv: {:?}, hfcoreclklediv: {=bool:?} }}",
                self.hfcoreclkdiv(),
                self.hfcoreclklediv()
            )
        }
    }
    #[doc = "High Frequency Core Clock Enable Register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfcoreclken0(pub u32);
    impl Hfcoreclken0 {
        #[doc = "Direct Memory Access Controller Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dma(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Direct Memory Access Controller Clock Enable."]
        #[inline(always)]
        pub const fn set_dma(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Advanced Encryption Standard Accelerator Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn aes(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Advanced Encryption Standard Accelerator Clock Enable."]
        #[inline(always)]
        pub const fn set_aes(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Universal Serial Bus Interface Core Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usbc(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Universal Serial Bus Interface Core Clock Enable."]
        #[inline(always)]
        pub const fn set_usbc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Universal Serial Bus Interface Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usb(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Universal Serial Bus Interface Clock Enable."]
        #[inline(always)]
        pub const fn set_usb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Low Energy Peripheral Interface Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn le(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Low Energy Peripheral Interface Clock Enable."]
        #[inline(always)]
        pub const fn set_le(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "External Bus Interface Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ebi(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "External Bus Interface Clock Enable."]
        #[inline(always)]
        pub const fn set_ebi(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Hfcoreclken0 {
        #[inline(always)]
        fn default() -> Hfcoreclken0 {
            Hfcoreclken0(0)
        }
    }
    impl core::fmt::Debug for Hfcoreclken0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfcoreclken0")
                .field("dma", &self.dma())
                .field("aes", &self.aes())
                .field("usbc", &self.usbc())
                .field("usb", &self.usb())
                .field("le", &self.le())
                .field("ebi", &self.ebi())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfcoreclken0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfcoreclken0 {{ dma: {=bool:?}, aes: {=bool:?}, usbc: {=bool:?}, usb: {=bool:?}, le: {=bool:?}, ebi: {=bool:?} }}",
                self.dma(),
                self.aes(),
                self.usbc(),
                self.usb(),
                self.le(),
                self.ebi()
            )
        }
    }
    #[doc = "High Frequency Peripheral Clock Division Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfperclkdiv(pub u32);
    impl Hfperclkdiv {
        #[doc = "HFPERCLK Divider."]
        #[must_use]
        #[inline(always)]
        pub const fn hfperclkdiv(&self) -> super::vals::Hfperclkdiv {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::Hfperclkdiv::from_bits(val as u8)
        }
        #[doc = "HFPERCLK Divider."]
        #[inline(always)]
        pub const fn set_hfperclkdiv(&mut self, val: super::vals::Hfperclkdiv) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "HFPERCLK Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hfperclken(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "HFPERCLK Enable."]
        #[inline(always)]
        pub const fn set_hfperclken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Hfperclkdiv {
        #[inline(always)]
        fn default() -> Hfperclkdiv {
            Hfperclkdiv(0)
        }
    }
    impl core::fmt::Debug for Hfperclkdiv {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfperclkdiv")
                .field("hfperclkdiv", &self.hfperclkdiv())
                .field("hfperclken", &self.hfperclken())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfperclkdiv {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfperclkdiv {{ hfperclkdiv: {:?}, hfperclken: {=bool:?} }}",
                self.hfperclkdiv(),
                self.hfperclken()
            )
        }
    }
    #[doc = "High Frequency Peripheral Clock Enable Register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfperclken0(pub u32);
    impl Hfperclken0 {
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usart0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0 Clock Enable."]
        #[inline(always)]
        pub const fn set_usart0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usart1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1 Clock Enable."]
        #[inline(always)]
        pub const fn set_usart1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usart2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2 Clock Enable."]
        #[inline(always)]
        pub const fn set_usart2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Universal Asynchronous Receiver/Transmitter 0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn uart0(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Universal Asynchronous Receiver/Transmitter 0 Clock Enable."]
        #[inline(always)]
        pub const fn set_uart0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Universal Asynchronous Receiver/Transmitter 1 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn uart1(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Universal Asynchronous Receiver/Transmitter 1 Clock Enable."]
        #[inline(always)]
        pub const fn set_uart1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Timer 0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn timer0(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Timer 0 Clock Enable."]
        #[inline(always)]
        pub const fn set_timer0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Timer 1 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn timer1(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Timer 1 Clock Enable."]
        #[inline(always)]
        pub const fn set_timer1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Timer 2 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn timer2(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Timer 2 Clock Enable."]
        #[inline(always)]
        pub const fn set_timer2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Timer 3 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn timer3(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Timer 3 Clock Enable."]
        #[inline(always)]
        pub const fn set_timer3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Analog Comparator 0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn acmp0(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Analog Comparator 0 Clock Enable."]
        #[inline(always)]
        pub const fn set_acmp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Analog Comparator 1 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn acmp1(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Analog Comparator 1 Clock Enable."]
        #[inline(always)]
        pub const fn set_acmp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "I2C 0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c0(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "I2C 0 Clock Enable."]
        #[inline(always)]
        pub const fn set_i2c0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "I2C 1 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "I2C 1 Clock Enable."]
        #[inline(always)]
        pub const fn set_i2c1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "General purpose Input/Output Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn gpio(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "General purpose Input/Output Clock Enable."]
        #[inline(always)]
        pub const fn set_gpio(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Voltage Comparator Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vcmp(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage Comparator Clock Enable."]
        #[inline(always)]
        pub const fn set_vcmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Peripheral Reflex System Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prs(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Peripheral Reflex System Clock Enable."]
        #[inline(always)]
        pub const fn set_prs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Analog to Digital Converter 0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn adc0(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Analog to Digital Converter 0 Clock Enable."]
        #[inline(always)]
        pub const fn set_adc0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Digital to Analog Converter 0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dac0(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Digital to Analog Converter 0 Clock Enable."]
        #[inline(always)]
        pub const fn set_dac0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for Hfperclken0 {
        #[inline(always)]
        fn default() -> Hfperclken0 {
            Hfperclken0(0)
        }
    }
    impl core::fmt::Debug for Hfperclken0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfperclken0")
                .field("usart0", &self.usart0())
                .field("usart1", &self.usart1())
                .field("usart2", &self.usart2())
                .field("uart0", &self.uart0())
                .field("uart1", &self.uart1())
                .field("timer0", &self.timer0())
                .field("timer1", &self.timer1())
                .field("timer2", &self.timer2())
                .field("timer3", &self.timer3())
                .field("acmp0", &self.acmp0())
                .field("acmp1", &self.acmp1())
                .field("i2c0", &self.i2c0())
                .field("i2c1", &self.i2c1())
                .field("gpio", &self.gpio())
                .field("vcmp", &self.vcmp())
                .field("prs", &self.prs())
                .field("adc0", &self.adc0())
                .field("dac0", &self.dac0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfperclken0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfperclken0 {{ usart0: {=bool:?}, usart1: {=bool:?}, usart2: {=bool:?}, uart0: {=bool:?}, uart1: {=bool:?}, timer0: {=bool:?}, timer1: {=bool:?}, timer2: {=bool:?}, timer3: {=bool:?}, acmp0: {=bool:?}, acmp1: {=bool:?}, i2c0: {=bool:?}, i2c1: {=bool:?}, gpio: {=bool:?}, vcmp: {=bool:?}, prs: {=bool:?}, adc0: {=bool:?}, dac0: {=bool:?} }}",
                self.usart0(),
                self.usart1(),
                self.usart2(),
                self.uart0(),
                self.uart1(),
                self.timer0(),
                self.timer1(),
                self.timer2(),
                self.timer3(),
                self.acmp0(),
                self.acmp1(),
                self.i2c0(),
                self.i2c1(),
                self.gpio(),
                self.vcmp(),
                self.prs(),
                self.adc0(),
                self.dac0()
            )
        }
    }
    #[doc = "HFRCO Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfrcoctrl(pub u32);
    impl Hfrcoctrl {
        #[doc = "HFRCO Tuning Value."]
        #[must_use]
        #[inline(always)]
        pub const fn tuning(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "HFRCO Tuning Value."]
        #[inline(always)]
        pub const fn set_tuning(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "HFRCO Band Select."]
        #[must_use]
        #[inline(always)]
        pub const fn band(&self) -> super::vals::HfrcoctrlBand {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::HfrcoctrlBand::from_bits(val as u8)
        }
        #[doc = "HFRCO Band Select."]
        #[inline(always)]
        pub const fn set_band(&mut self, val: super::vals::HfrcoctrlBand) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "HFRCO Start-up Delay."]
        #[must_use]
        #[inline(always)]
        pub const fn sudelay(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x1f;
            val as u8
        }
        #[doc = "HFRCO Start-up Delay."]
        #[inline(always)]
        pub const fn set_sudelay(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 12usize)) | (((val as u32) & 0x1f) << 12usize);
        }
    }
    impl Default for Hfrcoctrl {
        #[inline(always)]
        fn default() -> Hfrcoctrl {
            Hfrcoctrl(0)
        }
    }
    impl core::fmt::Debug for Hfrcoctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfrcoctrl")
                .field("tuning", &self.tuning())
                .field("band", &self.band())
                .field("sudelay", &self.sudelay())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfrcoctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfrcoctrl {{ tuning: {=u8:?}, band: {:?}, sudelay: {=u8:?} }}",
                self.tuning(),
                self.band(),
                self.sudelay()
            )
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "HFRCO Ready Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hfrcordy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "HFRCO Ready Interrupt Enable."]
        #[inline(always)]
        pub const fn set_hfrcordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "HFXO Ready Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxordy(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "HFXO Ready Interrupt Enable."]
        #[inline(always)]
        pub const fn set_hfxordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "LFRCO Ready Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lfrcordy(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "LFRCO Ready Interrupt Enable."]
        #[inline(always)]
        pub const fn set_lfrcordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "LFXO Ready Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxordy(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO Ready Interrupt Enable."]
        #[inline(always)]
        pub const fn set_lfxordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "AUXHFRCO Ready Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn auxhfrcordy(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "AUXHFRCO Ready Interrupt Enable."]
        #[inline(always)]
        pub const fn set_auxhfrcordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Calibration Ready Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn calrdy(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Calibration Ready Interrupt Enable."]
        #[inline(always)]
        pub const fn set_calrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Calibration Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn calof(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Calibration Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_calof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "USBC HFCLK Selected Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usbchfclksel(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "USBC HFCLK Selected Interrupt Enable."]
        #[inline(always)]
        pub const fn set_usbchfclksel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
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
                .field("hfrcordy", &self.hfrcordy())
                .field("hfxordy", &self.hfxordy())
                .field("lfrcordy", &self.lfrcordy())
                .field("lfxordy", &self.lfxordy())
                .field("auxhfrcordy", &self.auxhfrcordy())
                .field("calrdy", &self.calrdy())
                .field("calof", &self.calof())
                .field("usbchfclksel", &self.usbchfclksel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ hfrcordy: {=bool:?}, hfxordy: {=bool:?}, lfrcordy: {=bool:?}, lfxordy: {=bool:?}, auxhfrcordy: {=bool:?}, calrdy: {=bool:?}, calof: {=bool:?}, usbchfclksel: {=bool:?} }}",
                self.hfrcordy(),
                self.hfxordy(),
                self.lfrcordy(),
                self.lfxordy(),
                self.auxhfrcordy(),
                self.calrdy(),
                self.calof(),
                self.usbchfclksel()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "HFRCO Ready Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn hfrcordy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "HFRCO Ready Interrupt Flag."]
        #[inline(always)]
        pub const fn set_hfrcordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "HFXO Ready Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxordy(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "HFXO Ready Interrupt Flag."]
        #[inline(always)]
        pub const fn set_hfxordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "LFRCO Ready Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn lfrcordy(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "LFRCO Ready Interrupt Flag."]
        #[inline(always)]
        pub const fn set_lfrcordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "LFXO Ready Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxordy(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO Ready Interrupt Flag."]
        #[inline(always)]
        pub const fn set_lfxordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "AUXHFRCO Ready Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn auxhfrcordy(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "AUXHFRCO Ready Interrupt Flag."]
        #[inline(always)]
        pub const fn set_auxhfrcordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Calibration Ready Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn calrdy(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Calibration Ready Interrupt Flag."]
        #[inline(always)]
        pub const fn set_calrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Calibration Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn calof(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Calibration Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_calof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "USBC HFCLK Selected Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn usbchfclksel(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "USBC HFCLK Selected Interrupt Flag."]
        #[inline(always)]
        pub const fn set_usbchfclksel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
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
                .field("hfrcordy", &self.hfrcordy())
                .field("hfxordy", &self.hfxordy())
                .field("lfrcordy", &self.lfrcordy())
                .field("lfxordy", &self.lfxordy())
                .field("auxhfrcordy", &self.auxhfrcordy())
                .field("calrdy", &self.calrdy())
                .field("calof", &self.calof())
                .field("usbchfclksel", &self.usbchfclksel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ hfrcordy: {=bool:?}, hfxordy: {=bool:?}, lfrcordy: {=bool:?}, lfxordy: {=bool:?}, auxhfrcordy: {=bool:?}, calrdy: {=bool:?}, calof: {=bool:?}, usbchfclksel: {=bool:?} }}",
                self.hfrcordy(),
                self.hfxordy(),
                self.lfrcordy(),
                self.lfxordy(),
                self.auxhfrcordy(),
                self.calrdy(),
                self.calof(),
                self.usbchfclksel()
            )
        }
    }
    #[doc = "LCD Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lcdctrl(pub u32);
    impl Lcdctrl {
        #[doc = "Frame Rate Control."]
        #[must_use]
        #[inline(always)]
        pub const fn fdiv(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Frame Rate Control."]
        #[inline(always)]
        pub const fn set_fdiv(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[doc = "Voltage Boost Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vboosten(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage Boost Enable."]
        #[inline(always)]
        pub const fn set_vboosten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Voltage Boost Frequency Division."]
        #[must_use]
        #[inline(always)]
        pub const fn vbfdiv(&self) -> super::vals::Vbfdiv {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Vbfdiv::from_bits(val as u8)
        }
        #[doc = "Voltage Boost Frequency Division."]
        #[inline(always)]
        pub const fn set_vbfdiv(&mut self, val: super::vals::Vbfdiv) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
    }
    impl Default for Lcdctrl {
        #[inline(always)]
        fn default() -> Lcdctrl {
            Lcdctrl(0)
        }
    }
    impl core::fmt::Debug for Lcdctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lcdctrl")
                .field("fdiv", &self.fdiv())
                .field("vboosten", &self.vboosten())
                .field("vbfdiv", &self.vbfdiv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lcdctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lcdctrl {{ fdiv: {=u8:?}, vboosten: {=bool:?}, vbfdiv: {:?} }}",
                self.fdiv(),
                self.vboosten(),
                self.vbfdiv()
            )
        }
    }
    #[doc = "Low Frequency A Clock Enable Register 0 (Async Reg)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lfaclken0(pub u32);
    impl Lfaclken0 {
        #[doc = "Low Energy Sensor Interface Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lesense(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Low Energy Sensor Interface Clock Enable."]
        #[inline(always)]
        pub const fn set_lesense(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Real-Time Counter Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rtc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Real-Time Counter Clock Enable."]
        #[inline(always)]
        pub const fn set_rtc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Low Energy Timer 0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn letimer0(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Low Energy Timer 0 Clock Enable."]
        #[inline(always)]
        pub const fn set_letimer0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Liquid Crystal Display Controller Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lcd(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Liquid Crystal Display Controller Clock Enable."]
        #[inline(always)]
        pub const fn set_lcd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Lfaclken0 {
        #[inline(always)]
        fn default() -> Lfaclken0 {
            Lfaclken0(0)
        }
    }
    impl core::fmt::Debug for Lfaclken0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lfaclken0")
                .field("lesense", &self.lesense())
                .field("rtc", &self.rtc())
                .field("letimer0", &self.letimer0())
                .field("lcd", &self.lcd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lfaclken0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lfaclken0 {{ lesense: {=bool:?}, rtc: {=bool:?}, letimer0: {=bool:?}, lcd: {=bool:?} }}",
                self.lesense(),
                self.rtc(),
                self.letimer0(),
                self.lcd()
            )
        }
    }
    #[doc = "Low Frequency A Prescaler Register 0 (Async Reg)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lfapresc0(pub u32);
    impl Lfapresc0 {
        #[doc = "Low Energy Sensor Interface Prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn lesense(&self) -> super::vals::Lesense {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Lesense::from_bits(val as u8)
        }
        #[doc = "Low Energy Sensor Interface Prescaler."]
        #[inline(always)]
        pub const fn set_lesense(&mut self, val: super::vals::Lesense) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Real-Time Counter Prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn rtc(&self) -> super::vals::Rtc {
            let val = (self.0 >> 4usize) & 0x0f;
            super::vals::Rtc::from_bits(val as u8)
        }
        #[doc = "Real-Time Counter Prescaler."]
        #[inline(always)]
        pub const fn set_rtc(&mut self, val: super::vals::Rtc) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val.to_bits() as u32) & 0x0f) << 4usize);
        }
        #[doc = "Low Energy Timer 0 Prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn letimer0(&self) -> super::vals::Letimer0 {
            let val = (self.0 >> 8usize) & 0x0f;
            super::vals::Letimer0::from_bits(val as u8)
        }
        #[doc = "Low Energy Timer 0 Prescaler."]
        #[inline(always)]
        pub const fn set_letimer0(&mut self, val: super::vals::Letimer0) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val.to_bits() as u32) & 0x0f) << 8usize);
        }
        #[doc = "Liquid Crystal Display Controller Prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn lcd(&self) -> super::vals::Lcd {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Lcd::from_bits(val as u8)
        }
        #[doc = "Liquid Crystal Display Controller Prescaler."]
        #[inline(always)]
        pub const fn set_lcd(&mut self, val: super::vals::Lcd) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
    }
    impl Default for Lfapresc0 {
        #[inline(always)]
        fn default() -> Lfapresc0 {
            Lfapresc0(0)
        }
    }
    impl core::fmt::Debug for Lfapresc0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lfapresc0")
                .field("lesense", &self.lesense())
                .field("rtc", &self.rtc())
                .field("letimer0", &self.letimer0())
                .field("lcd", &self.lcd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lfapresc0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lfapresc0 {{ lesense: {:?}, rtc: {:?}, letimer0: {:?}, lcd: {:?} }}",
                self.lesense(),
                self.rtc(),
                self.letimer0(),
                self.lcd()
            )
        }
    }
    #[doc = "Low Frequency B Clock Enable Register 0 (Async Reg)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lfbclken0(pub u32);
    impl Lfbclken0 {
        #[doc = "Low Energy UART 0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn leuart0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Low Energy UART 0 Clock Enable."]
        #[inline(always)]
        pub const fn set_leuart0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Low Energy UART 1 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn leuart1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Low Energy UART 1 Clock Enable."]
        #[inline(always)]
        pub const fn set_leuart1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Lfbclken0 {
        #[inline(always)]
        fn default() -> Lfbclken0 {
            Lfbclken0(0)
        }
    }
    impl core::fmt::Debug for Lfbclken0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lfbclken0")
                .field("leuart0", &self.leuart0())
                .field("leuart1", &self.leuart1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lfbclken0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lfbclken0 {{ leuart0: {=bool:?}, leuart1: {=bool:?} }}",
                self.leuart0(),
                self.leuart1()
            )
        }
    }
    #[doc = "Low Frequency B Prescaler Register 0 (Async Reg)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lfbpresc0(pub u32);
    impl Lfbpresc0 {
        #[doc = "Low Energy UART 0 Prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn leuart0(&self) -> super::vals::Leuart0 {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Leuart0::from_bits(val as u8)
        }
        #[doc = "Low Energy UART 0 Prescaler."]
        #[inline(always)]
        pub const fn set_leuart0(&mut self, val: super::vals::Leuart0) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Low Energy UART 1 Prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn leuart1(&self) -> super::vals::Leuart1 {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Leuart1::from_bits(val as u8)
        }
        #[doc = "Low Energy UART 1 Prescaler."]
        #[inline(always)]
        pub const fn set_leuart1(&mut self, val: super::vals::Leuart1) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
    }
    impl Default for Lfbpresc0 {
        #[inline(always)]
        fn default() -> Lfbpresc0 {
            Lfbpresc0(0)
        }
    }
    impl core::fmt::Debug for Lfbpresc0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lfbpresc0")
                .field("leuart0", &self.leuart0())
                .field("leuart1", &self.leuart1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lfbpresc0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lfbpresc0 {{ leuart0: {:?}, leuart1: {:?} }}",
                self.leuart0(),
                self.leuart1()
            )
        }
    }
    #[doc = "Low Frequency Clock Select Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lfclksel(pub u32);
    impl Lfclksel {
        #[doc = "Clock Select for LFA."]
        #[must_use]
        #[inline(always)]
        pub const fn lfa(&self) -> super::vals::Lfa {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Lfa::from_bits(val as u8)
        }
        #[doc = "Clock Select for LFA."]
        #[inline(always)]
        pub const fn set_lfa(&mut self, val: super::vals::Lfa) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Clock Select for LFB."]
        #[must_use]
        #[inline(always)]
        pub const fn lfb(&self) -> super::vals::Lfb {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Lfb::from_bits(val as u8)
        }
        #[doc = "Clock Select for LFB."]
        #[inline(always)]
        pub const fn set_lfb(&mut self, val: super::vals::Lfb) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Clock Select for LFA Extended."]
        #[must_use]
        #[inline(always)]
        pub const fn lfae(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Clock Select for LFA Extended."]
        #[inline(always)]
        pub const fn set_lfae(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Clock Select for LFB Extended."]
        #[must_use]
        #[inline(always)]
        pub const fn lfbe(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Clock Select for LFB Extended."]
        #[inline(always)]
        pub const fn set_lfbe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
    }
    impl Default for Lfclksel {
        #[inline(always)]
        fn default() -> Lfclksel {
            Lfclksel(0)
        }
    }
    impl core::fmt::Debug for Lfclksel {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lfclksel")
                .field("lfa", &self.lfa())
                .field("lfb", &self.lfb())
                .field("lfae", &self.lfae())
                .field("lfbe", &self.lfbe())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lfclksel {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lfclksel {{ lfa: {:?}, lfb: {:?}, lfae: {=bool:?}, lfbe: {=bool:?} }}",
                self.lfa(),
                self.lfb(),
                self.lfae(),
                self.lfbe()
            )
        }
    }
    #[doc = "LFRCO Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lfrcoctrl(pub u32);
    impl Lfrcoctrl {
        #[doc = "LFRCO Tuning Value."]
        #[must_use]
        #[inline(always)]
        pub const fn tuning(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "LFRCO Tuning Value."]
        #[inline(always)]
        pub const fn set_tuning(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
    }
    impl Default for Lfrcoctrl {
        #[inline(always)]
        fn default() -> Lfrcoctrl {
            Lfrcoctrl(0)
        }
    }
    impl core::fmt::Debug for Lfrcoctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lfrcoctrl").field("tuning", &self.tuning()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lfrcoctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Lfrcoctrl {{ tuning: {=u8:?} }}", self.tuning())
        }
    }
    #[doc = "Configuration Lock Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lock(pub u32);
    impl Lock {
        #[doc = "Configuration Lock Key."]
        #[must_use]
        #[inline(always)]
        pub const fn lockkey(&self) -> super::vals::Lockkey {
            let val = (self.0 >> 0usize) & 0xffff;
            super::vals::Lockkey::from_bits(val as u16)
        }
        #[doc = "Configuration Lock Key."]
        #[inline(always)]
        pub const fn set_lockkey(&mut self, val: super::vals::Lockkey) {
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
    #[doc = "Oscillator Enable/Disable Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Oscencmd(pub u32);
    impl Oscencmd {
        #[doc = "HFRCO Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hfrcoen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "HFRCO Enable."]
        #[inline(always)]
        pub const fn set_hfrcoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "HFRCO Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn hfrcodis(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "HFRCO Disable."]
        #[inline(always)]
        pub const fn set_hfrcodis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "HFXO Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxoen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "HFXO Enable."]
        #[inline(always)]
        pub const fn set_hfxoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "HFXO Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxodis(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "HFXO Disable."]
        #[inline(always)]
        pub const fn set_hfxodis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "AUXHFRCO Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn auxhfrcoen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "AUXHFRCO Enable."]
        #[inline(always)]
        pub const fn set_auxhfrcoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "AUXHFRCO Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn auxhfrcodis(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "AUXHFRCO Disable."]
        #[inline(always)]
        pub const fn set_auxhfrcodis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "LFRCO Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lfrcoen(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "LFRCO Enable."]
        #[inline(always)]
        pub const fn set_lfrcoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "LFRCO Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn lfrcodis(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "LFRCO Disable."]
        #[inline(always)]
        pub const fn set_lfrcodis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "LFXO Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxoen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO Enable."]
        #[inline(always)]
        pub const fn set_lfxoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LFXO Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxodis(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO Disable."]
        #[inline(always)]
        pub const fn set_lfxodis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
    }
    impl Default for Oscencmd {
        #[inline(always)]
        fn default() -> Oscencmd {
            Oscencmd(0)
        }
    }
    impl core::fmt::Debug for Oscencmd {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Oscencmd")
                .field("hfrcoen", &self.hfrcoen())
                .field("hfrcodis", &self.hfrcodis())
                .field("hfxoen", &self.hfxoen())
                .field("hfxodis", &self.hfxodis())
                .field("auxhfrcoen", &self.auxhfrcoen())
                .field("auxhfrcodis", &self.auxhfrcodis())
                .field("lfrcoen", &self.lfrcoen())
                .field("lfrcodis", &self.lfrcodis())
                .field("lfxoen", &self.lfxoen())
                .field("lfxodis", &self.lfxodis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Oscencmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Oscencmd {{ hfrcoen: {=bool:?}, hfrcodis: {=bool:?}, hfxoen: {=bool:?}, hfxodis: {=bool:?}, auxhfrcoen: {=bool:?}, auxhfrcodis: {=bool:?}, lfrcoen: {=bool:?}, lfrcodis: {=bool:?}, lfxoen: {=bool:?}, lfxodis: {=bool:?} }}",
                self.hfrcoen(),
                self.hfrcodis(),
                self.hfxoen(),
                self.hfxodis(),
                self.auxhfrcoen(),
                self.auxhfrcodis(),
                self.lfrcoen(),
                self.lfrcodis(),
                self.lfxoen(),
                self.lfxodis()
            )
        }
    }
    #[doc = "PCNT Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcntctrl(pub u32);
    impl Pcntctrl {
        #[doc = "PCNT0 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pcnt0clken(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PCNT0 Clock Enable."]
        #[inline(always)]
        pub const fn set_pcnt0clken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "PCNT0 Clock Select."]
        #[must_use]
        #[inline(always)]
        pub const fn pcnt0clksel(&self) -> super::vals::Pcntclksel {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Pcntclksel::from_bits(val as u8)
        }
        #[doc = "PCNT0 Clock Select."]
        #[inline(always)]
        pub const fn set_pcnt0clksel(&mut self, val: super::vals::Pcntclksel) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "PCNT1 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pcnt1clken(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "PCNT1 Clock Enable."]
        #[inline(always)]
        pub const fn set_pcnt1clken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "PCNT1 Clock Select."]
        #[must_use]
        #[inline(always)]
        pub const fn pcnt1clksel(&self) -> super::vals::Pcntclksel {
            let val = (self.0 >> 3usize) & 0x01;
            super::vals::Pcntclksel::from_bits(val as u8)
        }
        #[doc = "PCNT1 Clock Select."]
        #[inline(always)]
        pub const fn set_pcnt1clksel(&mut self, val: super::vals::Pcntclksel) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
        }
        #[doc = "PCNT2 Clock Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pcnt2clken(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "PCNT2 Clock Enable."]
        #[inline(always)]
        pub const fn set_pcnt2clken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "PCNT2 Clock Select."]
        #[must_use]
        #[inline(always)]
        pub const fn pcnt2clksel(&self) -> super::vals::Pcntclksel {
            let val = (self.0 >> 5usize) & 0x01;
            super::vals::Pcntclksel::from_bits(val as u8)
        }
        #[doc = "PCNT2 Clock Select."]
        #[inline(always)]
        pub const fn set_pcnt2clksel(&mut self, val: super::vals::Pcntclksel) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Pcntctrl {
        #[inline(always)]
        fn default() -> Pcntctrl {
            Pcntctrl(0)
        }
    }
    impl core::fmt::Debug for Pcntctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pcntctrl")
                .field("pcnt0clken", &self.pcnt0clken())
                .field("pcnt0clksel", &self.pcnt0clksel())
                .field("pcnt1clken", &self.pcnt1clken())
                .field("pcnt1clksel", &self.pcnt1clksel())
                .field("pcnt2clken", &self.pcnt2clken())
                .field("pcnt2clksel", &self.pcnt2clksel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcntctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcntctrl {{ pcnt0clken: {=bool:?}, pcnt0clksel: {:?}, pcnt1clken: {=bool:?}, pcnt1clksel: {:?}, pcnt2clken: {=bool:?}, pcnt2clksel: {:?} }}",
                self.pcnt0clken(),
                self.pcnt0clksel(),
                self.pcnt1clken(),
                self.pcnt1clksel(),
                self.pcnt2clken(),
                self.pcnt2clksel()
            )
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "CLKOUT0 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn clkout0pen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CLKOUT0 Pin Enable."]
        #[inline(always)]
        pub const fn set_clkout0pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CLKOUT1 Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn clkout1pen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CLKOUT1 Pin Enable."]
        #[inline(always)]
        pub const fn set_clkout1pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "I/O Location."]
        #[must_use]
        #[inline(always)]
        pub const fn location(&self) -> super::vals::Location {
            let val = (self.0 >> 2usize) & 0x07;
            super::vals::Location::from_bits(val as u8)
        }
        #[doc = "I/O Location."]
        #[inline(always)]
        pub const fn set_location(&mut self, val: super::vals::Location) {
            self.0 = (self.0 & !(0x07 << 2usize)) | (((val.to_bits() as u32) & 0x07) << 2usize);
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
                .field("clkout0pen", &self.clkout0pen())
                .field("clkout1pen", &self.clkout1pen())
                .field("location", &self.location())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ clkout0pen: {=bool:?}, clkout1pen: {=bool:?}, location: {:?} }}",
                self.clkout0pen(),
                self.clkout1pen(),
                self.location()
            )
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "HFRCO Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn hfrcoens(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "HFRCO Enable Status."]
        #[inline(always)]
        pub const fn set_hfrcoens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "HFRCO Ready."]
        #[must_use]
        #[inline(always)]
        pub const fn hfrcordy(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "HFRCO Ready."]
        #[inline(always)]
        pub const fn set_hfrcordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "HFXO Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxoens(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "HFXO Enable Status."]
        #[inline(always)]
        pub const fn set_hfxoens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "HFXO Ready."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxordy(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "HFXO Ready."]
        #[inline(always)]
        pub const fn set_hfxordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "AUXHFRCO Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn auxhfrcoens(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "AUXHFRCO Enable Status."]
        #[inline(always)]
        pub const fn set_auxhfrcoens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "AUXHFRCO Ready."]
        #[must_use]
        #[inline(always)]
        pub const fn auxhfrcordy(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "AUXHFRCO Ready."]
        #[inline(always)]
        pub const fn set_auxhfrcordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "LFRCO Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn lfrcoens(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "LFRCO Enable Status."]
        #[inline(always)]
        pub const fn set_lfrcoens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "LFRCO Ready."]
        #[must_use]
        #[inline(always)]
        pub const fn lfrcordy(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "LFRCO Ready."]
        #[inline(always)]
        pub const fn set_lfrcordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "LFXO Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxoens(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO Enable Status."]
        #[inline(always)]
        pub const fn set_lfxoens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LFXO Ready."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxordy(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO Ready."]
        #[inline(always)]
        pub const fn set_lfxordy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "HFRCO Selected."]
        #[must_use]
        #[inline(always)]
        pub const fn hfrcosel(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "HFRCO Selected."]
        #[inline(always)]
        pub const fn set_hfrcosel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "HFXO Selected."]
        #[must_use]
        #[inline(always)]
        pub const fn hfxosel(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "HFXO Selected."]
        #[inline(always)]
        pub const fn set_hfxosel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "LFRCO Selected."]
        #[must_use]
        #[inline(always)]
        pub const fn lfrcosel(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "LFRCO Selected."]
        #[inline(always)]
        pub const fn set_lfrcosel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "LFXO Selected."]
        #[must_use]
        #[inline(always)]
        pub const fn lfxosel(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "LFXO Selected."]
        #[inline(always)]
        pub const fn set_lfxosel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Calibration Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn calbsy(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Calibration Busy."]
        #[inline(always)]
        pub const fn set_calbsy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "USBC HFCLK Selected."]
        #[must_use]
        #[inline(always)]
        pub const fn usbchfclksel(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USBC HFCLK Selected."]
        #[inline(always)]
        pub const fn set_usbchfclksel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "USBC LFXO Selected."]
        #[must_use]
        #[inline(always)]
        pub const fn usbclfxosel(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "USBC LFXO Selected."]
        #[inline(always)]
        pub const fn set_usbclfxosel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "USBC LFRCO Selected."]
        #[must_use]
        #[inline(always)]
        pub const fn usbclfrcosel(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "USBC LFRCO Selected."]
        #[inline(always)]
        pub const fn set_usbclfrcosel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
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
                .field("hfrcoens", &self.hfrcoens())
                .field("hfrcordy", &self.hfrcordy())
                .field("hfxoens", &self.hfxoens())
                .field("hfxordy", &self.hfxordy())
                .field("auxhfrcoens", &self.auxhfrcoens())
                .field("auxhfrcordy", &self.auxhfrcordy())
                .field("lfrcoens", &self.lfrcoens())
                .field("lfrcordy", &self.lfrcordy())
                .field("lfxoens", &self.lfxoens())
                .field("lfxordy", &self.lfxordy())
                .field("hfrcosel", &self.hfrcosel())
                .field("hfxosel", &self.hfxosel())
                .field("lfrcosel", &self.lfrcosel())
                .field("lfxosel", &self.lfxosel())
                .field("calbsy", &self.calbsy())
                .field("usbchfclksel", &self.usbchfclksel())
                .field("usbclfxosel", &self.usbclfxosel())
                .field("usbclfrcosel", &self.usbclfrcosel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ hfrcoens: {=bool:?}, hfrcordy: {=bool:?}, hfxoens: {=bool:?}, hfxordy: {=bool:?}, auxhfrcoens: {=bool:?}, auxhfrcordy: {=bool:?}, lfrcoens: {=bool:?}, lfrcordy: {=bool:?}, lfxoens: {=bool:?}, lfxordy: {=bool:?}, hfrcosel: {=bool:?}, hfxosel: {=bool:?}, lfrcosel: {=bool:?}, lfxosel: {=bool:?}, calbsy: {=bool:?}, usbchfclksel: {=bool:?}, usbclfxosel: {=bool:?}, usbclfrcosel: {=bool:?} }}",
                self.hfrcoens(),
                self.hfrcordy(),
                self.hfxoens(),
                self.hfxordy(),
                self.auxhfrcoens(),
                self.auxhfrcordy(),
                self.lfrcoens(),
                self.lfrcordy(),
                self.lfxoens(),
                self.lfxordy(),
                self.hfrcosel(),
                self.hfxosel(),
                self.lfrcosel(),
                self.lfxosel(),
                self.calbsy(),
                self.usbchfclksel(),
                self.usbclfxosel(),
                self.usbclfrcosel()
            )
        }
    }
    #[doc = "Synchronization Busy Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Syncbusy(pub u32);
    impl Syncbusy {
        #[doc = "Low Frequency A Clock Enable 0 Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn lfaclken0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Low Frequency A Clock Enable 0 Busy."]
        #[inline(always)]
        pub const fn set_lfaclken0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Low Frequency A Prescaler 0 Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn lfapresc0(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Low Frequency A Prescaler 0 Busy."]
        #[inline(always)]
        pub const fn set_lfapresc0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Low Frequency B Clock Enable 0 Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn lfbclken0(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Low Frequency B Clock Enable 0 Busy."]
        #[inline(always)]
        pub const fn set_lfbclken0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Low Frequency B Prescaler 0 Busy."]
        #[must_use]
        #[inline(always)]
        pub const fn lfbpresc0(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Low Frequency B Prescaler 0 Busy."]
        #[inline(always)]
        pub const fn set_lfbpresc0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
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
                .field("lfaclken0", &self.lfaclken0())
                .field("lfapresc0", &self.lfapresc0())
                .field("lfbclken0", &self.lfbclken0())
                .field("lfbpresc0", &self.lfbpresc0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Syncbusy {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Syncbusy {{ lfaclken0: {=bool:?}, lfapresc0: {=bool:?}, lfbclken0: {=bool:?}, lfbpresc0: {=bool:?} }}",
                self.lfaclken0(),
                self.lfapresc0(),
                self.lfbclken0(),
                self.lfbpresc0()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum AuxhfrcoctrlBand {
        #[doc = "14 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _14mhz = 0x0,
        #[doc = "11 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _11mhz = 0x01,
        #[doc = "7 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _7mhz = 0x02,
        #[doc = "1 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _1mhz = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "28 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _28mhz = 0x06,
        #[doc = "21 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _21mhz = 0x07,
    }
    impl AuxhfrcoctrlBand {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> AuxhfrcoctrlBand {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for AuxhfrcoctrlBand {
        #[inline(always)]
        fn from(val: u8) -> AuxhfrcoctrlBand {
            AuxhfrcoctrlBand::from_bits(val)
        }
    }
    impl From<AuxhfrcoctrlBand> for u8 {
        #[inline(always)]
        fn from(val: AuxhfrcoctrlBand) -> u8 {
            AuxhfrcoctrlBand::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clkoutsel0 {
        #[doc = "HFRCO (directly from oscillator)."]
        Hfrco = 0x0,
        #[doc = "HFXO (directly from oscillator)."]
        Hfxo = 0x01,
        #[doc = "HFCLK/2."]
        Hfclk2 = 0x02,
        #[doc = "HFCLK/4."]
        Hfclk4 = 0x03,
        #[doc = "HFCLK/8."]
        Hfclk8 = 0x04,
        #[doc = "HFCLK/16."]
        Hfclk16 = 0x05,
        #[doc = "ULFRCO (directly from oscillator)."]
        Ulfrco = 0x06,
        #[doc = "AUXHFRCO (directly from oscillator)."]
        Auxhfrco = 0x07,
    }
    impl Clkoutsel0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clkoutsel0 {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clkoutsel0 {
        #[inline(always)]
        fn from(val: u8) -> Clkoutsel0 {
            Clkoutsel0::from_bits(val)
        }
    }
    impl From<Clkoutsel0> for u8 {
        #[inline(always)]
        fn from(val: Clkoutsel0) -> u8 {
            Clkoutsel0::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clkoutsel1 {
        #[doc = "LFRCO (directly from oscillator)."]
        Lfrco = 0x0,
        #[doc = "LFXO (directly from oscillator)."]
        Lfxo = 0x01,
        #[doc = "HFCLK (undivided)."]
        Hfclk = 0x02,
        #[doc = "LFXO (qualified)."]
        Lfxoq = 0x03,
        #[doc = "HFXO (qualified)."]
        Hfxoq = 0x04,
        #[doc = "LFRCO (qualified)."]
        Lfrcoq = 0x05,
        #[doc = "HFRCO (qualified)."]
        Hfrcoq = 0x06,
        #[doc = "AUXHFRCO (qualified)."]
        Auxhfrcoq = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Clkoutsel1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clkoutsel1 {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clkoutsel1 {
        #[inline(always)]
        fn from(val: u8) -> Clkoutsel1 {
            Clkoutsel1::from_bits(val)
        }
    }
    impl From<Clkoutsel1> for u8 {
        #[inline(always)]
        fn from(val: Clkoutsel1) -> u8 {
            Clkoutsel1::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Downsel {
        #[doc = "Select HFCLK for down-counter."]
        Hfclk = 0x0,
        #[doc = "Select HFXO for down-counter."]
        Hfxo = 0x01,
        #[doc = "Select LFXO for down-counter."]
        Lfxo = 0x02,
        #[doc = "Select HFRCO for down-counter."]
        Hfrco = 0x03,
        #[doc = "Select LFRCO for down-counter."]
        Lfrco = 0x04,
        #[doc = "Select AUXHFRCO for down-counter."]
        Auxhfrco = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Downsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Downsel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Downsel {
        #[inline(always)]
        fn from(val: u8) -> Downsel {
            Downsel::from_bits(val)
        }
    }
    impl From<Downsel> for u8 {
        #[inline(always)]
        fn from(val: Downsel) -> u8 {
            Downsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hfclksel {
        _RESERVED_0 = 0x0,
        #[doc = "Select HFRCO as HFCLK."]
        Hfrco = 0x01,
        #[doc = "Select HFXO as HFCLK."]
        Hfxo = 0x02,
        #[doc = "Select LFRCO as HFCLK."]
        Lfrco = 0x03,
        #[doc = "Select LFXO as HFCLK."]
        Lfxo = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Hfclksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hfclksel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hfclksel {
        #[inline(always)]
        fn from(val: u8) -> Hfclksel {
            Hfclksel::from_bits(val)
        }
    }
    impl From<Hfclksel> for u8 {
        #[inline(always)]
        fn from(val: Hfclksel) -> u8 {
            Hfclksel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hfcoreclkdiv {
        #[doc = "HFCORECLK = HFCLK."]
        Hfclk = 0x0,
        #[doc = "HFCORECLK = HFCLK/2."]
        Hfclk2 = 0x01,
        #[doc = "HFCORECLK = HFCLK/4."]
        Hfclk4 = 0x02,
        #[doc = "HFCORECLK = HFCLK/8."]
        Hfclk8 = 0x03,
        #[doc = "HFCORECLK = HFCLK/16."]
        Hfclk16 = 0x04,
        #[doc = "HFCORECLK = HFCLK/32."]
        Hfclk32 = 0x05,
        #[doc = "HFCORECLK = HFCLK/64."]
        Hfclk64 = 0x06,
        #[doc = "HFCORECLK = HFCLK/128."]
        Hfclk128 = 0x07,
        #[doc = "HFCORECLK = HFCLK/256."]
        Hfclk256 = 0x08,
        #[doc = "HFCORECLK = HFCLK/512."]
        Hfclk512 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Hfcoreclkdiv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hfcoreclkdiv {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hfcoreclkdiv {
        #[inline(always)]
        fn from(val: u8) -> Hfcoreclkdiv {
            Hfcoreclkdiv::from_bits(val)
        }
    }
    impl From<Hfcoreclkdiv> for u8 {
        #[inline(always)]
        fn from(val: Hfcoreclkdiv) -> u8 {
            Hfcoreclkdiv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hfperclkdiv {
        #[doc = "HFPERCLK = HFCLK."]
        Hfclk = 0x0,
        #[doc = "HFPERCLK = HFCLK/2."]
        Hfclk2 = 0x01,
        #[doc = "HFPERCLK = HFCLK/4."]
        Hfclk4 = 0x02,
        #[doc = "HFPERCLK = HFCLK/8."]
        Hfclk8 = 0x03,
        #[doc = "HFPERCLK = HFCLK/16."]
        Hfclk16 = 0x04,
        #[doc = "HFPERCLK = HFCLK/32."]
        Hfclk32 = 0x05,
        #[doc = "HFPERCLK = HFCLK/64."]
        Hfclk64 = 0x06,
        #[doc = "HFPERCLK = HFCLK/128."]
        Hfclk128 = 0x07,
        #[doc = "HFPERCLK = HFCLK/256."]
        Hfclk256 = 0x08,
        #[doc = "HFPERCLK = HFCLK/512."]
        Hfclk512 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Hfperclkdiv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hfperclkdiv {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hfperclkdiv {
        #[inline(always)]
        fn from(val: u8) -> Hfperclkdiv {
            Hfperclkdiv::from_bits(val)
        }
    }
    impl From<Hfperclkdiv> for u8 {
        #[inline(always)]
        fn from(val: Hfperclkdiv) -> u8 {
            Hfperclkdiv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum HfrcoctrlBand {
        #[doc = "1 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _1mhz = 0x0,
        #[doc = "7 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _7mhz = 0x01,
        #[doc = "11 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _11mhz = 0x02,
        #[doc = "14 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _14mhz = 0x03,
        #[doc = "21 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _21mhz = 0x04,
        #[doc = "28 MHz band. NOTE: Also set the TUNING value (bits 7:0) when changing band."]
        _28mhz = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl HfrcoctrlBand {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> HfrcoctrlBand {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for HfrcoctrlBand {
        #[inline(always)]
        fn from(val: u8) -> HfrcoctrlBand {
            HfrcoctrlBand::from_bits(val)
        }
    }
    impl From<HfrcoctrlBand> for u8 {
        #[inline(always)]
        fn from(val: HfrcoctrlBand) -> u8 {
            HfrcoctrlBand::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hfxoboost {
        #[doc = "50 %."]
        _50pcent = 0x0,
        #[doc = "70 %."]
        _70pcent = 0x01,
        #[doc = "80 %."]
        _80pcent = 0x02,
        #[doc = "100 % (default)."]
        _100pcent = 0x03,
    }
    impl Hfxoboost {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hfxoboost {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hfxoboost {
        #[inline(always)]
        fn from(val: u8) -> Hfxoboost {
            Hfxoboost::from_bits(val)
        }
    }
    impl From<Hfxoboost> for u8 {
        #[inline(always)]
        fn from(val: Hfxoboost) -> u8 {
            Hfxoboost::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hfxobufcur {
        _RESERVED_0 = 0x0,
        #[doc = "Boost Buffer Current level when HFXO is below or equal to 32 MHz."]
        Boostupto32mhz = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "Boost Buffer Current Level when HFXO is above 32 MHz."]
        Boostabove32mhz = 0x03,
    }
    impl Hfxobufcur {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hfxobufcur {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hfxobufcur {
        #[inline(always)]
        fn from(val: u8) -> Hfxobufcur {
            Hfxobufcur::from_bits(val)
        }
    }
    impl From<Hfxobufcur> for u8 {
        #[inline(always)]
        fn from(val: Hfxobufcur) -> u8 {
            Hfxobufcur::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hfxomode {
        #[doc = "4-48 MHz crystal oscillator."]
        Xtal = 0x0,
        #[doc = "An AC coupled buffer is coupled in series with HFXTAL_N, suitable for external sine wave (4-48 MHz). The sine wave should have a minimum of 200 mV peak to peak."]
        Bufextclk = 0x01,
        #[doc = "Digital external clock on HFXTAL_N pin. Oscillator is effectively bypassed."]
        Digextclk = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Hfxomode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hfxomode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hfxomode {
        #[inline(always)]
        fn from(val: u8) -> Hfxomode {
            Hfxomode::from_bits(val)
        }
    }
    impl From<Hfxomode> for u8 {
        #[inline(always)]
        fn from(val: Hfxomode) -> u8 {
            Hfxomode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hfxotimeout {
        #[doc = "Timeout period of 8 cycles."]
        _8cycles = 0x0,
        #[doc = "Timeout period of 256 cycles."]
        _256cycles = 0x01,
        #[doc = "Timeout period of 1024 cycles."]
        _1kcycles = 0x02,
        #[doc = "Timeout period of 16384 cycles."]
        _16kcycles = 0x03,
    }
    impl Hfxotimeout {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hfxotimeout {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hfxotimeout {
        #[inline(always)]
        fn from(val: u8) -> Hfxotimeout {
            Hfxotimeout::from_bits(val)
        }
    }
    impl From<Hfxotimeout> for u8 {
        #[inline(always)]
        fn from(val: Hfxotimeout) -> u8 {
            Hfxotimeout::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lcd {
        #[doc = "LFACLKLCD = LFACLK/16."]
        Div16 = 0x0,
        #[doc = "LFACLKLCD = LFACLK/32."]
        Div32 = 0x01,
        #[doc = "LFACLKLCD = LFACLK/64."]
        Div64 = 0x02,
        #[doc = "LFACLKLCD = LFACLK/128."]
        Div128 = 0x03,
    }
    impl Lcd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lcd {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lcd {
        #[inline(always)]
        fn from(val: u8) -> Lcd {
            Lcd::from_bits(val)
        }
    }
    impl From<Lcd> for u8 {
        #[inline(always)]
        fn from(val: Lcd) -> u8 {
            Lcd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lesense {
        #[doc = "LFACLKLESENSE = LFACLK."]
        Div1 = 0x0,
        #[doc = "LFACLKLESENSE = LFACLK/2."]
        Div2 = 0x01,
        #[doc = "LFACLKLESENSE = LFACLK/4."]
        Div4 = 0x02,
        #[doc = "LFACLKLESENSE = LFACLK/8."]
        Div8 = 0x03,
    }
    impl Lesense {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lesense {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lesense {
        #[inline(always)]
        fn from(val: u8) -> Lesense {
            Lesense::from_bits(val)
        }
    }
    impl From<Lesense> for u8 {
        #[inline(always)]
        fn from(val: Lesense) -> u8 {
            Lesense::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Letimer0 {
        #[doc = "LFACLKLETIMER0 = LFACLK."]
        Div1 = 0x0,
        #[doc = "LFACLKLETIMER0 = LFACLK/2."]
        Div2 = 0x01,
        #[doc = "LFACLKLETIMER0 = LFACLK/4."]
        Div4 = 0x02,
        #[doc = "LFACLKLETIMER0 = LFACLK/8."]
        Div8 = 0x03,
        #[doc = "LFACLKLETIMER0 = LFACLK/16."]
        Div16 = 0x04,
        #[doc = "LFACLKLETIMER0 = LFACLK/32."]
        Div32 = 0x05,
        #[doc = "LFACLKLETIMER0 = LFACLK/64."]
        Div64 = 0x06,
        #[doc = "LFACLKLETIMER0 = LFACLK/128."]
        Div128 = 0x07,
        #[doc = "LFACLKLETIMER0 = LFACLK/256."]
        Div256 = 0x08,
        #[doc = "LFACLKLETIMER0 = LFACLK/512."]
        Div512 = 0x09,
        #[doc = "LFACLKLETIMER0 = LFACLK/1024."]
        Div1024 = 0x0a,
        #[doc = "LFACLKLETIMER0 = LFACLK/2048."]
        Div2048 = 0x0b,
        #[doc = "LFACLKLETIMER0 = LFACLK/4096."]
        Div4096 = 0x0c,
        #[doc = "LFACLKLETIMER0 = LFACLK/8192."]
        Div8192 = 0x0d,
        #[doc = "LFACLKLETIMER0 = LFACLK/16384."]
        Div16384 = 0x0e,
        #[doc = "LFACLKLETIMER0 = LFACLK/32768."]
        Div32768 = 0x0f,
    }
    impl Letimer0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Letimer0 {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Letimer0 {
        #[inline(always)]
        fn from(val: u8) -> Letimer0 {
            Letimer0::from_bits(val)
        }
    }
    impl From<Letimer0> for u8 {
        #[inline(always)]
        fn from(val: Letimer0) -> u8 {
            Letimer0::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Leuart0 {
        #[doc = "LFBCLKLEUART0 = LFBCLK."]
        Div1 = 0x0,
        #[doc = "LFBCLKLEUART0 = LFBCLK/2."]
        Div2 = 0x01,
        #[doc = "LFBCLKLEUART0 = LFBCLK/4."]
        Div4 = 0x02,
        #[doc = "LFBCLKLEUART0 = LFBCLK/8."]
        Div8 = 0x03,
    }
    impl Leuart0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Leuart0 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Leuart0 {
        #[inline(always)]
        fn from(val: u8) -> Leuart0 {
            Leuart0::from_bits(val)
        }
    }
    impl From<Leuart0> for u8 {
        #[inline(always)]
        fn from(val: Leuart0) -> u8 {
            Leuart0::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Leuart1 {
        #[doc = "LFBCLKLEUART1 = LFBCLK."]
        Div1 = 0x0,
        #[doc = "LFBCLKLEUART1 = LFBCLK/2."]
        Div2 = 0x01,
        #[doc = "LFBCLKLEUART1 = LFBCLK/4."]
        Div4 = 0x02,
        #[doc = "LFBCLKLEUART1 = LFBCLK/8."]
        Div8 = 0x03,
    }
    impl Leuart1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Leuart1 {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Leuart1 {
        #[inline(always)]
        fn from(val: u8) -> Leuart1 {
            Leuart1::from_bits(val)
        }
    }
    impl From<Leuart1> for u8 {
        #[inline(always)]
        fn from(val: Leuart1) -> u8 {
            Leuart1::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lfa {
        #[doc = "LFACLK is disabled."]
        Disabled = 0x0,
        #[doc = "LFRCO selected as LFACLK."]
        Lfrco = 0x01,
        #[doc = "LFXO selected as LFACLK."]
        Lfxo = 0x02,
        #[doc = "HFCORECLKLE divided by two or four is selected as LFACLK. The division factor is determined by CMU_CTRL_HFLE and CMU_HFCORECLKDIV_HFCORECLKLEDIV."]
        Hfcoreclklediv2 = 0x03,
    }
    impl Lfa {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lfa {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lfa {
        #[inline(always)]
        fn from(val: u8) -> Lfa {
            Lfa::from_bits(val)
        }
    }
    impl From<Lfa> for u8 {
        #[inline(always)]
        fn from(val: Lfa) -> u8 {
            Lfa::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lfb {
        #[doc = "LFBCLK is disabled."]
        Disabled = 0x0,
        #[doc = "LFRCO selected as LFBCLK."]
        Lfrco = 0x01,
        #[doc = "LFXO selected as LFBCLK."]
        Lfxo = 0x02,
        #[doc = "HFCORECLKLE divided by two or four is selected as LFACLK. The division factor is determined by CMU_CTRL_HFLE and CMU_HFCORECLKDIV_HFCORECLKLEDIV."]
        Hfcoreclklediv2 = 0x03,
    }
    impl Lfb {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lfb {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lfb {
        #[inline(always)]
        fn from(val: u8) -> Lfb {
            Lfb::from_bits(val)
        }
    }
    impl From<Lfb> for u8 {
        #[inline(always)]
        fn from(val: Lfb) -> u8 {
            Lfb::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lfxomode {
        #[doc = "32.768 kHz crystal oscillator."]
        Xtal = 0x0,
        #[doc = "An AC coupled buffer is coupled in series with LFXTAL_N pin, suitable for external sinus wave (32.768 kHz)."]
        Bufextclk = 0x01,
        #[doc = "Digital external clock on LFXTAL_N pin. Oscillator is effectively bypassed."]
        Digextclk = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Lfxomode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lfxomode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lfxomode {
        #[inline(always)]
        fn from(val: u8) -> Lfxomode {
            Lfxomode::from_bits(val)
        }
    }
    impl From<Lfxomode> for u8 {
        #[inline(always)]
        fn from(val: Lfxomode) -> u8 {
            Lfxomode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lfxotimeout {
        #[doc = "Timeout period of 8 cycles."]
        _8cycles = 0x0,
        #[doc = "Timeout period of 1024 cycles."]
        _1kcycles = 0x01,
        #[doc = "Timeout period of 16384 cycles."]
        _16kcycles = 0x02,
        #[doc = "Timeout period of 32768 cycles."]
        _32kcycles = 0x03,
    }
    impl Lfxotimeout {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lfxotimeout {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lfxotimeout {
        #[inline(always)]
        fn from(val: u8) -> Lfxotimeout {
            Lfxotimeout::from_bits(val)
        }
    }
    impl From<Lfxotimeout> for u8 {
        #[inline(always)]
        fn from(val: Lfxotimeout) -> u8 {
            Lfxotimeout::to_bits(val)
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
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Lockkey(u16);
    impl Lockkey {
        pub const Unlocked: Self = Self(0x0);
        pub const Locked: Self = Self(0x01);
        #[doc = "Write this key to unlock the registers. Any other value locks them."]
        pub const Unlock: Self = Self(0x580e);
    }
    impl Lockkey {
        pub const fn from_bits(val: u16) -> Lockkey {
            Self(val & 0xffff)
        }
        pub const fn to_bits(self) -> u16 {
            self.0
        }
    }
    impl core::fmt::Debug for Lockkey {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x0 => f.write_str("Unlocked"),
                0x01 => f.write_str("Locked"),
                0x580e => f.write_str("Unlock"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lockkey {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x0 => defmt::write!(f, "Unlocked"),
                0x01 => defmt::write!(f, "Locked"),
                0x580e => defmt::write!(f, "Unlock"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u16> for Lockkey {
        #[inline(always)]
        fn from(val: u16) -> Lockkey {
            Lockkey::from_bits(val)
        }
    }
    impl From<Lockkey> for u16 {
        #[inline(always)]
        fn from(val: Lockkey) -> u16 {
            Lockkey::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pcntclksel {
        #[doc = "LFACLK is clocking PCNTn."]
        Lfaclk = 0x0,
        #[doc = "External pin PCNTn_S0 is clocking PCNTn."]
        Pcnts0 = 0x01,
    }
    impl Pcntclksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pcntclksel {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pcntclksel {
        #[inline(always)]
        fn from(val: u8) -> Pcntclksel {
            Pcntclksel::from_bits(val)
        }
    }
    impl From<Pcntclksel> for u8 {
        #[inline(always)]
        fn from(val: Pcntclksel) -> u8 {
            Pcntclksel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Rtc {
        #[doc = "LFACLKRTC = LFACLK."]
        Div1 = 0x0,
        #[doc = "LFACLKRTC = LFACLK/2."]
        Div2 = 0x01,
        #[doc = "LFACLKRTC = LFACLK/4."]
        Div4 = 0x02,
        #[doc = "LFACLKRTC = LFACLK/8."]
        Div8 = 0x03,
        #[doc = "LFACLKRTC = LFACLK/16."]
        Div16 = 0x04,
        #[doc = "LFACLKRTC = LFACLK/32."]
        Div32 = 0x05,
        #[doc = "LFACLKRTC = LFACLK/64."]
        Div64 = 0x06,
        #[doc = "LFACLKRTC = LFACLK/128."]
        Div128 = 0x07,
        #[doc = "LFACLKRTC = LFACLK/256."]
        Div256 = 0x08,
        #[doc = "LFACLKRTC = LFACLK/512."]
        Div512 = 0x09,
        #[doc = "LFACLKRTC = LFACLK/1024."]
        Div1024 = 0x0a,
        #[doc = "LFACLKRTC = LFACLK/2048."]
        Div2048 = 0x0b,
        #[doc = "LFACLKRTC = LFACLK/4096."]
        Div4096 = 0x0c,
        #[doc = "LFACLKRTC = LFACLK/8192."]
        Div8192 = 0x0d,
        #[doc = "LFACLKRTC = LFACLK/16384."]
        Div16384 = 0x0e,
        #[doc = "LFACLKRTC = LFACLK/32768."]
        Div32768 = 0x0f,
    }
    impl Rtc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Rtc {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Rtc {
        #[inline(always)]
        fn from(val: u8) -> Rtc {
            Rtc::from_bits(val)
        }
    }
    impl From<Rtc> for u8 {
        #[inline(always)]
        fn from(val: Rtc) -> u8 {
            Rtc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Upsel {
        #[doc = "Select HFXO as up-counter."]
        Hfxo = 0x0,
        #[doc = "Select LFXO as up-counter."]
        Lfxo = 0x01,
        #[doc = "Select HFRCO as up-counter."]
        Hfrco = 0x02,
        #[doc = "Select LFRCO as up-counter."]
        Lfrco = 0x03,
        #[doc = "Select AUXHFRCO as up-counter."]
        Auxhfrco = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Upsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Upsel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Upsel {
        #[inline(always)]
        fn from(val: u8) -> Upsel {
            Upsel::from_bits(val)
        }
    }
    impl From<Upsel> for u8 {
        #[inline(always)]
        fn from(val: Upsel) -> u8 {
            Upsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Usbcclksel {
        _RESERVED_0 = 0x0,
        #[doc = "Select HFCLK (undivided) as HFCORECLKUSBC."]
        Hfclknodiv = 0x01,
        #[doc = "Select LFXO as HFCORECLKUSBC."]
        Lfxo = 0x02,
        #[doc = "Select LFRCO as HFCORECLKUSBC."]
        Lfrco = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Usbcclksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Usbcclksel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Usbcclksel {
        #[inline(always)]
        fn from(val: u8) -> Usbcclksel {
            Usbcclksel::from_bits(val)
        }
    }
    impl From<Usbcclksel> for u8 {
        #[inline(always)]
        fn from(val: Usbcclksel) -> u8 {
            Usbcclksel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Vbfdiv {
        #[doc = "Voltage Boost update Frequency = LFACLK."]
        Div1 = 0x0,
        #[doc = "Voltage Boost update Frequency = LFACLK/2."]
        Div2 = 0x01,
        #[doc = "Voltage Boost update Frequency = LFACLK/4."]
        Div4 = 0x02,
        #[doc = "Voltage Boost update Frequency = LFACLK/8."]
        Div8 = 0x03,
        #[doc = "Voltage Boost update Frequency = LFACLK/16."]
        Div16 = 0x04,
        #[doc = "Voltage Boost update Frequency = LFACLK/32."]
        Div32 = 0x05,
        #[doc = "Voltage Boost update Frequency = LFACLK/64."]
        Div64 = 0x06,
        #[doc = "Voltage Boost update Frequency = LFACLK/128."]
        Div128 = 0x07,
    }
    impl Vbfdiv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Vbfdiv {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Vbfdiv {
        #[inline(always)]
        fn from(val: u8) -> Vbfdiv {
            Vbfdiv::from_bits(val)
        }
    }
    impl From<Vbfdiv> for u8 {
        #[inline(always)]
        fn from(val: Vbfdiv) -> u8 {
            Vbfdiv::to_bits(val)
        }
    }
}
