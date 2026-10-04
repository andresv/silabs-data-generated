#[doc = "GPIO peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpio {
    ptr: *mut u8,
}
unsafe impl Send for Gpio {}
unsafe impl Sync for Gpio {}
impl Gpio {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Port Control Register."]
    #[inline(always)]
    pub const fn p_ctrl(self, n: usize) -> crate::common::Reg<regs::PortCtrl, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 36usize) as _) }
    }
    #[doc = "Port Pin Mode Low Register."]
    #[inline(always)]
    pub const fn p_model(self, n: usize) -> crate::common::Reg<regs::PortModel, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize + n * 36usize) as _) }
    }
    #[doc = "Port Pin Mode High Register."]
    #[inline(always)]
    pub const fn p_modeh(self, n: usize) -> crate::common::Reg<regs::PortModeh, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 36usize) as _) }
    }
    #[doc = "Port Data Out Register."]
    #[inline(always)]
    pub const fn p_dout(self, n: usize) -> crate::common::Reg<regs::PortDout, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize + n * 36usize) as _) }
    }
    #[doc = "Port Data Out Set Register (P_DOUTSET in the reference manual)."]
    #[inline(always)]
    pub const fn p_dout_set(self, n: usize) -> crate::common::Reg<regs::PortDout, crate::common::W> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 36usize) as _) }
    }
    #[doc = "Port Data Out Clear Register (P_DOUTCLR in the reference manual)."]
    #[inline(always)]
    pub const fn p_dout_clr(self, n: usize) -> crate::common::Reg<regs::PortDout, crate::common::W> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize + n * 36usize) as _) }
    }
    #[doc = "Port Data Out Toggle Register (P_DOUTTGL in the reference manual)."]
    #[inline(always)]
    pub const fn p_dout_tgl(self, n: usize) -> crate::common::Reg<regs::PortDout, crate::common::W> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize + n * 36usize) as _) }
    }
    #[doc = "Port Data In Register."]
    #[inline(always)]
    pub const fn p_din(self, n: usize) -> crate::common::Reg<regs::PortDin, crate::common::R> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize + n * 36usize) as _) }
    }
    #[doc = "Port Unlocked Pins Register."]
    #[inline(always)]
    pub const fn p_pinlockn(self, n: usize) -> crate::common::Reg<regs::PortPinlockn, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 36usize) as _) }
    }
    #[doc = "External Interrupt Port Select Low Register."]
    #[inline(always)]
    pub const fn extipsell(self) -> crate::common::Reg<regs::Extipsell, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "External Interrupt Port Select High Register."]
    #[inline(always)]
    pub const fn extipselh(self) -> crate::common::Reg<regs::Extipselh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "External Interrupt Rising Edge Trigger Register."]
    #[inline(always)]
    pub const fn extirise(self) -> crate::common::Reg<regs::Extirise, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize) as _) }
    }
    #[doc = "External Interrupt Falling Edge Trigger Register."]
    #[inline(always)]
    pub const fn extifall(self) -> crate::common::Reg<regs::Extifall, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x010cusize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0110usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0114usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0118usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x011cusize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0120usize) as _) }
    }
    #[doc = "Input Sense Register."]
    #[inline(always)]
    pub const fn insense(self) -> crate::common::Reg<regs::Insense, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0124usize) as _) }
    }
    #[doc = "Configuration Lock Register."]
    #[inline(always)]
    pub const fn lock(self) -> crate::common::Reg<regs::Lock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0128usize) as _) }
    }
    #[doc = "GPIO Control Register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x012cusize) as _) }
    }
    #[doc = "GPIO Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0130usize) as _) }
    }
    #[doc = "EM4 Wake-up Enable Register."]
    #[inline(always)]
    pub const fn em4wuen(self) -> crate::common::Reg<regs::Em4wuen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0134usize) as _) }
    }
    #[doc = "EM4 Wake-up Polarity Register."]
    #[inline(always)]
    pub const fn em4wupol(self) -> crate::common::Reg<regs::Em4wupol, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0138usize) as _) }
    }
    #[doc = "EM4 Wake-up Cause Register."]
    #[inline(always)]
    pub const fn em4wucause(self) -> crate::common::Reg<regs::Em4wucause, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x013cusize) as _) }
    }
}
pub mod regs {
    #[doc = "GPIO Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "EM4 Wake-up clear."]
        #[must_use]
        #[inline(always)]
        pub const fn em4wuclr(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "EM4 Wake-up clear."]
        #[inline(always)]
        pub const fn set_em4wuclr(&mut self, val: bool) {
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
            f.debug_struct("Cmd").field("em4wuclr", &self.em4wuclr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cmd {{ em4wuclr: {=bool:?} }}", self.em4wuclr())
        }
    }
    #[doc = "GPIO Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Enable EM4 retention."]
        #[must_use]
        #[inline(always)]
        pub const fn em4ret(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable EM4 retention."]
        #[inline(always)]
        pub const fn set_em4ret(&mut self, val: bool) {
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
            f.debug_struct("Ctrl").field("em4ret", &self.em4ret()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ctrl {{ em4ret: {=bool:?} }}", self.em4ret())
        }
    }
    #[doc = "EM4 Wake-up Cause Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Em4wucause(pub u32);
    impl Em4wucause {
        #[doc = "EM4 wake-up cause."]
        #[must_use]
        #[inline(always)]
        pub const fn em4wucause(&self) -> super::vals::Em4wucause {
            let val = (self.0 >> 0usize) & 0x3f;
            super::vals::Em4wucause::from_bits(val as u8)
        }
        #[doc = "EM4 wake-up cause."]
        #[inline(always)]
        pub const fn set_em4wucause(&mut self, val: super::vals::Em4wucause) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val.to_bits() as u32) & 0x3f) << 0usize);
        }
    }
    impl Default for Em4wucause {
        #[inline(always)]
        fn default() -> Em4wucause {
            Em4wucause(0)
        }
    }
    impl core::fmt::Debug for Em4wucause {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Em4wucause")
                .field("em4wucause", &self.em4wucause())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Em4wucause {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Em4wucause {{ em4wucause: {:?} }}", self.em4wucause())
        }
    }
    #[doc = "EM4 Wake-up Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Em4wuen(pub u32);
    impl Em4wuen {
        #[doc = "EM4 Wake-up enable."]
        #[must_use]
        #[inline(always)]
        pub const fn em4wuen(&self) -> super::vals::Em4wuen {
            let val = (self.0 >> 0usize) & 0x3f;
            super::vals::Em4wuen::from_bits(val as u8)
        }
        #[doc = "EM4 Wake-up enable."]
        #[inline(always)]
        pub const fn set_em4wuen(&mut self, val: super::vals::Em4wuen) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val.to_bits() as u32) & 0x3f) << 0usize);
        }
    }
    impl Default for Em4wuen {
        #[inline(always)]
        fn default() -> Em4wuen {
            Em4wuen(0)
        }
    }
    impl core::fmt::Debug for Em4wuen {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Em4wuen").field("em4wuen", &self.em4wuen()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Em4wuen {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Em4wuen {{ em4wuen: {:?} }}", self.em4wuen())
        }
    }
    #[doc = "EM4 Wake-up Polarity Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Em4wupol(pub u32);
    impl Em4wupol {
        #[doc = "EM4 Wake-up Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn em4wupol(&self) -> super::vals::Em4wupol {
            let val = (self.0 >> 0usize) & 0x3f;
            super::vals::Em4wupol::from_bits(val as u8)
        }
        #[doc = "EM4 Wake-up Polarity."]
        #[inline(always)]
        pub const fn set_em4wupol(&mut self, val: super::vals::Em4wupol) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val.to_bits() as u32) & 0x3f) << 0usize);
        }
    }
    impl Default for Em4wupol {
        #[inline(always)]
        fn default() -> Em4wupol {
            Em4wupol(0)
        }
    }
    impl core::fmt::Debug for Em4wupol {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Em4wupol").field("em4wupol", &self.em4wupol()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Em4wupol {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Em4wupol {{ em4wupol: {:?} }}", self.em4wupol())
        }
    }
    #[doc = "External Interrupt Falling Edge Trigger Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Extifall(pub u32);
    impl Extifall {
        #[doc = "External Interrupt n Falling Edge Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn extifall(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "External Interrupt n Falling Edge Trigger Enable."]
        #[inline(always)]
        pub const fn set_extifall(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Extifall {
        #[inline(always)]
        fn default() -> Extifall {
            Extifall(0)
        }
    }
    impl core::fmt::Debug for Extifall {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Extifall").field("extifall", &self.extifall()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Extifall {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Extifall {{ extifall: {=u16:?} }}", self.extifall())
        }
    }
    #[doc = "External Interrupt Port Select High Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Extipselh(pub u32);
    impl Extipselh {
        #[doc = "External Interrupt 8 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel8(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 8 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel8(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "External Interrupt 9 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel9(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 9 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel9(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "External Interrupt 10 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel10(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 10 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel10(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "External Interrupt 11 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel11(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 12usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 11 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel11(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val.to_bits() as u32) & 0x07) << 12usize);
        }
        #[doc = "External Interrupt 12 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel12(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 12 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel12(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "External Interrupt 13 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel13(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 20usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 13 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel13(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 20usize)) | (((val.to_bits() as u32) & 0x07) << 20usize);
        }
        #[doc = "External Interrupt 14 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel14(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 24usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 14 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel14(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 24usize)) | (((val.to_bits() as u32) & 0x07) << 24usize);
        }
        #[doc = "External Interrupt 15 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel15(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 28usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 15 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel15(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val.to_bits() as u32) & 0x07) << 28usize);
        }
    }
    impl Default for Extipselh {
        #[inline(always)]
        fn default() -> Extipselh {
            Extipselh(0)
        }
    }
    impl core::fmt::Debug for Extipselh {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Extipselh")
                .field("extipsel8", &self.extipsel8())
                .field("extipsel9", &self.extipsel9())
                .field("extipsel10", &self.extipsel10())
                .field("extipsel11", &self.extipsel11())
                .field("extipsel12", &self.extipsel12())
                .field("extipsel13", &self.extipsel13())
                .field("extipsel14", &self.extipsel14())
                .field("extipsel15", &self.extipsel15())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Extipselh {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Extipselh {{ extipsel8: {:?}, extipsel9: {:?}, extipsel10: {:?}, extipsel11: {:?}, extipsel12: {:?}, extipsel13: {:?}, extipsel14: {:?}, extipsel15: {:?} }}",
                self.extipsel8(),
                self.extipsel9(),
                self.extipsel10(),
                self.extipsel11(),
                self.extipsel12(),
                self.extipsel13(),
                self.extipsel14(),
                self.extipsel15()
            )
        }
    }
    #[doc = "External Interrupt Port Select Low Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Extipsell(pub u32);
    impl Extipsell {
        #[doc = "External Interrupt 0 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel0(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 0 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel0(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "External Interrupt 1 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel1(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 1 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel1(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "External Interrupt 2 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel2(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 2 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel2(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "External Interrupt 3 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel3(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 12usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 3 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel3(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val.to_bits() as u32) & 0x07) << 12usize);
        }
        #[doc = "External Interrupt 4 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel4(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 4 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel4(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "External Interrupt 5 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel5(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 20usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 5 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel5(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 20usize)) | (((val.to_bits() as u32) & 0x07) << 20usize);
        }
        #[doc = "External Interrupt 6 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel6(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 24usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 6 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel6(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 24usize)) | (((val.to_bits() as u32) & 0x07) << 24usize);
        }
        #[doc = "External Interrupt 7 Port Select."]
        #[must_use]
        #[inline(always)]
        pub const fn extipsel7(&self) -> super::vals::Extipsel {
            let val = (self.0 >> 28usize) & 0x07;
            super::vals::Extipsel::from_bits(val as u8)
        }
        #[doc = "External Interrupt 7 Port Select."]
        #[inline(always)]
        pub const fn set_extipsel7(&mut self, val: super::vals::Extipsel) {
            self.0 = (self.0 & !(0x07 << 28usize)) | (((val.to_bits() as u32) & 0x07) << 28usize);
        }
    }
    impl Default for Extipsell {
        #[inline(always)]
        fn default() -> Extipsell {
            Extipsell(0)
        }
    }
    impl core::fmt::Debug for Extipsell {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Extipsell")
                .field("extipsel0", &self.extipsel0())
                .field("extipsel1", &self.extipsel1())
                .field("extipsel2", &self.extipsel2())
                .field("extipsel3", &self.extipsel3())
                .field("extipsel4", &self.extipsel4())
                .field("extipsel5", &self.extipsel5())
                .field("extipsel6", &self.extipsel6())
                .field("extipsel7", &self.extipsel7())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Extipsell {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Extipsell {{ extipsel0: {:?}, extipsel1: {:?}, extipsel2: {:?}, extipsel3: {:?}, extipsel4: {:?}, extipsel5: {:?}, extipsel6: {:?}, extipsel7: {:?} }}",
                self.extipsel0(),
                self.extipsel1(),
                self.extipsel2(),
                self.extipsel3(),
                self.extipsel4(),
                self.extipsel5(),
                self.extipsel6(),
                self.extipsel7()
            )
        }
    }
    #[doc = "External Interrupt Rising Edge Trigger Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Extirise(pub u32);
    impl Extirise {
        #[doc = "External Interrupt n Rising Edge Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn extirise(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "External Interrupt n Rising Edge Trigger Enable."]
        #[inline(always)]
        pub const fn set_extirise(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Extirise {
        #[inline(always)]
        fn default() -> Extirise {
            Extirise(0)
        }
    }
    impl core::fmt::Debug for Extirise {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Extirise").field("extirise", &self.extirise()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Extirise {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Extirise {{ extirise: {=u16:?} }}", self.extirise())
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "External Interrupt n Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ext(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "External Interrupt n Enable."]
        #[inline(always)]
        pub const fn set_ext(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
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
            f.debug_struct("Ien").field("ext", &self.ext()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ien {{ ext: {=u16:?} }}", self.ext())
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "External Interrupt Flag n."]
        #[must_use]
        #[inline(always)]
        pub const fn ext(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "External Interrupt Flag n."]
        #[inline(always)]
        pub const fn set_ext(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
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
            f.debug_struct("If").field("ext", &self.ext()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "If {{ ext: {=u16:?} }}", self.ext())
        }
    }
    #[doc = "Input Sense Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Insense(pub u32);
    impl Insense {
        #[doc = "Interrupt Sense Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn int(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt Sense Enable."]
        #[inline(always)]
        pub const fn set_int(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "PRS Sense Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn prs(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "PRS Sense Enable."]
        #[inline(always)]
        pub const fn set_prs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Insense {
        #[inline(always)]
        fn default() -> Insense {
            Insense(0)
        }
    }
    impl core::fmt::Debug for Insense {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Insense")
                .field("int", &self.int())
                .field("prs", &self.prs())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Insense {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Insense {{ int: {=bool:?}, prs: {=bool:?} }}",
                self.int(),
                self.prs()
            )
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
    #[doc = "Port Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PortCtrl(pub u32);
    impl PortCtrl {
        #[doc = "Drive Mode Select."]
        #[must_use]
        #[inline(always)]
        pub const fn drivemode(&self) -> super::vals::Drivemode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Drivemode::from_bits(val as u8)
        }
        #[doc = "Drive Mode Select."]
        #[inline(always)]
        pub const fn set_drivemode(&mut self, val: super::vals::Drivemode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
    }
    impl Default for PortCtrl {
        #[inline(always)]
        fn default() -> PortCtrl {
            PortCtrl(0)
        }
    }
    impl core::fmt::Debug for PortCtrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PortCtrl")
                .field("drivemode", &self.drivemode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PortCtrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "PortCtrl {{ drivemode: {:?} }}", self.drivemode())
        }
    }
    #[doc = "Port Data In Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PortDin(pub u32);
    impl PortDin {
        #[doc = "Data In."]
        #[must_use]
        #[inline(always)]
        pub const fn din(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Data In."]
        #[inline(always)]
        pub const fn set_din(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for PortDin {
        #[inline(always)]
        fn default() -> PortDin {
            PortDin(0)
        }
    }
    impl core::fmt::Debug for PortDin {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PortDin").field("din", &self.din()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PortDin {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "PortDin {{ din: {=u16:?} }}", self.din())
        }
    }
    #[doc = "Port Data Out Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PortDout(pub u32);
    impl PortDout {
        #[doc = "Data Out."]
        #[must_use]
        #[inline(always)]
        pub const fn dout(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Data Out."]
        #[inline(always)]
        pub const fn set_dout(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for PortDout {
        #[inline(always)]
        fn default() -> PortDout {
            PortDout(0)
        }
    }
    impl core::fmt::Debug for PortDout {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PortDout").field("dout", &self.dout()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PortDout {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "PortDout {{ dout: {=u16:?} }}", self.dout())
        }
    }
    #[doc = "Port Pin Mode High Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PortModeh(pub u32);
    impl PortModeh {
        #[doc = "Pin 8 Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self, n: usize) -> super::vals::Mode {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x0f;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "Pin 8 Mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, n: usize, val: super::vals::Mode) {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x0f << offs)) | (((val.to_bits() as u32) & 0x0f) << offs);
        }
    }
    impl Default for PortModeh {
        #[inline(always)]
        fn default() -> PortModeh {
            PortModeh(0)
        }
    }
    impl core::fmt::Debug for PortModeh {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PortModeh")
                .field("mode[0]", &self.mode(0usize))
                .field("mode[1]", &self.mode(1usize))
                .field("mode[2]", &self.mode(2usize))
                .field("mode[3]", &self.mode(3usize))
                .field("mode[4]", &self.mode(4usize))
                .field("mode[5]", &self.mode(5usize))
                .field("mode[6]", &self.mode(6usize))
                .field("mode[7]", &self.mode(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PortModeh {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "PortModeh {{ mode[0]: {:?}, mode[1]: {:?}, mode[2]: {:?}, mode[3]: {:?}, mode[4]: {:?}, mode[5]: {:?}, mode[6]: {:?}, mode[7]: {:?} }}",
                self.mode(0usize),
                self.mode(1usize),
                self.mode(2usize),
                self.mode(3usize),
                self.mode(4usize),
                self.mode(5usize),
                self.mode(6usize),
                self.mode(7usize)
            )
        }
    }
    #[doc = "Port Pin Mode Low Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PortModel(pub u32);
    impl PortModel {
        #[doc = "Pin 0 Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self, n: usize) -> super::vals::Mode {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x0f;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "Pin 0 Mode."]
        #[inline(always)]
        pub const fn set_mode(&mut self, n: usize, val: super::vals::Mode) {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x0f << offs)) | (((val.to_bits() as u32) & 0x0f) << offs);
        }
    }
    impl Default for PortModel {
        #[inline(always)]
        fn default() -> PortModel {
            PortModel(0)
        }
    }
    impl core::fmt::Debug for PortModel {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PortModel")
                .field("mode[0]", &self.mode(0usize))
                .field("mode[1]", &self.mode(1usize))
                .field("mode[2]", &self.mode(2usize))
                .field("mode[3]", &self.mode(3usize))
                .field("mode[4]", &self.mode(4usize))
                .field("mode[5]", &self.mode(5usize))
                .field("mode[6]", &self.mode(6usize))
                .field("mode[7]", &self.mode(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PortModel {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "PortModel {{ mode[0]: {:?}, mode[1]: {:?}, mode[2]: {:?}, mode[3]: {:?}, mode[4]: {:?}, mode[5]: {:?}, mode[6]: {:?}, mode[7]: {:?} }}",
                self.mode(0usize),
                self.mode(1usize),
                self.mode(2usize),
                self.mode(3usize),
                self.mode(4usize),
                self.mode(5usize),
                self.mode(6usize),
                self.mode(7usize)
            )
        }
    }
    #[doc = "Port Unlocked Pins Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PortPinlockn(pub u32);
    impl PortPinlockn {
        #[doc = "Unlocked Pins."]
        #[must_use]
        #[inline(always)]
        pub const fn pinlockn(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Unlocked Pins."]
        #[inline(always)]
        pub const fn set_pinlockn(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for PortPinlockn {
        #[inline(always)]
        fn default() -> PortPinlockn {
            PortPinlockn(0)
        }
    }
    impl core::fmt::Debug for PortPinlockn {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PortPinlockn")
                .field("pinlockn", &self.pinlockn())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PortPinlockn {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "PortPinlockn {{ pinlockn: {=u16:?} }}", self.pinlockn())
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "Serial Wire Clock Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn swclkpen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Serial Wire Clock Pin Enable."]
        #[inline(always)]
        pub const fn set_swclkpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Serial Wire Data Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn swdiopen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Serial Wire Data Pin Enable."]
        #[inline(always)]
        pub const fn set_swdiopen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Serial Wire Viewer Output Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn swopen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Serial Wire Viewer Output Pin Enable."]
        #[inline(always)]
        pub const fn set_swopen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "I/O Location."]
        #[must_use]
        #[inline(always)]
        pub const fn swlocation(&self) -> super::vals::Swlocation {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Swlocation::from_bits(val as u8)
        }
        #[doc = "I/O Location."]
        #[inline(always)]
        pub const fn set_swlocation(&mut self, val: super::vals::Swlocation) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "ETM Trace Clock Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tclkpen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "ETM Trace Clock Pin Enable."]
        #[inline(always)]
        pub const fn set_tclkpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "ETM Trace Data Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn td0pen(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "ETM Trace Data Pin Enable."]
        #[inline(always)]
        pub const fn set_td0pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "ETM Trace Data Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn td1pen(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "ETM Trace Data Pin Enable."]
        #[inline(always)]
        pub const fn set_td1pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "ETM Trace Data Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn td2pen(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "ETM Trace Data Pin Enable."]
        #[inline(always)]
        pub const fn set_td2pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "ETM Trace Data Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn td3pen(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "ETM Trace Data Pin Enable."]
        #[inline(always)]
        pub const fn set_td3pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "I/O Location."]
        #[must_use]
        #[inline(always)]
        pub const fn etmlocation(&self) -> super::vals::Etmlocation {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Etmlocation::from_bits(val as u8)
        }
        #[doc = "I/O Location."]
        #[inline(always)]
        pub const fn set_etmlocation(&mut self, val: super::vals::Etmlocation) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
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
                .field("swclkpen", &self.swclkpen())
                .field("swdiopen", &self.swdiopen())
                .field("swopen", &self.swopen())
                .field("swlocation", &self.swlocation())
                .field("tclkpen", &self.tclkpen())
                .field("td0pen", &self.td0pen())
                .field("td1pen", &self.td1pen())
                .field("td2pen", &self.td2pen())
                .field("td3pen", &self.td3pen())
                .field("etmlocation", &self.etmlocation())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ swclkpen: {=bool:?}, swdiopen: {=bool:?}, swopen: {=bool:?}, swlocation: {:?}, tclkpen: {=bool:?}, td0pen: {=bool:?}, td1pen: {=bool:?}, td2pen: {=bool:?}, td3pen: {=bool:?}, etmlocation: {:?} }}",
                self.swclkpen(),
                self.swdiopen(),
                self.swopen(),
                self.swlocation(),
                self.tclkpen(),
                self.td0pen(),
                self.td1pen(),
                self.td2pen(),
                self.td3pen(),
                self.etmlocation()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Drivemode {
        #[doc = "6 mA drive current."]
        Standard = 0x0,
        #[doc = "0.1 mA drive current."]
        Lowest = 0x01,
        #[doc = "20 mA drive current."]
        High = 0x02,
        #[doc = "1 mA drive current."]
        Low = 0x03,
    }
    impl Drivemode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Drivemode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Drivemode {
        #[inline(always)]
        fn from(val: u8) -> Drivemode {
            Drivemode::from_bits(val)
        }
    }
    impl From<Drivemode> for u8 {
        #[inline(always)]
        fn from(val: Drivemode) -> u8 {
            Drivemode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Em4wucause {
        _RESERVED_0 = 0x0,
        #[doc = "This bit indicates an em4 wake-up request occurred on pin A0."]
        A0 = 0x01,
        #[doc = "This bit indicates an em4 wake-up request occurred on pin A6."]
        A6 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "This bit indicates an em4 wake-up request occurred on pin C9."]
        C9 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "This bit indicates an em4 wake-up request occurred on pin F1."]
        F1 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "This bit indicates an em4 wake-up request occurred on pin F2."]
        F2 = 0x10,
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
        #[doc = "This bit indicates an em4 wake-up request occurred on pin E13."]
        E13 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        _RESERVED_30 = 0x30,
        _RESERVED_31 = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Em4wucause {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Em4wucause {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Em4wucause {
        #[inline(always)]
        fn from(val: u8) -> Em4wucause {
            Em4wucause::from_bits(val)
        }
    }
    impl From<Em4wucause> for u8 {
        #[inline(always)]
        fn from(val: Em4wucause) -> u8 {
            Em4wucause::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Em4wuen {
        _RESERVED_0 = 0x0,
        #[doc = "Enable em4 wakeup on pin A0."]
        A0 = 0x01,
        #[doc = "Enable em4 wakeup on pin A6."]
        A6 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "Enable em4 wakeup on pin C9."]
        C9 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Enable em4 wakeup on pin F1."]
        F1 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Enable em4 wakeup on pin F2."]
        F2 = 0x10,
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
        #[doc = "Enable em4 wakeup on pin E13."]
        E13 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        _RESERVED_30 = 0x30,
        _RESERVED_31 = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Em4wuen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Em4wuen {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Em4wuen {
        #[inline(always)]
        fn from(val: u8) -> Em4wuen {
            Em4wuen::from_bits(val)
        }
    }
    impl From<Em4wuen> for u8 {
        #[inline(always)]
        fn from(val: Em4wuen) -> u8 {
            Em4wuen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Em4wupol {
        _RESERVED_0 = 0x0,
        #[doc = "Determines polarity on pin A0."]
        A0 = 0x01,
        #[doc = "Determines polarity on pin A6."]
        A6 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "Determines polarity on pin C9."]
        C9 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Determines polarity on pin F1."]
        F1 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Determines polarity on pin F2."]
        F2 = 0x10,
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
        #[doc = "Determines polarity on pin E13."]
        E13 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        _RESERVED_23 = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
        _RESERVED_30 = 0x30,
        _RESERVED_31 = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Em4wupol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Em4wupol {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Em4wupol {
        #[inline(always)]
        fn from(val: u8) -> Em4wupol {
            Em4wupol::from_bits(val)
        }
    }
    impl From<Em4wupol> for u8 {
        #[inline(always)]
        fn from(val: Em4wupol) -> u8 {
            Em4wupol::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Etmlocation {
        #[doc = "Location 0."]
        Loc0 = 0x0,
        #[doc = "Location 1."]
        Loc1 = 0x01,
        #[doc = "Location 2."]
        Loc2 = 0x02,
        #[doc = "Location 3."]
        Loc3 = 0x03,
    }
    impl Etmlocation {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Etmlocation {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Etmlocation {
        #[inline(always)]
        fn from(val: u8) -> Etmlocation {
            Etmlocation::from_bits(val)
        }
    }
    impl From<Etmlocation> for u8 {
        #[inline(always)]
        fn from(val: Etmlocation) -> u8 {
            Etmlocation::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Extipsel {
        #[doc = "Port A pin 0 selected for external interrupt 0."]
        Porta = 0x0,
        #[doc = "Port B pin 0 selected for external interrupt 0."]
        Portb = 0x01,
        #[doc = "Port C pin 0 selected for external interrupt 0."]
        Portc = 0x02,
        #[doc = "Port D pin 0 selected for external interrupt 0."]
        Portd = 0x03,
        #[doc = "Port E pin 0 selected for external interrupt 0."]
        Porte = 0x04,
        #[doc = "Port F pin 0 selected for external interrupt 0."]
        Portf = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Extipsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Extipsel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Extipsel {
        #[inline(always)]
        fn from(val: u8) -> Extipsel {
            Extipsel::from_bits(val)
        }
    }
    impl From<Extipsel> for u8 {
        #[inline(always)]
        fn from(val: Extipsel) -> u8 {
            Extipsel::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Lockkey(u16);
    impl Lockkey {
        pub const Unlocked: Self = Self(0x0);
        pub const Locked: Self = Self(0x01);
        #[doc = "Write this key to unlock the registers. Any other value locks them."]
        pub const Unlock: Self = Self(0xa534);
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
                0xa534 => f.write_str("Unlock"),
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
                0xa534 => defmt::write!(f, "Unlock"),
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
    pub enum Mode {
        #[doc = "Input disabled. Pullup if DOUT is set."]
        Disabled = 0x0,
        #[doc = "Input enabled. Filter if DOUT is set."]
        Input = 0x01,
        #[doc = "Input enabled. DOUT determines pull direction."]
        Inputpull = 0x02,
        #[doc = "Input enabled with filter. DOUT determines pull direction."]
        Inputpullfilter = 0x03,
        #[doc = "Push-pull output."]
        Pushpull = 0x04,
        #[doc = "Push-pull output with drive-strength set by DRIVEMODE (PUSHPULLDRIVE in the reference manual)."]
        Pushpullalt = 0x05,
        #[doc = "Wired-or output."]
        Wiredor = 0x06,
        #[doc = "Wired-or output with pull-down."]
        Wiredorpulldown = 0x07,
        #[doc = "Open-drain output."]
        Wiredand = 0x08,
        #[doc = "Open-drain output with filter."]
        Wiredandfilter = 0x09,
        #[doc = "Open-drain output with pullup."]
        Wiredandpullup = 0x0a,
        #[doc = "Open-drain output with filter and pullup."]
        Wiredandpullupfilter = 0x0b,
        #[doc = "Open-drain output with drive-strength set by DRIVEMODE (WIREDANDDRIVE in the reference manual)."]
        Wiredandalt = 0x0c,
        #[doc = "Open-drain output with filter and drive-strength set by DRIVEMODE (WIREDANDDRIVEFILTER in the reference manual)."]
        Wiredandaltfilter = 0x0d,
        #[doc = "Open-drain output with pullup and drive-strength set by DRIVEMODE (WIREDANDDRIVEPULLUP in the reference manual)."]
        Wiredandaltpullup = 0x0e,
        #[doc = "Open-drain output with filter, pullup and drive-strength set by DRIVEMODE (WIREDANDDRIVEPULLUPFILTER in the reference manual)."]
        Wiredandaltpullupfilter = 0x0f,
    }
    impl Mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode {
            unsafe { core::mem::transmute(val & 0x0f) }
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
    pub enum Swlocation {
        #[doc = "Location 0."]
        Loc0 = 0x0,
        #[doc = "Location 1."]
        Loc1 = 0x01,
        #[doc = "Location 2."]
        Loc2 = 0x02,
        #[doc = "Location 3."]
        Loc3 = 0x03,
    }
    impl Swlocation {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Swlocation {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Swlocation {
        #[inline(always)]
        fn from(val: u8) -> Swlocation {
            Swlocation::from_bits(val)
        }
    }
    impl From<Swlocation> for u8 {
        #[inline(always)]
        fn from(val: Swlocation) -> u8 {
            Swlocation::to_bits(val)
        }
    }
}
