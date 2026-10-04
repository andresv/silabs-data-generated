#[doc = "RMU peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rmu {
    ptr: *mut u8,
}
unsafe impl Send for Rmu {}
unsafe impl Sync for Rmu {}
impl Rmu {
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
    #[doc = "Reset Cause Register."]
    #[inline(always)]
    pub const fn rstcause(self) -> crate::common::Reg<regs::Rstcause, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
}
pub mod regs {
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Reset Cause Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn rcclr(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Reset Cause Clear."]
        #[inline(always)]
        pub const fn set_rcclr(&mut self, val: bool) {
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
            f.debug_struct("Cmd").field("rcclr", &self.rcclr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cmd {{ rcclr: {=bool:?} }}", self.rcclr())
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Lockup Reset Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn lockuprdis(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Lockup Reset Disable."]
        #[inline(always)]
        pub const fn set_lockuprdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Backup domain reset enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bursten(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Backup domain reset enable."]
        #[inline(always)]
        pub const fn set_bursten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("lockuprdis", &self.lockuprdis())
                .field("bursten", &self.bursten())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ lockuprdis: {=bool:?}, bursten: {=bool:?} }}",
                self.lockuprdis(),
                self.bursten()
            )
        }
    }
    #[doc = "Reset Cause Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rstcause(pub u32);
    impl Rstcause {
        #[doc = "Power On Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn porst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Power On Reset."]
        #[inline(always)]
        pub const fn set_porst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Brown Out Detector Unregulated Domain Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn bodunregrst(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Brown Out Detector Unregulated Domain Reset."]
        #[inline(always)]
        pub const fn set_bodunregrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Brown Out Detector Regulated Domain Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn bodregrst(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Brown Out Detector Regulated Domain Reset."]
        #[inline(always)]
        pub const fn set_bodregrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "External Pin Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn extrst(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "External Pin Reset."]
        #[inline(always)]
        pub const fn set_extrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Watchdog Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn wdogrst(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Watchdog Reset."]
        #[inline(always)]
        pub const fn set_wdogrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "LOCKUP Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn lockuprst(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "LOCKUP Reset."]
        #[inline(always)]
        pub const fn set_lockuprst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "System Request Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn sysreqrst(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "System Request Reset."]
        #[inline(always)]
        pub const fn set_sysreqrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "EM4 Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn em4rst(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "EM4 Reset."]
        #[inline(always)]
        pub const fn set_em4rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "EM4 Wake-up Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn em4wurst(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "EM4 Wake-up Reset."]
        #[inline(always)]
        pub const fn set_em4wurst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "AVDD0 Bod Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn bodavdd0(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "AVDD0 Bod Reset."]
        #[inline(always)]
        pub const fn set_bodavdd0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "AVDD1 Bod Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn bodavdd1(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "AVDD1 Bod Reset."]
        #[inline(always)]
        pub const fn set_bodavdd1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Backup Brown Out Detector, VDD_DREG."]
        #[must_use]
        #[inline(always)]
        pub const fn bubodvdddreg(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Backup Brown Out Detector, VDD_DREG."]
        #[inline(always)]
        pub const fn set_bubodvdddreg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Backup Brown Out Detector, BU_VIN."]
        #[must_use]
        #[inline(always)]
        pub const fn bubodbuvin(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Backup Brown Out Detector, BU_VIN."]
        #[inline(always)]
        pub const fn set_bubodbuvin(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Backup Brown Out Detector Unregulated Domain."]
        #[must_use]
        #[inline(always)]
        pub const fn bubodunreg(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Backup Brown Out Detector Unregulated Domain."]
        #[inline(always)]
        pub const fn set_bubodunreg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Backup Brown Out Detector Regulated Domain."]
        #[must_use]
        #[inline(always)]
        pub const fn bubodreg(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Backup Brown Out Detector Regulated Domain."]
        #[inline(always)]
        pub const fn set_bubodreg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Backup mode reset."]
        #[must_use]
        #[inline(always)]
        pub const fn bumoderst(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Backup mode reset."]
        #[inline(always)]
        pub const fn set_bumoderst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Rstcause {
        #[inline(always)]
        fn default() -> Rstcause {
            Rstcause(0)
        }
    }
    impl core::fmt::Debug for Rstcause {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rstcause")
                .field("porst", &self.porst())
                .field("bodunregrst", &self.bodunregrst())
                .field("bodregrst", &self.bodregrst())
                .field("extrst", &self.extrst())
                .field("wdogrst", &self.wdogrst())
                .field("lockuprst", &self.lockuprst())
                .field("sysreqrst", &self.sysreqrst())
                .field("em4rst", &self.em4rst())
                .field("em4wurst", &self.em4wurst())
                .field("bodavdd0", &self.bodavdd0())
                .field("bodavdd1", &self.bodavdd1())
                .field("bubodvdddreg", &self.bubodvdddreg())
                .field("bubodbuvin", &self.bubodbuvin())
                .field("bubodunreg", &self.bubodunreg())
                .field("bubodreg", &self.bubodreg())
                .field("bumoderst", &self.bumoderst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rstcause {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rstcause {{ porst: {=bool:?}, bodunregrst: {=bool:?}, bodregrst: {=bool:?}, extrst: {=bool:?}, wdogrst: {=bool:?}, lockuprst: {=bool:?}, sysreqrst: {=bool:?}, em4rst: {=bool:?}, em4wurst: {=bool:?}, bodavdd0: {=bool:?}, bodavdd1: {=bool:?}, bubodvdddreg: {=bool:?}, bubodbuvin: {=bool:?}, bubodunreg: {=bool:?}, bubodreg: {=bool:?}, bumoderst: {=bool:?} }}",
                self.porst(),
                self.bodunregrst(),
                self.bodregrst(),
                self.extrst(),
                self.wdogrst(),
                self.lockuprst(),
                self.sysreqrst(),
                self.em4rst(),
                self.em4wurst(),
                self.bodavdd0(),
                self.bodavdd1(),
                self.bubodvdddreg(),
                self.bubodbuvin(),
                self.bubodunreg(),
                self.bubodreg(),
                self.bumoderst()
            )
        }
    }
}
