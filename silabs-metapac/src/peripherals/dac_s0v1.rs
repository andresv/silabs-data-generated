#[doc = "DAC peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dac {
    ptr: *mut u8,
}
unsafe impl Send for Dac {}
unsafe impl Sync for Dac {}
impl Dac {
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
    #[doc = "Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Channel 0 Control Register."]
    #[inline(always)]
    pub const fn ch0ctrl(self) -> crate::common::Reg<regs::Ch0ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Channel 1 Control Register."]
    #[inline(always)]
    pub const fn ch1ctrl(self) -> crate::common::Reg<regs::Ch1ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Channel 0 Data Register."]
    #[inline(always)]
    pub const fn ch0data(self) -> crate::common::Reg<regs::Ch0data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Channel 1 Data Register."]
    #[inline(always)]
    pub const fn ch1data(self) -> crate::common::Reg<regs::Ch1data, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Combined Data Register."]
    #[inline(always)]
    pub const fn combdata(self) -> crate::common::Reg<regs::Combdata, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Calibration Register."]
    #[inline(always)]
    pub const fn cal(self) -> crate::common::Reg<regs::Cal, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Bias Programming Register."]
    #[inline(always)]
    pub const fn biasprog(self) -> crate::common::Reg<regs::Biasprog, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Operational Amplifier Control Register."]
    #[inline(always)]
    pub const fn opactrl(self) -> crate::common::Reg<regs::Opactrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Operational Amplifier Offset Register."]
    #[inline(always)]
    pub const fn opaoffset(self) -> crate::common::Reg<regs::Opaoffset, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Operational Amplifier Mux Configuration Register."]
    #[inline(always)]
    pub const fn opa0mux(self) -> crate::common::Reg<regs::Opa0mux, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "Operational Amplifier Mux Configuration Register."]
    #[inline(always)]
    pub const fn opa1mux(self) -> crate::common::Reg<regs::Opa1mux, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Operational Amplifier Mux Configuration Register."]
    #[inline(always)]
    pub const fn opa2mux(self) -> crate::common::Reg<regs::Opa2mux, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
}
pub mod regs {
    #[doc = "Bias Programming Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Biasprog(pub u32);
    impl Biasprog {
        #[doc = "Bias Programming Value."]
        #[must_use]
        #[inline(always)]
        pub const fn biasprog(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Bias Programming Value."]
        #[inline(always)]
        pub const fn set_biasprog(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Half Bias Current."]
        #[must_use]
        #[inline(always)]
        pub const fn halfbias(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Half Bias Current."]
        #[inline(always)]
        pub const fn set_halfbias(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Bias Programming Value for OPA2."]
        #[must_use]
        #[inline(always)]
        pub const fn opa2biasprog(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Bias Programming Value for OPA2."]
        #[inline(always)]
        pub const fn set_opa2biasprog(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Half Bias Current."]
        #[must_use]
        #[inline(always)]
        pub const fn opa2halfbias(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Half Bias Current."]
        #[inline(always)]
        pub const fn set_opa2halfbias(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for Biasprog {
        #[inline(always)]
        fn default() -> Biasprog {
            Biasprog(0)
        }
    }
    impl core::fmt::Debug for Biasprog {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Biasprog")
                .field("biasprog", &self.biasprog())
                .field("halfbias", &self.halfbias())
                .field("opa2biasprog", &self.opa2biasprog())
                .field("opa2halfbias", &self.opa2halfbias())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Biasprog {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Biasprog {{ biasprog: {=u8:?}, halfbias: {=bool:?}, opa2biasprog: {=u8:?}, opa2halfbias: {=bool:?} }}",
                self.biasprog(),
                self.halfbias(),
                self.opa2biasprog(),
                self.opa2halfbias()
            )
        }
    }
    #[doc = "Calibration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cal(pub u32);
    impl Cal {
        #[doc = "Channel 0 Offset Calibration Value."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0offset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Channel 0 Offset Calibration Value."]
        #[inline(always)]
        pub const fn set_ch0offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Channel 1 Offset Calibration Value."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1offset(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Channel 1 Offset Calibration Value."]
        #[inline(always)]
        pub const fn set_ch1offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Gain Calibration Value."]
        #[must_use]
        #[inline(always)]
        pub const fn gain(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x7f;
            val as u8
        }
        #[doc = "Gain Calibration Value."]
        #[inline(always)]
        pub const fn set_gain(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 16usize)) | (((val as u32) & 0x7f) << 16usize);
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
                .field("ch0offset", &self.ch0offset())
                .field("ch1offset", &self.ch1offset())
                .field("gain", &self.gain())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cal {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cal {{ ch0offset: {=u8:?}, ch1offset: {=u8:?}, gain: {=u8:?} }}",
                self.ch0offset(),
                self.ch1offset(),
                self.gain()
            )
        }
    }
    #[doc = "Channel 0 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch0ctrl(pub u32);
    impl Ch0ctrl {
        #[doc = "Channel 0 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 0 Automatic Refresh Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn refren(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Automatic Refresh Enable."]
        #[inline(always)]
        pub const fn set_refren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 0 PRS Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prsen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 PRS Trigger Enable."]
        #[inline(always)]
        pub const fn set_prsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 0 PRS Trigger Select."]
        #[must_use]
        #[inline(always)]
        pub const fn prssel(&self) -> super::vals::Ch0ctrlPrssel {
            let val = (self.0 >> 4usize) & 0x0f;
            super::vals::Ch0ctrlPrssel::from_bits(val as u8)
        }
        #[doc = "Channel 0 PRS Trigger Select."]
        #[inline(always)]
        pub const fn set_prssel(&mut self, val: super::vals::Ch0ctrlPrssel) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val.to_bits() as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Ch0ctrl {
        #[inline(always)]
        fn default() -> Ch0ctrl {
            Ch0ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch0ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch0ctrl")
                .field("en", &self.en())
                .field("refren", &self.refren())
                .field("prsen", &self.prsen())
                .field("prssel", &self.prssel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch0ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch0ctrl {{ en: {=bool:?}, refren: {=bool:?}, prsen: {=bool:?}, prssel: {:?} }}",
                self.en(),
                self.refren(),
                self.prsen(),
                self.prssel()
            )
        }
    }
    #[doc = "Channel 0 Data Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch0data(pub u32);
    impl Ch0data {
        #[doc = "Channel 0 Data."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Channel 0 Data."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Ch0data {
        #[inline(always)]
        fn default() -> Ch0data {
            Ch0data(0)
        }
    }
    impl core::fmt::Debug for Ch0data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch0data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch0data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ch0data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Channel 1 Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch1ctrl(pub u32);
    impl Ch1ctrl {
        #[doc = "Channel 1 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Automatic Refresh Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn refren(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Automatic Refresh Enable."]
        #[inline(always)]
        pub const fn set_refren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 1 PRS Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prsen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 PRS Trigger Enable."]
        #[inline(always)]
        pub const fn set_prsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Channel 1 PRS Trigger Select."]
        #[must_use]
        #[inline(always)]
        pub const fn prssel(&self) -> super::vals::Ch1ctrlPrssel {
            let val = (self.0 >> 4usize) & 0x0f;
            super::vals::Ch1ctrlPrssel::from_bits(val as u8)
        }
        #[doc = "Channel 1 PRS Trigger Select."]
        #[inline(always)]
        pub const fn set_prssel(&mut self, val: super::vals::Ch1ctrlPrssel) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val.to_bits() as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Ch1ctrl {
        #[inline(always)]
        fn default() -> Ch1ctrl {
            Ch1ctrl(0)
        }
    }
    impl core::fmt::Debug for Ch1ctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch1ctrl")
                .field("en", &self.en())
                .field("refren", &self.refren())
                .field("prsen", &self.prsen())
                .field("prssel", &self.prssel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch1ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ch1ctrl {{ en: {=bool:?}, refren: {=bool:?}, prsen: {=bool:?}, prssel: {:?} }}",
                self.en(),
                self.refren(),
                self.prsen(),
                self.prssel()
            )
        }
    }
    #[doc = "Channel 1 Data Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ch1data(pub u32);
    impl Ch1data {
        #[doc = "Channel 1 Data."]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Channel 1 Data."]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
    }
    impl Default for Ch1data {
        #[inline(always)]
        fn default() -> Ch1data {
            Ch1data(0)
        }
    }
    impl core::fmt::Debug for Ch1data {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ch1data").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ch1data {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ch1data {{ data: {=u16:?} }}", self.data())
        }
    }
    #[doc = "Combined Data Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Combdata(pub u32);
    impl Combdata {
        #[doc = "Channel 0 Data."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0data(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Channel 0 Data."]
        #[inline(always)]
        pub const fn set_ch0data(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Channel 1 Data."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1data(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Channel 1 Data."]
        #[inline(always)]
        pub const fn set_ch1data(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Combdata {
        #[inline(always)]
        fn default() -> Combdata {
            Combdata(0)
        }
    }
    impl core::fmt::Debug for Combdata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Combdata")
                .field("ch0data", &self.ch0data())
                .field("ch1data", &self.ch1data())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Combdata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Combdata {{ ch0data: {=u16:?}, ch1data: {=u16:?} }}",
                self.ch0data(),
                self.ch1data()
            )
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Differential Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn diff(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Differential Mode."]
        #[inline(always)]
        pub const fn set_diff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Sine Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sinemode(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Sine Mode."]
        #[inline(always)]
        pub const fn set_sinemode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Conversion Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn convmode(&self) -> super::vals::Convmode {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Convmode::from_bits(val as u8)
        }
        #[doc = "Conversion Mode."]
        #[inline(always)]
        pub const fn set_convmode(&mut self, val: super::vals::Convmode) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Output Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn outmode(&self) -> super::vals::CtrlOutmode {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::CtrlOutmode::from_bits(val as u8)
        }
        #[doc = "Output Mode."]
        #[inline(always)]
        pub const fn set_outmode(&mut self, val: super::vals::CtrlOutmode) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "PRS Controlled Output Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn outenprs(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "PRS Controlled Output Enable."]
        #[inline(always)]
        pub const fn set_outenprs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Channel 0 Start Reset Prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0prescrst(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Start Reset Prescaler."]
        #[inline(always)]
        pub const fn set_ch0prescrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Reference Selection."]
        #[must_use]
        #[inline(always)]
        pub const fn refsel(&self) -> super::vals::Refsel {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Refsel::from_bits(val as u8)
        }
        #[doc = "Reference Selection."]
        #[inline(always)]
        pub const fn set_refsel(&mut self, val: super::vals::Refsel) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Prescaler Setting."]
        #[must_use]
        #[inline(always)]
        pub const fn presc(&self) -> super::vals::Presc {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Presc::from_bits(val as u8)
        }
        #[doc = "Prescaler Setting."]
        #[inline(always)]
        pub const fn set_presc(&mut self, val: super::vals::Presc) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "Refresh Interval Select."]
        #[must_use]
        #[inline(always)]
        pub const fn refrsel(&self) -> super::vals::Refrsel {
            let val = (self.0 >> 20usize) & 0x03;
            super::vals::Refrsel::from_bits(val as u8)
        }
        #[doc = "Refresh Interval Select."]
        #[inline(always)]
        pub const fn set_refrsel(&mut self, val: super::vals::Refrsel) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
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
                .field("diff", &self.diff())
                .field("sinemode", &self.sinemode())
                .field("convmode", &self.convmode())
                .field("outmode", &self.outmode())
                .field("outenprs", &self.outenprs())
                .field("ch0prescrst", &self.ch0prescrst())
                .field("refsel", &self.refsel())
                .field("presc", &self.presc())
                .field("refrsel", &self.refrsel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ diff: {=bool:?}, sinemode: {=bool:?}, convmode: {:?}, outmode: {:?}, outenprs: {=bool:?}, ch0prescrst: {=bool:?}, refsel: {:?}, presc: {:?}, refrsel: {:?} }}",
                self.diff(),
                self.sinemode(),
                self.convmode(),
                self.outmode(),
                self.outenprs(),
                self.ch0prescrst(),
                self.refsel(),
                self.presc(),
                self.refrsel()
            )
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "Channel 0 Conversion Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Conversion Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Conversion Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Conversion Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 0 Conversion Data Underflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0uf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Conversion Data Underflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch0uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 1 Conversion Data Underflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1uf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Conversion Data Underflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ch1uf(&mut self, val: bool) {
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
                .field("ch0", &self.ch0())
                .field("ch1", &self.ch1())
                .field("ch0uf", &self.ch0uf())
                .field("ch1uf", &self.ch1uf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ ch0: {=bool:?}, ch1: {=bool:?}, ch0uf: {=bool:?}, ch1uf: {=bool:?} }}",
                self.ch0(),
                self.ch1(),
                self.ch0uf(),
                self.ch1uf()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Channel 0 Conversion Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Conversion Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Conversion Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Conversion Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Channel 0 Data Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0uf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Data Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch0uf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Channel 1 Data Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1uf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Data Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ch1uf(&mut self, val: bool) {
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
                .field("ch0", &self.ch0())
                .field("ch1", &self.ch1())
                .field("ch0uf", &self.ch0uf())
                .field("ch1uf", &self.ch1uf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ ch0: {=bool:?}, ch1: {=bool:?}, ch0uf: {=bool:?}, ch1uf: {=bool:?} }}",
                self.ch0(),
                self.ch1(),
                self.ch0uf(),
                self.ch1uf()
            )
        }
    }
    #[doc = "Operational Amplifier Mux Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Opa0mux(pub u32);
    impl Opa0mux {
        #[doc = "OPA0 non-inverting Input Mux."]
        #[must_use]
        #[inline(always)]
        pub const fn possel(&self) -> super::vals::Opa0muxPossel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Opa0muxPossel::from_bits(val as u8)
        }
        #[doc = "OPA0 non-inverting Input Mux."]
        #[inline(always)]
        pub const fn set_possel(&mut self, val: super::vals::Opa0muxPossel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "OPA0 inverting Input Mux."]
        #[must_use]
        #[inline(always)]
        pub const fn negsel(&self) -> super::vals::Opa0muxNegsel {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Opa0muxNegsel::from_bits(val as u8)
        }
        #[doc = "OPA0 inverting Input Mux."]
        #[inline(always)]
        pub const fn set_negsel(&mut self, val: super::vals::Opa0muxNegsel) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "OPA0 Resistor Ladder Input Mux."]
        #[must_use]
        #[inline(always)]
        pub const fn resinmux(&self) -> super::vals::Opa0muxResinmux {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Opa0muxResinmux::from_bits(val as u8)
        }
        #[doc = "OPA0 Resistor Ladder Input Mux."]
        #[inline(always)]
        pub const fn set_resinmux(&mut self, val: super::vals::Opa0muxResinmux) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "OPA0 Positive Pad Input Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ppen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "OPA0 Positive Pad Input Enable."]
        #[inline(always)]
        pub const fn set_ppen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "OPA0 Negative Pad Input Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn npen(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "OPA0 Negative Pad Input Enable."]
        #[inline(always)]
        pub const fn set_npen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "OPA0 Output Enable Value."]
        #[must_use]
        #[inline(always)]
        pub const fn outpen(&self) -> super::vals::Opa0muxOutpen {
            let val = (self.0 >> 14usize) & 0x1f;
            super::vals::Opa0muxOutpen::from_bits(val as u8)
        }
        #[doc = "OPA0 Output Enable Value."]
        #[inline(always)]
        pub const fn set_outpen(&mut self, val: super::vals::Opa0muxOutpen) {
            self.0 = (self.0 & !(0x1f << 14usize)) | (((val.to_bits() as u32) & 0x1f) << 14usize);
        }
        #[doc = "Output Select."]
        #[must_use]
        #[inline(always)]
        pub const fn outmode(&self) -> super::vals::Opa0muxOutmode {
            let val = (self.0 >> 22usize) & 0x03;
            super::vals::Opa0muxOutmode::from_bits(val as u8)
        }
        #[doc = "Output Select."]
        #[inline(always)]
        pub const fn set_outmode(&mut self, val: super::vals::Opa0muxOutmode) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
        }
        #[doc = "OPA0 Next Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn nextout(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "OPA0 Next Enable."]
        #[inline(always)]
        pub const fn set_nextout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "OPA0 Resistor Ladder Select."]
        #[must_use]
        #[inline(always)]
        pub const fn ressel(&self) -> super::vals::Opa0muxRessel {
            let val = (self.0 >> 28usize) & 0x07;
            super::vals::Opa0muxRessel::from_bits(val as u8)
        }
        #[doc = "OPA0 Resistor Ladder Select."]
        #[inline(always)]
        pub const fn set_ressel(&mut self, val: super::vals::Opa0muxRessel) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val.to_bits() as u32) & 0x07) << 28usize);
        }
    }
    impl Default for Opa0mux {
        #[inline(always)]
        fn default() -> Opa0mux {
            Opa0mux(0)
        }
    }
    impl core::fmt::Debug for Opa0mux {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Opa0mux")
                .field("possel", &self.possel())
                .field("negsel", &self.negsel())
                .field("resinmux", &self.resinmux())
                .field("ppen", &self.ppen())
                .field("npen", &self.npen())
                .field("outpen", &self.outpen())
                .field("outmode", &self.outmode())
                .field("nextout", &self.nextout())
                .field("ressel", &self.ressel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Opa0mux {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Opa0mux {{ possel: {:?}, negsel: {:?}, resinmux: {:?}, ppen: {=bool:?}, npen: {=bool:?}, outpen: {:?}, outmode: {:?}, nextout: {=bool:?}, ressel: {:?} }}",
                self.possel(),
                self.negsel(),
                self.resinmux(),
                self.ppen(),
                self.npen(),
                self.outpen(),
                self.outmode(),
                self.nextout(),
                self.ressel()
            )
        }
    }
    #[doc = "Operational Amplifier Mux Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Opa1mux(pub u32);
    impl Opa1mux {
        #[doc = "OPA1 non-inverting Input Mux."]
        #[must_use]
        #[inline(always)]
        pub const fn possel(&self) -> super::vals::Opa1muxPossel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Opa1muxPossel::from_bits(val as u8)
        }
        #[doc = "OPA1 non-inverting Input Mux."]
        #[inline(always)]
        pub const fn set_possel(&mut self, val: super::vals::Opa1muxPossel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "OPA1 inverting Input Mux."]
        #[must_use]
        #[inline(always)]
        pub const fn negsel(&self) -> super::vals::Opa1muxNegsel {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Opa1muxNegsel::from_bits(val as u8)
        }
        #[doc = "OPA1 inverting Input Mux."]
        #[inline(always)]
        pub const fn set_negsel(&mut self, val: super::vals::Opa1muxNegsel) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "OPA1 Resistor Ladder Input Mux."]
        #[must_use]
        #[inline(always)]
        pub const fn resinmux(&self) -> super::vals::Opa1muxResinmux {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Opa1muxResinmux::from_bits(val as u8)
        }
        #[doc = "OPA1 Resistor Ladder Input Mux."]
        #[inline(always)]
        pub const fn set_resinmux(&mut self, val: super::vals::Opa1muxResinmux) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "OPA1 Positive Pad Input Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ppen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "OPA1 Positive Pad Input Enable."]
        #[inline(always)]
        pub const fn set_ppen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "OPA1 Negative Pad Input Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn npen(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "OPA1 Negative Pad Input Enable."]
        #[inline(always)]
        pub const fn set_npen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "OPA1 Output Enable Value."]
        #[must_use]
        #[inline(always)]
        pub const fn outpen(&self) -> super::vals::Opa1muxOutpen {
            let val = (self.0 >> 14usize) & 0x1f;
            super::vals::Opa1muxOutpen::from_bits(val as u8)
        }
        #[doc = "OPA1 Output Enable Value."]
        #[inline(always)]
        pub const fn set_outpen(&mut self, val: super::vals::Opa1muxOutpen) {
            self.0 = (self.0 & !(0x1f << 14usize)) | (((val.to_bits() as u32) & 0x1f) << 14usize);
        }
        #[doc = "Output Select."]
        #[must_use]
        #[inline(always)]
        pub const fn outmode(&self) -> super::vals::Opa1muxOutmode {
            let val = (self.0 >> 22usize) & 0x03;
            super::vals::Opa1muxOutmode::from_bits(val as u8)
        }
        #[doc = "Output Select."]
        #[inline(always)]
        pub const fn set_outmode(&mut self, val: super::vals::Opa1muxOutmode) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
        }
        #[doc = "OPA1 Next Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn nextout(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "OPA1 Next Enable."]
        #[inline(always)]
        pub const fn set_nextout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "OPA1 Resistor Ladder Select."]
        #[must_use]
        #[inline(always)]
        pub const fn ressel(&self) -> super::vals::Opa1muxRessel {
            let val = (self.0 >> 28usize) & 0x07;
            super::vals::Opa1muxRessel::from_bits(val as u8)
        }
        #[doc = "OPA1 Resistor Ladder Select."]
        #[inline(always)]
        pub const fn set_ressel(&mut self, val: super::vals::Opa1muxRessel) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val.to_bits() as u32) & 0x07) << 28usize);
        }
    }
    impl Default for Opa1mux {
        #[inline(always)]
        fn default() -> Opa1mux {
            Opa1mux(0)
        }
    }
    impl core::fmt::Debug for Opa1mux {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Opa1mux")
                .field("possel", &self.possel())
                .field("negsel", &self.negsel())
                .field("resinmux", &self.resinmux())
                .field("ppen", &self.ppen())
                .field("npen", &self.npen())
                .field("outpen", &self.outpen())
                .field("outmode", &self.outmode())
                .field("nextout", &self.nextout())
                .field("ressel", &self.ressel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Opa1mux {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Opa1mux {{ possel: {:?}, negsel: {:?}, resinmux: {:?}, ppen: {=bool:?}, npen: {=bool:?}, outpen: {:?}, outmode: {:?}, nextout: {=bool:?}, ressel: {:?} }}",
                self.possel(),
                self.negsel(),
                self.resinmux(),
                self.ppen(),
                self.npen(),
                self.outpen(),
                self.outmode(),
                self.nextout(),
                self.ressel()
            )
        }
    }
    #[doc = "Operational Amplifier Mux Configuration Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Opa2mux(pub u32);
    impl Opa2mux {
        #[doc = "OPA2 non-inverting Input Mux."]
        #[must_use]
        #[inline(always)]
        pub const fn possel(&self) -> super::vals::Opa2muxPossel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Opa2muxPossel::from_bits(val as u8)
        }
        #[doc = "OPA2 non-inverting Input Mux."]
        #[inline(always)]
        pub const fn set_possel(&mut self, val: super::vals::Opa2muxPossel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "OPA2 inverting Input Mux."]
        #[must_use]
        #[inline(always)]
        pub const fn negsel(&self) -> super::vals::Opa2muxNegsel {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Opa2muxNegsel::from_bits(val as u8)
        }
        #[doc = "OPA2 inverting Input Mux."]
        #[inline(always)]
        pub const fn set_negsel(&mut self, val: super::vals::Opa2muxNegsel) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "OPA2 Resistor Ladder Input Mux."]
        #[must_use]
        #[inline(always)]
        pub const fn resinmux(&self) -> super::vals::Opa2muxResinmux {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Opa2muxResinmux::from_bits(val as u8)
        }
        #[doc = "OPA2 Resistor Ladder Input Mux."]
        #[inline(always)]
        pub const fn set_resinmux(&mut self, val: super::vals::Opa2muxResinmux) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "OPA2 Positive Pad Input Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ppen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "OPA2 Positive Pad Input Enable."]
        #[inline(always)]
        pub const fn set_ppen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "OPA2 Negative Pad Input Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn npen(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "OPA2 Negative Pad Input Enable."]
        #[inline(always)]
        pub const fn set_npen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "OPA2 Output Location."]
        #[must_use]
        #[inline(always)]
        pub const fn outpen(&self) -> super::vals::Opa2muxOutpen {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Opa2muxOutpen::from_bits(val as u8)
        }
        #[doc = "OPA2 Output Location."]
        #[inline(always)]
        pub const fn set_outpen(&mut self, val: super::vals::Opa2muxOutpen) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "Output Select."]
        #[must_use]
        #[inline(always)]
        pub const fn outmode(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Output Select."]
        #[inline(always)]
        pub const fn set_outmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "OPA2 Next Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn nextout(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "OPA2 Next Enable."]
        #[inline(always)]
        pub const fn set_nextout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "OPA2 Resistor Ladder Select."]
        #[must_use]
        #[inline(always)]
        pub const fn ressel(&self) -> super::vals::Opa2muxRessel {
            let val = (self.0 >> 28usize) & 0x07;
            super::vals::Opa2muxRessel::from_bits(val as u8)
        }
        #[doc = "OPA2 Resistor Ladder Select."]
        #[inline(always)]
        pub const fn set_ressel(&mut self, val: super::vals::Opa2muxRessel) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val.to_bits() as u32) & 0x07) << 28usize);
        }
    }
    impl Default for Opa2mux {
        #[inline(always)]
        fn default() -> Opa2mux {
            Opa2mux(0)
        }
    }
    impl core::fmt::Debug for Opa2mux {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Opa2mux")
                .field("possel", &self.possel())
                .field("negsel", &self.negsel())
                .field("resinmux", &self.resinmux())
                .field("ppen", &self.ppen())
                .field("npen", &self.npen())
                .field("outpen", &self.outpen())
                .field("outmode", &self.outmode())
                .field("nextout", &self.nextout())
                .field("ressel", &self.ressel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Opa2mux {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Opa2mux {{ possel: {:?}, negsel: {:?}, resinmux: {:?}, ppen: {=bool:?}, npen: {=bool:?}, outpen: {:?}, outmode: {=bool:?}, nextout: {=bool:?}, ressel: {:?} }}",
                self.possel(),
                self.negsel(),
                self.resinmux(),
                self.ppen(),
                self.npen(),
                self.outpen(),
                self.outmode(),
                self.nextout(),
                self.ressel()
            )
        }
    }
    #[doc = "Operational Amplifier Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Opactrl(pub u32);
    impl Opactrl {
        #[doc = "OPA0 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn opa0en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "OPA0 Enable."]
        #[inline(always)]
        pub const fn set_opa0en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "OPA1 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn opa1en(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "OPA1 Enable."]
        #[inline(always)]
        pub const fn set_opa1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "OPA2 Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn opa2en(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "OPA2 Enable."]
        #[inline(always)]
        pub const fn set_opa2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "High Common Mode Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn opa0hcmdis(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "High Common Mode Disable."]
        #[inline(always)]
        pub const fn set_opa0hcmdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "High Common Mode Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn opa1hcmdis(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "High Common Mode Disable."]
        #[inline(always)]
        pub const fn set_opa1hcmdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "High Common Mode Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn opa2hcmdis(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "High Common Mode Disable."]
        #[inline(always)]
        pub const fn set_opa2hcmdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Disables Low Pass Filter."]
        #[must_use]
        #[inline(always)]
        pub const fn opa0lpfdis(&self) -> super::vals::Opa0lpfdis {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Opa0lpfdis::from_bits(val as u8)
        }
        #[doc = "Disables Low Pass Filter."]
        #[inline(always)]
        pub const fn set_opa0lpfdis(&mut self, val: super::vals::Opa0lpfdis) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Disables Low Pass Filter."]
        #[must_use]
        #[inline(always)]
        pub const fn opa1lpfdis(&self) -> super::vals::Opa1lpfdis {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Opa1lpfdis::from_bits(val as u8)
        }
        #[doc = "Disables Low Pass Filter."]
        #[inline(always)]
        pub const fn set_opa1lpfdis(&mut self, val: super::vals::Opa1lpfdis) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "Disables Low Pass Filter."]
        #[must_use]
        #[inline(always)]
        pub const fn opa2lpfdis(&self) -> super::vals::Opa2lpfdis {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Opa2lpfdis::from_bits(val as u8)
        }
        #[doc = "Disables Low Pass Filter."]
        #[inline(always)]
        pub const fn set_opa2lpfdis(&mut self, val: super::vals::Opa2lpfdis) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Short the non-inverting and inverting input."]
        #[must_use]
        #[inline(always)]
        pub const fn opa0short(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Short the non-inverting and inverting input."]
        #[inline(always)]
        pub const fn set_opa0short(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Short the non-inverting and inverting input."]
        #[must_use]
        #[inline(always)]
        pub const fn opa1short(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Short the non-inverting and inverting input."]
        #[inline(always)]
        pub const fn set_opa1short(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Short the non-inverting and inverting input."]
        #[must_use]
        #[inline(always)]
        pub const fn opa2short(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Short the non-inverting and inverting input."]
        #[inline(always)]
        pub const fn set_opa2short(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
    }
    impl Default for Opactrl {
        #[inline(always)]
        fn default() -> Opactrl {
            Opactrl(0)
        }
    }
    impl core::fmt::Debug for Opactrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Opactrl")
                .field("opa0en", &self.opa0en())
                .field("opa1en", &self.opa1en())
                .field("opa2en", &self.opa2en())
                .field("opa0hcmdis", &self.opa0hcmdis())
                .field("opa1hcmdis", &self.opa1hcmdis())
                .field("opa2hcmdis", &self.opa2hcmdis())
                .field("opa0lpfdis", &self.opa0lpfdis())
                .field("opa1lpfdis", &self.opa1lpfdis())
                .field("opa2lpfdis", &self.opa2lpfdis())
                .field("opa0short", &self.opa0short())
                .field("opa1short", &self.opa1short())
                .field("opa2short", &self.opa2short())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Opactrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Opactrl {{ opa0en: {=bool:?}, opa1en: {=bool:?}, opa2en: {=bool:?}, opa0hcmdis: {=bool:?}, opa1hcmdis: {=bool:?}, opa2hcmdis: {=bool:?}, opa0lpfdis: {:?}, opa1lpfdis: {:?}, opa2lpfdis: {:?}, opa0short: {=bool:?}, opa1short: {=bool:?}, opa2short: {=bool:?} }}",
                self.opa0en(),
                self.opa1en(),
                self.opa2en(),
                self.opa0hcmdis(),
                self.opa1hcmdis(),
                self.opa2hcmdis(),
                self.opa0lpfdis(),
                self.opa1lpfdis(),
                self.opa2lpfdis(),
                self.opa0short(),
                self.opa1short(),
                self.opa2short()
            )
        }
    }
    #[doc = "Operational Amplifier Offset Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Opaoffset(pub u32);
    impl Opaoffset {
        #[doc = "OPA2 Offset Configuration Value."]
        #[must_use]
        #[inline(always)]
        pub const fn opa2offset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "OPA2 Offset Configuration Value."]
        #[inline(always)]
        pub const fn set_opa2offset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
    }
    impl Default for Opaoffset {
        #[inline(always)]
        fn default() -> Opaoffset {
            Opaoffset(0)
        }
    }
    impl core::fmt::Debug for Opaoffset {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Opaoffset")
                .field("opa2offset", &self.opa2offset())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Opaoffset {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Opaoffset {{ opa2offset: {=u8:?} }}", self.opa2offset())
        }
    }
    #[doc = "Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Channel 0 Data Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn ch0dv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 0 Data Valid."]
        #[inline(always)]
        pub const fn set_ch0dv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel 1 Data Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn ch1dv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel 1 Data Valid."]
        #[inline(always)]
        pub const fn set_ch1dv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("ch0dv", &self.ch0dv())
                .field("ch1dv", &self.ch1dv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ ch0dv: {=bool:?}, ch1dv: {=bool:?} }}",
                self.ch0dv(),
                self.ch1dv()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch0ctrlPrssel {
        #[doc = "PRS ch 0 triggers channel 0 conversion."]
        Prsch0 = 0x0,
        #[doc = "PRS ch 1 triggers channel 0 conversion."]
        Prsch1 = 0x01,
        #[doc = "PRS ch 2 triggers channel 0 conversion."]
        Prsch2 = 0x02,
        #[doc = "PRS ch 3 triggers channel 0 conversion."]
        Prsch3 = 0x03,
        #[doc = "PRS ch 4 triggers channel 0 conversion."]
        Prsch4 = 0x04,
        #[doc = "PRS ch 5 triggers channel 0 conversion."]
        Prsch5 = 0x05,
        #[doc = "PRS ch 6 triggers channel 0 conversion."]
        Prsch6 = 0x06,
        #[doc = "PRS ch 7 triggers channel 0 conversion."]
        Prsch7 = 0x07,
        #[doc = "PRS ch 8 triggers channel 0 conversion."]
        Prsch8 = 0x08,
        #[doc = "PRS ch 9 triggers channel 0 conversion."]
        Prsch9 = 0x09,
        #[doc = "PRS ch 10 triggers channel 0 conversion."]
        Prsch10 = 0x0a,
        #[doc = "PRS ch 11 triggers channel 0 conversion."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Ch0ctrlPrssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch0ctrlPrssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch0ctrlPrssel {
        #[inline(always)]
        fn from(val: u8) -> Ch0ctrlPrssel {
            Ch0ctrlPrssel::from_bits(val)
        }
    }
    impl From<Ch0ctrlPrssel> for u8 {
        #[inline(always)]
        fn from(val: Ch0ctrlPrssel) -> u8 {
            Ch0ctrlPrssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ch1ctrlPrssel {
        #[doc = "PRS ch 0 triggers channel 1 conversion."]
        Prsch0 = 0x0,
        #[doc = "PRS ch 1 triggers channel 1 conversion."]
        Prsch1 = 0x01,
        #[doc = "PRS ch 2 triggers channel 1 conversion."]
        Prsch2 = 0x02,
        #[doc = "PRS ch 3 triggers channel 1 conversion."]
        Prsch3 = 0x03,
        #[doc = "PRS ch 4 triggers channel 1 conversion."]
        Prsch4 = 0x04,
        #[doc = "PRS ch 5 triggers channel 1 conversion."]
        Prsch5 = 0x05,
        #[doc = "PRS ch 6 triggers channel 1 conversion."]
        Prsch6 = 0x06,
        #[doc = "PRS ch 7 triggers channel 1 conversion."]
        Prsch7 = 0x07,
        #[doc = "PRS ch 8 triggers channel 1 conversion."]
        Prsch8 = 0x08,
        #[doc = "PRS ch 9 triggers channel 1 conversion."]
        Prsch9 = 0x09,
        #[doc = "PRS ch 10 triggers channel 1 conversion."]
        Prsch10 = 0x0a,
        #[doc = "PRS ch 11 triggers channel 1 conversion."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Ch1ctrlPrssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ch1ctrlPrssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ch1ctrlPrssel {
        #[inline(always)]
        fn from(val: u8) -> Ch1ctrlPrssel {
            Ch1ctrlPrssel::from_bits(val)
        }
    }
    impl From<Ch1ctrlPrssel> for u8 {
        #[inline(always)]
        fn from(val: Ch1ctrlPrssel) -> u8 {
            Ch1ctrlPrssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Convmode {
        #[doc = "DAC is set in continuous mode."]
        Continuous = 0x0,
        #[doc = "DAC is set in sample/hold mode."]
        Samplehold = 0x01,
        #[doc = "DAC is set in sample/shut off mode."]
        Sampleoff = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Convmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Convmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Convmode {
        #[inline(always)]
        fn from(val: u8) -> Convmode {
            Convmode::from_bits(val)
        }
    }
    impl From<Convmode> for u8 {
        #[inline(always)]
        fn from(val: Convmode) -> u8 {
            Convmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum CtrlOutmode {
        #[doc = "DAC output to pin and ADC disabled."]
        Disable = 0x0,
        #[doc = "DAC output to pin enabled. DAC output to ADC and ACMP disabled."]
        Pin = 0x01,
        #[doc = "DAC output to pin disabled. DAC output to ADC and ACMP enabled."]
        Adc = 0x02,
        #[doc = "DAC output to pin, ADC, and ACMP enabled."]
        Pinadc = 0x03,
    }
    impl CtrlOutmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> CtrlOutmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for CtrlOutmode {
        #[inline(always)]
        fn from(val: u8) -> CtrlOutmode {
            CtrlOutmode::from_bits(val)
        }
    }
    impl From<CtrlOutmode> for u8 {
        #[inline(always)]
        fn from(val: CtrlOutmode) -> u8 {
            CtrlOutmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa0lpfdis {
        _RESERVED_0 = 0x0,
        #[doc = "Disables the LPF between positive pad and positive input."]
        Plpfdis = 0x01,
        #[doc = "Disables the LPF between negative pad and negative input."]
        Nlpfdis = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Opa0lpfdis {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa0lpfdis {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa0lpfdis {
        #[inline(always)]
        fn from(val: u8) -> Opa0lpfdis {
            Opa0lpfdis::from_bits(val)
        }
    }
    impl From<Opa0lpfdis> for u8 {
        #[inline(always)]
        fn from(val: Opa0lpfdis) -> u8 {
            Opa0lpfdis::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa0muxNegsel {
        #[doc = "Input disabled."]
        Disable = 0x0,
        #[doc = "Unity Gain feedback path."]
        Ug = 0x01,
        #[doc = "OPA0 Resistor ladder as input."]
        Opatap = 0x02,
        #[doc = "Input from NEG PAD."]
        Negpad = 0x03,
    }
    impl Opa0muxNegsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa0muxNegsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa0muxNegsel {
        #[inline(always)]
        fn from(val: u8) -> Opa0muxNegsel {
            Opa0muxNegsel::from_bits(val)
        }
    }
    impl From<Opa0muxNegsel> for u8 {
        #[inline(always)]
        fn from(val: Opa0muxNegsel) -> u8 {
            Opa0muxNegsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa0muxOutmode {
        #[doc = "OPA0 output is disabled."]
        Disable = 0x0,
        #[doc = "Main OPA0 output to pin enabled."]
        Main = 0x01,
        #[doc = "OPA0 alternative output enabled."]
        Alt = 0x02,
        #[doc = "Main OPA0 output drives both main and alternative outputs."]
        All = 0x03,
    }
    impl Opa0muxOutmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa0muxOutmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa0muxOutmode {
        #[inline(always)]
        fn from(val: u8) -> Opa0muxOutmode {
            Opa0muxOutmode::from_bits(val)
        }
    }
    impl From<Opa0muxOutmode> for u8 {
        #[inline(always)]
        fn from(val: Opa0muxOutmode) -> u8 {
            Opa0muxOutmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa0muxOutpen {
        _RESERVED_0 = 0x0,
        #[doc = "Alternate Output 0."]
        Out0 = 0x01,
        #[doc = "Alternate Output 1."]
        Out1 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "Alternate Output 2."]
        Out2 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Alternate Output 3."]
        Out3 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Alternate Output 4."]
        Out4 = 0x10,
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
        _RESERVED_1f = 0x1f,
    }
    impl Opa0muxOutpen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa0muxOutpen {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa0muxOutpen {
        #[inline(always)]
        fn from(val: u8) -> Opa0muxOutpen {
            Opa0muxOutpen::from_bits(val)
        }
    }
    impl From<Opa0muxOutpen> for u8 {
        #[inline(always)]
        fn from(val: Opa0muxOutpen) -> u8 {
            Opa0muxOutpen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa0muxPossel {
        #[doc = "Input disabled."]
        Disable = 0x0,
        #[doc = "DAC as input."]
        Dac = 0x01,
        #[doc = "POS PAD as input."]
        Pospad = 0x02,
        #[doc = "OPA0 as input."]
        Opa0inp = 0x03,
        #[doc = "OPA0 Resistor ladder as input."]
        Opatap = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Opa0muxPossel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa0muxPossel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa0muxPossel {
        #[inline(always)]
        fn from(val: u8) -> Opa0muxPossel {
            Opa0muxPossel::from_bits(val)
        }
    }
    impl From<Opa0muxPossel> for u8 {
        #[inline(always)]
        fn from(val: Opa0muxPossel) -> u8 {
            Opa0muxPossel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa0muxResinmux {
        #[doc = "Set for Unity Gain."]
        Disable = 0x0,
        #[doc = "Set for OPA0 input."]
        Opa0inp = 0x01,
        #[doc = "NEG pad connected."]
        Negpad = 0x02,
        #[doc = "POS pad connected."]
        Pospad = 0x03,
        #[doc = "VSS connected."]
        Vss = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Opa0muxResinmux {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa0muxResinmux {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa0muxResinmux {
        #[inline(always)]
        fn from(val: u8) -> Opa0muxResinmux {
            Opa0muxResinmux::from_bits(val)
        }
    }
    impl From<Opa0muxResinmux> for u8 {
        #[inline(always)]
        fn from(val: Opa0muxResinmux) -> u8 {
            Opa0muxResinmux::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa0muxRessel {
        #[doc = "Gain of 1/3."]
        Res0 = 0x0,
        #[doc = "Gain of 1."]
        Res1 = 0x01,
        #[doc = "Gain of 1 2/3."]
        Res2 = 0x02,
        #[doc = "Gain of 2."]
        Res3 = 0x03,
        #[doc = "Gain of 3."]
        Res4 = 0x04,
        #[doc = "Gain of 4 1/3."]
        Res5 = 0x05,
        #[doc = "Gain of 7."]
        Res6 = 0x06,
        #[doc = "Gain of 15."]
        Res7 = 0x07,
    }
    impl Opa0muxRessel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa0muxRessel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa0muxRessel {
        #[inline(always)]
        fn from(val: u8) -> Opa0muxRessel {
            Opa0muxRessel::from_bits(val)
        }
    }
    impl From<Opa0muxRessel> for u8 {
        #[inline(always)]
        fn from(val: Opa0muxRessel) -> u8 {
            Opa0muxRessel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa1lpfdis {
        _RESERVED_0 = 0x0,
        #[doc = "Disables the LPF between positive pad and positive input."]
        Plpfdis = 0x01,
        #[doc = "Disables the LPF between negative pad and negative input."]
        Nlpfdis = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Opa1lpfdis {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa1lpfdis {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa1lpfdis {
        #[inline(always)]
        fn from(val: u8) -> Opa1lpfdis {
            Opa1lpfdis::from_bits(val)
        }
    }
    impl From<Opa1lpfdis> for u8 {
        #[inline(always)]
        fn from(val: Opa1lpfdis) -> u8 {
            Opa1lpfdis::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa1muxNegsel {
        #[doc = "Input disabled."]
        Disable = 0x0,
        #[doc = "Unity Gain feedback path."]
        Ug = 0x01,
        #[doc = "OPA1 Resistor ladder as input."]
        Opatap = 0x02,
        #[doc = "Input from NEG PAD."]
        Negpad = 0x03,
    }
    impl Opa1muxNegsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa1muxNegsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa1muxNegsel {
        #[inline(always)]
        fn from(val: u8) -> Opa1muxNegsel {
            Opa1muxNegsel::from_bits(val)
        }
    }
    impl From<Opa1muxNegsel> for u8 {
        #[inline(always)]
        fn from(val: Opa1muxNegsel) -> u8 {
            Opa1muxNegsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa1muxOutmode {
        #[doc = "OPA0 output is disabled."]
        Disable = 0x0,
        #[doc = "Main OPA1 output to pin enabled."]
        Main = 0x01,
        #[doc = "OPA1 alternative output enabled."]
        Alt = 0x02,
        #[doc = "Main OPA1 output drives both main and alternative outputs."]
        All = 0x03,
    }
    impl Opa1muxOutmode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa1muxOutmode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa1muxOutmode {
        #[inline(always)]
        fn from(val: u8) -> Opa1muxOutmode {
            Opa1muxOutmode::from_bits(val)
        }
    }
    impl From<Opa1muxOutmode> for u8 {
        #[inline(always)]
        fn from(val: Opa1muxOutmode) -> u8 {
            Opa1muxOutmode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa1muxOutpen {
        _RESERVED_0 = 0x0,
        #[doc = "Alternate Output 0."]
        Out0 = 0x01,
        #[doc = "Alternate Output 1."]
        Out1 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "Alternate Output 2."]
        Out2 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Alternate Output 3."]
        Out3 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Alternate Output 4."]
        Out4 = 0x10,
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
        _RESERVED_1f = 0x1f,
    }
    impl Opa1muxOutpen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa1muxOutpen {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa1muxOutpen {
        #[inline(always)]
        fn from(val: u8) -> Opa1muxOutpen {
            Opa1muxOutpen::from_bits(val)
        }
    }
    impl From<Opa1muxOutpen> for u8 {
        #[inline(always)]
        fn from(val: Opa1muxOutpen) -> u8 {
            Opa1muxOutpen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa1muxPossel {
        #[doc = "Input disabled."]
        Disable = 0x0,
        #[doc = "DAC as input."]
        Dac = 0x01,
        #[doc = "POS PAD as input."]
        Pospad = 0x02,
        #[doc = "OPA0 as input."]
        Opa0inp = 0x03,
        #[doc = "OPA 1 Resistor ladder as input."]
        Opatap = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Opa1muxPossel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa1muxPossel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa1muxPossel {
        #[inline(always)]
        fn from(val: u8) -> Opa1muxPossel {
            Opa1muxPossel::from_bits(val)
        }
    }
    impl From<Opa1muxPossel> for u8 {
        #[inline(always)]
        fn from(val: Opa1muxPossel) -> u8 {
            Opa1muxPossel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa1muxResinmux {
        #[doc = "Set for Unity Gain."]
        Disable = 0x0,
        #[doc = "Set for OPA0 input."]
        Opa0inp = 0x01,
        #[doc = "NEG PAD connected."]
        Negpad = 0x02,
        #[doc = "POS PAD connected."]
        Pospad = 0x03,
        #[doc = "VSS connected."]
        Vss = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Opa1muxResinmux {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa1muxResinmux {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa1muxResinmux {
        #[inline(always)]
        fn from(val: u8) -> Opa1muxResinmux {
            Opa1muxResinmux::from_bits(val)
        }
    }
    impl From<Opa1muxResinmux> for u8 {
        #[inline(always)]
        fn from(val: Opa1muxResinmux) -> u8 {
            Opa1muxResinmux::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa1muxRessel {
        #[doc = "Gain of 1/3."]
        Res0 = 0x0,
        #[doc = "Gain of 1."]
        Res1 = 0x01,
        #[doc = "Gain of 1 2/3."]
        Res2 = 0x02,
        #[doc = "Gain of 2."]
        Res3 = 0x03,
        #[doc = "Gain of 3."]
        Res4 = 0x04,
        #[doc = "Gain of 4 1/3."]
        Res5 = 0x05,
        #[doc = "Gain of 7."]
        Res6 = 0x06,
        #[doc = "Gain of 15."]
        Res7 = 0x07,
    }
    impl Opa1muxRessel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa1muxRessel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa1muxRessel {
        #[inline(always)]
        fn from(val: u8) -> Opa1muxRessel {
            Opa1muxRessel::from_bits(val)
        }
    }
    impl From<Opa1muxRessel> for u8 {
        #[inline(always)]
        fn from(val: Opa1muxRessel) -> u8 {
            Opa1muxRessel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa2lpfdis {
        _RESERVED_0 = 0x0,
        #[doc = "Disables the LPF between positive pad and positive input."]
        Plpfdis = 0x01,
        #[doc = "Disables the LPF between negative pad and negative input."]
        Nlpfdis = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Opa2lpfdis {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa2lpfdis {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa2lpfdis {
        #[inline(always)]
        fn from(val: u8) -> Opa2lpfdis {
            Opa2lpfdis::from_bits(val)
        }
    }
    impl From<Opa2lpfdis> for u8 {
        #[inline(always)]
        fn from(val: Opa2lpfdis) -> u8 {
            Opa2lpfdis::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa2muxNegsel {
        #[doc = "Input disabled."]
        Disable = 0x0,
        #[doc = "Unity Gain feedback path."]
        Ug = 0x01,
        #[doc = "OPA2 Resistor ladder as input."]
        Opatap = 0x02,
        #[doc = "Input from NEG PAD."]
        Negpad = 0x03,
    }
    impl Opa2muxNegsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa2muxNegsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa2muxNegsel {
        #[inline(always)]
        fn from(val: u8) -> Opa2muxNegsel {
            Opa2muxNegsel::from_bits(val)
        }
    }
    impl From<Opa2muxNegsel> for u8 {
        #[inline(always)]
        fn from(val: Opa2muxNegsel) -> u8 {
            Opa2muxNegsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa2muxOutpen {
        _RESERVED_0 = 0x0,
        #[doc = "Main Output 0."]
        Out0 = 0x01,
        #[doc = "Main Output 1."]
        Out1 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Opa2muxOutpen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa2muxOutpen {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa2muxOutpen {
        #[inline(always)]
        fn from(val: u8) -> Opa2muxOutpen {
            Opa2muxOutpen::from_bits(val)
        }
    }
    impl From<Opa2muxOutpen> for u8 {
        #[inline(always)]
        fn from(val: Opa2muxOutpen) -> u8 {
            Opa2muxOutpen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa2muxPossel {
        #[doc = "Input disabled."]
        Disable = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "POS PAD as input."]
        Pospad = 0x02,
        #[doc = "OPA1 as input."]
        Opa1inp = 0x03,
        #[doc = "OPA0 Resistor ladder as input."]
        Opatap = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Opa2muxPossel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa2muxPossel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa2muxPossel {
        #[inline(always)]
        fn from(val: u8) -> Opa2muxPossel {
            Opa2muxPossel::from_bits(val)
        }
    }
    impl From<Opa2muxPossel> for u8 {
        #[inline(always)]
        fn from(val: Opa2muxPossel) -> u8 {
            Opa2muxPossel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa2muxResinmux {
        #[doc = "Set for Unity Gain."]
        Disable = 0x0,
        #[doc = "Set for OPA1 input."]
        Opa1inp = 0x01,
        #[doc = "NEG PAD connected."]
        Negpad = 0x02,
        #[doc = "POS PAD connected."]
        Pospad = 0x03,
        #[doc = "VSS connected."]
        Vss = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Opa2muxResinmux {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa2muxResinmux {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa2muxResinmux {
        #[inline(always)]
        fn from(val: u8) -> Opa2muxResinmux {
            Opa2muxResinmux::from_bits(val)
        }
    }
    impl From<Opa2muxResinmux> for u8 {
        #[inline(always)]
        fn from(val: Opa2muxResinmux) -> u8 {
            Opa2muxResinmux::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Opa2muxRessel {
        #[doc = "Gain of 1/3."]
        Res0 = 0x0,
        #[doc = "Gain of 1."]
        Res1 = 0x01,
        #[doc = "Gain of 1 2/3."]
        Res2 = 0x02,
        #[doc = "Gain of 2."]
        Res3 = 0x03,
        #[doc = "Gain of 3."]
        Res4 = 0x04,
        #[doc = "Gain of 4 1/3."]
        Res5 = 0x05,
        #[doc = "Gain of 7."]
        Res6 = 0x06,
        #[doc = "Gain of 15."]
        Res7 = 0x07,
    }
    impl Opa2muxRessel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Opa2muxRessel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Opa2muxRessel {
        #[inline(always)]
        fn from(val: u8) -> Opa2muxRessel {
            Opa2muxRessel::from_bits(val)
        }
    }
    impl From<Opa2muxRessel> for u8 {
        #[inline(always)]
        fn from(val: Opa2muxRessel) -> u8 {
            Opa2muxRessel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Presc {
        Nodivision = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Presc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Presc {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Presc {
        #[inline(always)]
        fn from(val: u8) -> Presc {
            Presc::from_bits(val)
        }
    }
    impl From<Presc> for u8 {
        #[inline(always)]
        fn from(val: Presc) -> u8 {
            Presc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Refrsel {
        #[doc = "All channels with enabled refresh are refreshed every 8 prescaled cycles."]
        _8cycles = 0x0,
        #[doc = "All channels with enabled refresh are refreshed every 16 prescaled cycles."]
        _16cycles = 0x01,
        #[doc = "All channels with enabled refresh are refreshed every 32 prescaled cycles."]
        _32cycles = 0x02,
        #[doc = "All channels with enabled refresh are refreshed every 64 prescaled cycles."]
        _64cycles = 0x03,
    }
    impl Refrsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Refrsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Refrsel {
        #[inline(always)]
        fn from(val: u8) -> Refrsel {
            Refrsel::from_bits(val)
        }
    }
    impl From<Refrsel> for u8 {
        #[inline(always)]
        fn from(val: Refrsel) -> u8 {
            Refrsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Refsel {
        #[doc = "Internal 1.25 V bandgap reference."]
        _1v25 = 0x0,
        #[doc = "Internal 2.5 V bandgap reference."]
        _2v5 = 0x01,
        #[doc = "VDD reference."]
        Vdd = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Refsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Refsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Refsel {
        #[inline(always)]
        fn from(val: u8) -> Refsel {
            Refsel::from_bits(val)
        }
    }
    impl From<Refsel> for u8 {
        #[inline(always)]
        fn from(val: Refsel) -> u8 {
            Refsel::to_bits(val)
        }
    }
}
