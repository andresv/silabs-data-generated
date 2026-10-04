#[doc = "Device information page (DEVINFO). Factory calibration and part data. Read-only. Source - efm32gg_devinfo.h (Zlib)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Devinfo {
    ptr: *mut u8,
}
unsafe impl Send for Devinfo {}
unsafe impl Sync for Devinfo {}
impl Devinfo {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Calibration temperature and checksum."]
    #[inline(always)]
    pub const fn cal(self) -> crate::common::Reg<regs::Cal, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "ADC0 calibration register 0."]
    #[inline(always)]
    pub const fn adc0cal0(self) -> crate::common::Reg<regs::Adc0cal0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "ADC0 calibration register 1."]
    #[inline(always)]
    pub const fn adc0cal1(self) -> crate::common::Reg<regs::Adc0cal1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "ADC0 calibration register 2."]
    #[inline(always)]
    pub const fn adc0cal2(self) -> crate::common::Reg<regs::Adc0cal2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "DAC0 calibration register 0."]
    #[inline(always)]
    pub const fn dac0cal0(self) -> crate::common::Reg<regs::Dac0cal0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "DAC0 calibration register 1."]
    #[inline(always)]
    pub const fn dac0cal1(self) -> crate::common::Reg<regs::Dac0cal1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "DAC0 calibration register 2."]
    #[inline(always)]
    pub const fn dac0cal2(self) -> crate::common::Reg<regs::Dac0cal2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "AUXHFRCO calibration register 0."]
    #[inline(always)]
    pub const fn auxhfrcocal0(self) -> crate::common::Reg<regs::Auxhfrcocal0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "AUXHFRCO calibration register 1."]
    #[inline(always)]
    pub const fn auxhfrcocal1(self) -> crate::common::Reg<regs::Auxhfrcocal1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "HFRCO calibration register 0."]
    #[inline(always)]
    pub const fn hfrcocal0(self) -> crate::common::Reg<regs::Hfrcocal0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "HFRCO calibration register 1."]
    #[inline(always)]
    pub const fn hfrcocal1(self) -> crate::common::Reg<regs::Hfrcocal1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Memory information."]
    #[inline(always)]
    pub const fn meminfo(self) -> crate::common::Reg<regs::Meminfo, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Low 32 bits of the device unique number."]
    #[inline(always)]
    pub const fn uniquel(self) -> crate::common::Reg<regs::Uniquel, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "High 32 bits of the device unique number."]
    #[inline(always)]
    pub const fn uniqueh(self) -> crate::common::Reg<regs::Uniqueh, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Flash and SRAM memory size, in kilobytes."]
    #[inline(always)]
    pub const fn msize(self) -> crate::common::Reg<regs::Msize, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Part description."]
    #[inline(always)]
    pub const fn part(self) -> crate::common::Reg<regs::Part, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
}
pub mod regs {
    #[doc = "ADC0 calibration register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Adc0cal0(pub u32);
    impl Adc0cal0 {
        #[doc = "Offset for the 1V25 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _1v25_offset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Offset for the 1V25 reference."]
        #[inline(always)]
        pub const fn set__1v25_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "Gain for the 1V25 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _1v25_gain(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x7f;
            val as u8
        }
        #[doc = "Gain for the 1V25 reference."]
        #[inline(always)]
        pub const fn set__1v25_gain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
        }
        #[doc = "Offset for the 2V5 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _2v5_offset(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x7f;
            val as u8
        }
        #[doc = "Offset for the 2V5 reference."]
        #[inline(always)]
        pub const fn set__2v5_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 16usize)) | (((val as u32) & 0x7f) << 16usize);
        }
        #[doc = "Gain for the 2V5 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _2v5_gain(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x7f;
            val as u8
        }
        #[doc = "Gain for the 2V5 reference."]
        #[inline(always)]
        pub const fn set__2v5_gain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 24usize)) | (((val as u32) & 0x7f) << 24usize);
        }
    }
    impl Default for Adc0cal0 {
        #[inline(always)]
        fn default() -> Adc0cal0 {
            Adc0cal0(0)
        }
    }
    impl core::fmt::Debug for Adc0cal0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Adc0cal0")
                .field("_1v25_offset", &self._1v25_offset())
                .field("_1v25_gain", &self._1v25_gain())
                .field("_2v5_offset", &self._2v5_offset())
                .field("_2v5_gain", &self._2v5_gain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Adc0cal0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Adc0cal0 {{ _1v25_offset: {=u8:?}, _1v25_gain: {=u8:?}, _2v5_offset: {=u8:?}, _2v5_gain: {=u8:?} }}",
                self._1v25_offset(),
                self._1v25_gain(),
                self._2v5_offset(),
                self._2v5_gain()
            )
        }
    }
    #[doc = "ADC0 calibration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Adc0cal1(pub u32);
    impl Adc0cal1 {
        #[doc = "Offset for the VDD reference."]
        #[must_use]
        #[inline(always)]
        pub const fn vdd_offset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Offset for the VDD reference."]
        #[inline(always)]
        pub const fn set_vdd_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "Gain for the VDD reference."]
        #[must_use]
        #[inline(always)]
        pub const fn vdd_gain(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x7f;
            val as u8
        }
        #[doc = "Gain for the VDD reference."]
        #[inline(always)]
        pub const fn set_vdd_gain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
        }
        #[doc = "Offset for the 5VDIFF reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _5vdiff_offset(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x7f;
            val as u8
        }
        #[doc = "Offset for the 5VDIFF reference."]
        #[inline(always)]
        pub const fn set__5vdiff_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 16usize)) | (((val as u32) & 0x7f) << 16usize);
        }
        #[doc = "Gain for the 5VDIFF reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _5vdiff_gain(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x7f;
            val as u8
        }
        #[doc = "Gain for the 5VDIFF reference."]
        #[inline(always)]
        pub const fn set__5vdiff_gain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 24usize)) | (((val as u32) & 0x7f) << 24usize);
        }
    }
    impl Default for Adc0cal1 {
        #[inline(always)]
        fn default() -> Adc0cal1 {
            Adc0cal1(0)
        }
    }
    impl core::fmt::Debug for Adc0cal1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Adc0cal1")
                .field("vdd_offset", &self.vdd_offset())
                .field("vdd_gain", &self.vdd_gain())
                .field("_5vdiff_offset", &self._5vdiff_offset())
                .field("_5vdiff_gain", &self._5vdiff_gain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Adc0cal1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Adc0cal1 {{ vdd_offset: {=u8:?}, vdd_gain: {=u8:?}, _5vdiff_offset: {=u8:?}, _5vdiff_gain: {=u8:?} }}",
                self.vdd_offset(),
                self.vdd_gain(),
                self._5vdiff_offset(),
                self._5vdiff_gain()
            )
        }
    }
    #[doc = "ADC0 calibration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Adc0cal2(pub u32);
    impl Adc0cal2 {
        #[doc = "Offset for the 2XVDDVSS reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _2xvddvss_offset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Offset for the 2XVDDVSS reference."]
        #[inline(always)]
        pub const fn set__2xvddvss_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "Temperature reading at the 1V25 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn temp1v25(&self) -> u16 {
            let val = (self.0 >> 20usize) & 0x0fff;
            val as u16
        }
        #[doc = "Temperature reading at the 1V25 reference."]
        #[inline(always)]
        pub const fn set_temp1v25(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 20usize)) | (((val as u32) & 0x0fff) << 20usize);
        }
    }
    impl Default for Adc0cal2 {
        #[inline(always)]
        fn default() -> Adc0cal2 {
            Adc0cal2(0)
        }
    }
    impl core::fmt::Debug for Adc0cal2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Adc0cal2")
                .field("_2xvddvss_offset", &self._2xvddvss_offset())
                .field("temp1v25", &self.temp1v25())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Adc0cal2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Adc0cal2 {{ _2xvddvss_offset: {=u8:?}, temp1v25: {=u16:?} }}",
                self._2xvddvss_offset(),
                self.temp1v25()
            )
        }
    }
    #[doc = "AUXHFRCO calibration register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Auxhfrcocal0(pub u32);
    impl Auxhfrcocal0 {
        #[doc = "AUXHFRCO TUNING value for the 1 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band1(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "AUXHFRCO TUNING value for the 1 MHz band."]
        #[inline(always)]
        pub const fn set_band1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "AUXHFRCO TUNING value for the 7 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band7(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "AUXHFRCO TUNING value for the 7 MHz band."]
        #[inline(always)]
        pub const fn set_band7(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "AUXHFRCO TUNING value for the 11 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band11(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "AUXHFRCO TUNING value for the 11 MHz band."]
        #[inline(always)]
        pub const fn set_band11(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "AUXHFRCO TUNING value for the 14 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band14(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "AUXHFRCO TUNING value for the 14 MHz band."]
        #[inline(always)]
        pub const fn set_band14(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Auxhfrcocal0 {
        #[inline(always)]
        fn default() -> Auxhfrcocal0 {
            Auxhfrcocal0(0)
        }
    }
    impl core::fmt::Debug for Auxhfrcocal0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Auxhfrcocal0")
                .field("band1", &self.band1())
                .field("band7", &self.band7())
                .field("band11", &self.band11())
                .field("band14", &self.band14())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Auxhfrcocal0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Auxhfrcocal0 {{ band1: {=u8:?}, band7: {=u8:?}, band11: {=u8:?}, band14: {=u8:?} }}",
                self.band1(),
                self.band7(),
                self.band11(),
                self.band14()
            )
        }
    }
    #[doc = "AUXHFRCO calibration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Auxhfrcocal1(pub u32);
    impl Auxhfrcocal1 {
        #[doc = "AUXHFRCO TUNING value for the 21 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band21(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "AUXHFRCO TUNING value for the 21 MHz band."]
        #[inline(always)]
        pub const fn set_band21(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "AUXHFRCO TUNING value for the 28 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band28(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "AUXHFRCO TUNING value for the 28 MHz band."]
        #[inline(always)]
        pub const fn set_band28(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
    }
    impl Default for Auxhfrcocal1 {
        #[inline(always)]
        fn default() -> Auxhfrcocal1 {
            Auxhfrcocal1(0)
        }
    }
    impl core::fmt::Debug for Auxhfrcocal1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Auxhfrcocal1")
                .field("band21", &self.band21())
                .field("band28", &self.band28())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Auxhfrcocal1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Auxhfrcocal1 {{ band21: {=u8:?}, band28: {=u8:?} }}",
                self.band21(),
                self.band28()
            )
        }
    }
    #[doc = "Calibration temperature and checksum."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cal(pub u32);
    impl Cal {
        #[doc = "Integrity CRC checksum."]
        #[must_use]
        #[inline(always)]
        pub const fn crc(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Integrity CRC checksum."]
        #[inline(always)]
        pub const fn set_crc(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Calibration temperature, in degrees Celsius."]
        #[must_use]
        #[inline(always)]
        pub const fn temp(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Calibration temperature, in degrees Celsius."]
        #[inline(always)]
        pub const fn set_temp(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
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
                .field("crc", &self.crc())
                .field("temp", &self.temp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cal {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cal {{ crc: {=u16:?}, temp: {=u8:?} }}", self.crc(), self.temp())
        }
    }
    #[doc = "DAC0 calibration register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dac0cal0(pub u32);
    impl Dac0cal0 {
        #[doc = "Channel 0 offset for the 1V25 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _1v25_ch0_offset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Channel 0 offset for the 1V25 reference."]
        #[inline(always)]
        pub const fn set__1v25_ch0_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Channel 1 offset for the 1V25 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _1v25_ch1_offset(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Channel 1 offset for the 1V25 reference."]
        #[inline(always)]
        pub const fn set__1v25_ch1_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Gain for the 1V25 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _1v25_gain(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x7f;
            val as u8
        }
        #[doc = "Gain for the 1V25 reference."]
        #[inline(always)]
        pub const fn set__1v25_gain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 16usize)) | (((val as u32) & 0x7f) << 16usize);
        }
    }
    impl Default for Dac0cal0 {
        #[inline(always)]
        fn default() -> Dac0cal0 {
            Dac0cal0(0)
        }
    }
    impl core::fmt::Debug for Dac0cal0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dac0cal0")
                .field("_1v25_ch0_offset", &self._1v25_ch0_offset())
                .field("_1v25_ch1_offset", &self._1v25_ch1_offset())
                .field("_1v25_gain", &self._1v25_gain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dac0cal0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dac0cal0 {{ _1v25_ch0_offset: {=u8:?}, _1v25_ch1_offset: {=u8:?}, _1v25_gain: {=u8:?} }}",
                self._1v25_ch0_offset(),
                self._1v25_ch1_offset(),
                self._1v25_gain()
            )
        }
    }
    #[doc = "DAC0 calibration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dac0cal1(pub u32);
    impl Dac0cal1 {
        #[doc = "Channel 0 offset for the 2V5 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _2v5_ch0_offset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Channel 0 offset for the 2V5 reference."]
        #[inline(always)]
        pub const fn set__2v5_ch0_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Channel 1 offset for the 2V5 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _2v5_ch1_offset(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Channel 1 offset for the 2V5 reference."]
        #[inline(always)]
        pub const fn set__2v5_ch1_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Gain for the 2V5 reference."]
        #[must_use]
        #[inline(always)]
        pub const fn _2v5_gain(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x7f;
            val as u8
        }
        #[doc = "Gain for the 2V5 reference."]
        #[inline(always)]
        pub const fn set__2v5_gain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 16usize)) | (((val as u32) & 0x7f) << 16usize);
        }
    }
    impl Default for Dac0cal1 {
        #[inline(always)]
        fn default() -> Dac0cal1 {
            Dac0cal1(0)
        }
    }
    impl core::fmt::Debug for Dac0cal1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dac0cal1")
                .field("_2v5_ch0_offset", &self._2v5_ch0_offset())
                .field("_2v5_ch1_offset", &self._2v5_ch1_offset())
                .field("_2v5_gain", &self._2v5_gain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dac0cal1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dac0cal1 {{ _2v5_ch0_offset: {=u8:?}, _2v5_ch1_offset: {=u8:?}, _2v5_gain: {=u8:?} }}",
                self._2v5_ch0_offset(),
                self._2v5_ch1_offset(),
                self._2v5_gain()
            )
        }
    }
    #[doc = "DAC0 calibration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dac0cal2(pub u32);
    impl Dac0cal2 {
        #[doc = "Channel 0 offset for the VDD reference."]
        #[must_use]
        #[inline(always)]
        pub const fn vdd_ch0_offset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Channel 0 offset for the VDD reference."]
        #[inline(always)]
        pub const fn set_vdd_ch0_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Channel 1 offset for the VDD reference."]
        #[must_use]
        #[inline(always)]
        pub const fn vdd_ch1_offset(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Channel 1 offset for the VDD reference."]
        #[inline(always)]
        pub const fn set_vdd_ch1_offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Gain for the VDD reference."]
        #[must_use]
        #[inline(always)]
        pub const fn vdd_gain(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x7f;
            val as u8
        }
        #[doc = "Gain for the VDD reference."]
        #[inline(always)]
        pub const fn set_vdd_gain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 16usize)) | (((val as u32) & 0x7f) << 16usize);
        }
    }
    impl Default for Dac0cal2 {
        #[inline(always)]
        fn default() -> Dac0cal2 {
            Dac0cal2(0)
        }
    }
    impl core::fmt::Debug for Dac0cal2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dac0cal2")
                .field("vdd_ch0_offset", &self.vdd_ch0_offset())
                .field("vdd_ch1_offset", &self.vdd_ch1_offset())
                .field("vdd_gain", &self.vdd_gain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dac0cal2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dac0cal2 {{ vdd_ch0_offset: {=u8:?}, vdd_ch1_offset: {=u8:?}, vdd_gain: {=u8:?} }}",
                self.vdd_ch0_offset(),
                self.vdd_ch1_offset(),
                self.vdd_gain()
            )
        }
    }
    #[doc = "HFRCO calibration register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfrcocal0(pub u32);
    impl Hfrcocal0 {
        #[doc = "HFRCO TUNING value for the 1 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band1(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "HFRCO TUNING value for the 1 MHz band."]
        #[inline(always)]
        pub const fn set_band1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "HFRCO TUNING value for the 7 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band7(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "HFRCO TUNING value for the 7 MHz band."]
        #[inline(always)]
        pub const fn set_band7(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "HFRCO TUNING value for the 11 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band11(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "HFRCO TUNING value for the 11 MHz band."]
        #[inline(always)]
        pub const fn set_band11(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "HFRCO TUNING value for the 14 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band14(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "HFRCO TUNING value for the 14 MHz band."]
        #[inline(always)]
        pub const fn set_band14(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Hfrcocal0 {
        #[inline(always)]
        fn default() -> Hfrcocal0 {
            Hfrcocal0(0)
        }
    }
    impl core::fmt::Debug for Hfrcocal0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfrcocal0")
                .field("band1", &self.band1())
                .field("band7", &self.band7())
                .field("band11", &self.band11())
                .field("band14", &self.band14())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfrcocal0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfrcocal0 {{ band1: {=u8:?}, band7: {=u8:?}, band11: {=u8:?}, band14: {=u8:?} }}",
                self.band1(),
                self.band7(),
                self.band11(),
                self.band14()
            )
        }
    }
    #[doc = "HFRCO calibration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfrcocal1(pub u32);
    impl Hfrcocal1 {
        #[doc = "HFRCO TUNING value for the 21 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band21(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "HFRCO TUNING value for the 21 MHz band."]
        #[inline(always)]
        pub const fn set_band21(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "HFRCO TUNING value for the 28 MHz band."]
        #[must_use]
        #[inline(always)]
        pub const fn band28(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "HFRCO TUNING value for the 28 MHz band."]
        #[inline(always)]
        pub const fn set_band28(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
    }
    impl Default for Hfrcocal1 {
        #[inline(always)]
        fn default() -> Hfrcocal1 {
            Hfrcocal1(0)
        }
    }
    impl core::fmt::Debug for Hfrcocal1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfrcocal1")
                .field("band21", &self.band21())
                .field("band28", &self.band28())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfrcocal1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfrcocal1 {{ band21: {=u8:?}, band28: {=u8:?} }}",
                self.band21(),
                self.band28()
            )
        }
    }
    #[doc = "Memory information."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Meminfo(pub u32);
    impl Meminfo {
        #[doc = "Flash page size. The reference manual gives the encoding."]
        #[must_use]
        #[inline(always)]
        pub const fn flash_page_size(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Flash page size. The reference manual gives the encoding."]
        #[inline(always)]
        pub const fn set_flash_page_size(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Meminfo {
        #[inline(always)]
        fn default() -> Meminfo {
            Meminfo(0)
        }
    }
    impl core::fmt::Debug for Meminfo {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Meminfo")
                .field("flash_page_size", &self.flash_page_size())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Meminfo {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Meminfo {{ flash_page_size: {=u8:?} }}", self.flash_page_size())
        }
    }
    #[doc = "Flash and SRAM memory size, in kilobytes."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Msize(pub u32);
    impl Msize {
        #[doc = "Flash size, in kilobytes."]
        #[must_use]
        #[inline(always)]
        pub const fn flash(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Flash size, in kilobytes."]
        #[inline(always)]
        pub const fn set_flash(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "SRAM size, in kilobytes."]
        #[must_use]
        #[inline(always)]
        pub const fn sram(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "SRAM size, in kilobytes."]
        #[inline(always)]
        pub const fn set_sram(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Msize {
        #[inline(always)]
        fn default() -> Msize {
            Msize(0)
        }
    }
    impl core::fmt::Debug for Msize {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Msize")
                .field("flash", &self.flash())
                .field("sram", &self.sram())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Msize {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Msize {{ flash: {=u16:?}, sram: {=u16:?} }}",
                self.flash(),
                self.sram()
            )
        }
    }
    #[doc = "Part description."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Part(pub u32);
    impl Part {
        #[doc = "Device number (for example 990 for EFM32GG990)."]
        #[must_use]
        #[inline(always)]
        pub const fn device_number(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Device number (for example 990 for EFM32GG990)."]
        #[inline(always)]
        pub const fn set_device_number(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Device family (72 for Giant Gecko)."]
        #[must_use]
        #[inline(always)]
        pub const fn device_family(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Device family (72 for Giant Gecko)."]
        #[inline(always)]
        pub const fn set_device_family(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Production revision."]
        #[must_use]
        #[inline(always)]
        pub const fn prod_rev(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Production revision."]
        #[inline(always)]
        pub const fn set_prod_rev(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Part {
        #[inline(always)]
        fn default() -> Part {
            Part(0)
        }
    }
    impl core::fmt::Debug for Part {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Part")
                .field("device_number", &self.device_number())
                .field("device_family", &self.device_family())
                .field("prod_rev", &self.prod_rev())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Part {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Part {{ device_number: {=u16:?}, device_family: {=u8:?}, prod_rev: {=u8:?} }}",
                self.device_number(),
                self.device_family(),
                self.prod_rev()
            )
        }
    }
    #[doc = "High 32 bits of the device unique number."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Uniqueh(pub u32);
    impl Uniqueh {
        #[doc = "High 32 bits of the 64-bit device unique number."]
        #[must_use]
        #[inline(always)]
        pub const fn uniqueh(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "High 32 bits of the 64-bit device unique number."]
        #[inline(always)]
        pub const fn set_uniqueh(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Uniqueh {
        #[inline(always)]
        fn default() -> Uniqueh {
            Uniqueh(0)
        }
    }
    impl core::fmt::Debug for Uniqueh {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Uniqueh").field("uniqueh", &self.uniqueh()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Uniqueh {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Uniqueh {{ uniqueh: {=u32:?} }}", self.uniqueh())
        }
    }
    #[doc = "Low 32 bits of the device unique number."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Uniquel(pub u32);
    impl Uniquel {
        #[doc = "Low 32 bits of the 64-bit device unique number."]
        #[must_use]
        #[inline(always)]
        pub const fn uniquel(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Low 32 bits of the 64-bit device unique number."]
        #[inline(always)]
        pub const fn set_uniquel(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Uniquel {
        #[inline(always)]
        fn default() -> Uniquel {
            Uniquel(0)
        }
    }
    impl core::fmt::Debug for Uniquel {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Uniquel").field("uniquel", &self.uniquel()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Uniquel {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Uniquel {{ uniquel: {=u32:?} }}", self.uniquel())
        }
    }
}
