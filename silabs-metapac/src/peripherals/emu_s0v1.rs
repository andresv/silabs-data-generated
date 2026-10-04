#[doc = "EMU peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Emu {
    ptr: *mut u8,
}
unsafe impl Send for Emu {}
unsafe impl Sync for Emu {}
impl Emu {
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
    #[doc = "Memory Control Register."]
    #[inline(always)]
    pub const fn memctrl(self) -> crate::common::Reg<regs::Memctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Configuration Lock Register."]
    #[inline(always)]
    pub const fn lock(self) -> crate::common::Reg<regs::Lock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Auxiliary Control Register."]
    #[inline(always)]
    pub const fn auxctrl(self) -> crate::common::Reg<regs::Auxctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Energy mode 4 configuration register."]
    #[inline(always)]
    pub const fn em4conf(self) -> crate::common::Reg<regs::Em4conf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Backup Power configuration register."]
    #[inline(always)]
    pub const fn buctrl(self) -> crate::common::Reg<regs::Buctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Power connection configuration register."]
    #[inline(always)]
    pub const fn pwrconf(self) -> crate::common::Reg<regs::Pwrconf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Backup mode inactive configuration register."]
    #[inline(always)]
    pub const fn buinact(self) -> crate::common::Reg<regs::Buinact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Backup mode active configuration register."]
    #[inline(always)]
    pub const fn buact(self) -> crate::common::Reg<regs::Buact, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Status register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::If, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "BU_VIN Backup BOD calibration."]
    #[inline(always)]
    pub const fn bubodbuvincal(self) -> crate::common::Reg<regs::Bubodbuvincal, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Unregulated power Backup BOD calibration."]
    #[inline(always)]
    pub const fn bubodunregcal(self) -> crate::common::Reg<regs::Bubodunregcal, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
}
pub mod regs {
    #[doc = "Auxiliary Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Auxctrl(pub u32);
    impl Auxctrl {
        #[doc = "Hard Reset Cause Clear."]
        #[must_use]
        #[inline(always)]
        pub const fn hrcclr(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Hard Reset Cause Clear."]
        #[inline(always)]
        pub const fn set_hrcclr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Reduce LFXO Start-up Boost Current."]
        #[must_use]
        #[inline(always)]
        pub const fn redlfxoboost(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Reduce LFXO Start-up Boost Current."]
        #[inline(always)]
        pub const fn set_redlfxoboost(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Auxctrl {
        #[inline(always)]
        fn default() -> Auxctrl {
            Auxctrl(0)
        }
    }
    impl core::fmt::Debug for Auxctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Auxctrl")
                .field("hrcclr", &self.hrcclr())
                .field("redlfxoboost", &self.redlfxoboost())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Auxctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Auxctrl {{ hrcclr: {=bool:?}, redlfxoboost: {=bool:?} }}",
                self.hrcclr(),
                self.redlfxoboost()
            )
        }
    }
    #[doc = "Backup mode active configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buact(pub u32);
    impl Buact {
        #[must_use]
        #[inline(always)]
        pub const fn buexthres(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[inline(always)]
        pub const fn set_buexthres(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn buexrange(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x03;
            val as u8
        }
        #[inline(always)]
        pub const fn set_buexrange(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val as u32) & 0x03) << 3usize);
        }
        #[doc = "Power connection configuration when in Backup mode."]
        #[must_use]
        #[inline(always)]
        pub const fn pwrcon(&self) -> super::vals::BuactPwrcon {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::BuactPwrcon::from_bits(val as u8)
        }
        #[doc = "Power connection configuration when in Backup mode."]
        #[inline(always)]
        pub const fn set_pwrcon(&mut self, val: super::vals::BuactPwrcon) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
    }
    impl Default for Buact {
        #[inline(always)]
        fn default() -> Buact {
            Buact(0)
        }
    }
    impl core::fmt::Debug for Buact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buact")
                .field("buexthres", &self.buexthres())
                .field("buexrange", &self.buexrange())
                .field("pwrcon", &self.pwrcon())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Buact {{ buexthres: {=u8:?}, buexrange: {=u8:?}, pwrcon: {:?} }}",
                self.buexthres(),
                self.buexrange(),
                self.pwrcon()
            )
        }
    }
    #[doc = "BU_VIN Backup BOD calibration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bubodbuvincal(pub u32);
    impl Bubodbuvincal {
        #[must_use]
        #[inline(always)]
        pub const fn thres(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[inline(always)]
        pub const fn set_thres(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn range(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x03;
            val as u8
        }
        #[inline(always)]
        pub const fn set_range(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val as u32) & 0x03) << 3usize);
        }
    }
    impl Default for Bubodbuvincal {
        #[inline(always)]
        fn default() -> Bubodbuvincal {
            Bubodbuvincal(0)
        }
    }
    impl core::fmt::Debug for Bubodbuvincal {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bubodbuvincal")
                .field("thres", &self.thres())
                .field("range", &self.range())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bubodbuvincal {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bubodbuvincal {{ thres: {=u8:?}, range: {=u8:?} }}",
                self.thres(),
                self.range()
            )
        }
    }
    #[doc = "Unregulated power Backup BOD calibration."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bubodunregcal(pub u32);
    impl Bubodunregcal {
        #[must_use]
        #[inline(always)]
        pub const fn thres(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[inline(always)]
        pub const fn set_thres(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn range(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x03;
            val as u8
        }
        #[inline(always)]
        pub const fn set_range(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val as u32) & 0x03) << 3usize);
        }
    }
    impl Default for Bubodunregcal {
        #[inline(always)]
        fn default() -> Bubodunregcal {
            Bubodunregcal(0)
        }
    }
    impl core::fmt::Debug for Bubodunregcal {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bubodunregcal")
                .field("thres", &self.thres())
                .field("range", &self.range())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bubodunregcal {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bubodunregcal {{ thres: {=u8:?}, range: {=u8:?} }}",
                self.thres(),
                self.range()
            )
        }
    }
    #[doc = "Backup Power configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buctrl(pub u32);
    impl Buctrl {
        #[doc = "Enable backup mode."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable backup mode."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Enable backup mode status export."]
        #[must_use]
        #[inline(always)]
        pub const fn staten(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Enable backup mode status export."]
        #[inline(always)]
        pub const fn set_staten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Enable BOD calibration mode."]
        #[must_use]
        #[inline(always)]
        pub const fn bodcal(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Enable BOD calibration mode."]
        #[inline(always)]
        pub const fn set_bodcal(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enable brown out detection on BU_VIN when in backup mode."]
        #[must_use]
        #[inline(always)]
        pub const fn bumodeboden(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Enable brown out detection on BU_VIN when in backup mode."]
        #[inline(always)]
        pub const fn set_bumodeboden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Voltage probe select."]
        #[must_use]
        #[inline(always)]
        pub const fn probe(&self) -> super::vals::Probe {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::Probe::from_bits(val as u8)
        }
        #[doc = "Voltage probe select."]
        #[inline(always)]
        pub const fn set_probe(&mut self, val: super::vals::Probe) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
    }
    impl Default for Buctrl {
        #[inline(always)]
        fn default() -> Buctrl {
            Buctrl(0)
        }
    }
    impl core::fmt::Debug for Buctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buctrl")
                .field("en", &self.en())
                .field("staten", &self.staten())
                .field("bodcal", &self.bodcal())
                .field("bumodeboden", &self.bumodeboden())
                .field("probe", &self.probe())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Buctrl {{ en: {=bool:?}, staten: {=bool:?}, bodcal: {=bool:?}, bumodeboden: {=bool:?}, probe: {:?} }}",
                self.en(),
                self.staten(),
                self.bodcal(),
                self.bumodeboden(),
                self.probe()
            )
        }
    }
    #[doc = "Backup mode inactive configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buinact(pub u32);
    impl Buinact {
        #[must_use]
        #[inline(always)]
        pub const fn buenthres(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[inline(always)]
        pub const fn set_buenthres(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[must_use]
        #[inline(always)]
        pub const fn buenrange(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x03;
            val as u8
        }
        #[inline(always)]
        pub const fn set_buenrange(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val as u32) & 0x03) << 3usize);
        }
        #[doc = "Power connection configuration when not in Backup mode."]
        #[must_use]
        #[inline(always)]
        pub const fn pwrcon(&self) -> super::vals::BuinactPwrcon {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::BuinactPwrcon::from_bits(val as u8)
        }
        #[doc = "Power connection configuration when not in Backup mode."]
        #[inline(always)]
        pub const fn set_pwrcon(&mut self, val: super::vals::BuinactPwrcon) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
    }
    impl Default for Buinact {
        #[inline(always)]
        fn default() -> Buinact {
            Buinact(0)
        }
    }
    impl core::fmt::Debug for Buinact {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Buinact")
                .field("buenthres", &self.buenthres())
                .field("buenrange", &self.buenrange())
                .field("pwrcon", &self.pwrcon())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Buinact {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Buinact {{ buenthres: {=u8:?}, buenrange: {=u8:?}, pwrcon: {:?} }}",
                self.buenthres(),
                self.buenrange(),
                self.pwrcon()
            )
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "Energy Mode Voltage Regulator Control."]
        #[must_use]
        #[inline(always)]
        pub const fn emvreg(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Energy Mode Voltage Regulator Control."]
        #[inline(always)]
        pub const fn set_emvreg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Energy Mode 2 Block."]
        #[must_use]
        #[inline(always)]
        pub const fn em2block(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Energy Mode 2 Block."]
        #[inline(always)]
        pub const fn set_em2block(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Energy Mode 4 Control."]
        #[must_use]
        #[inline(always)]
        pub const fn em4ctrl(&self) -> u8 {
            let val = (self.0 >> 2usize) & 0x03;
            val as u8
        }
        #[doc = "Energy Mode 4 Control."]
        #[inline(always)]
        pub const fn set_em4ctrl(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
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
                .field("emvreg", &self.emvreg())
                .field("em2block", &self.em2block())
                .field("em4ctrl", &self.em4ctrl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ emvreg: {=bool:?}, em2block: {=bool:?}, em4ctrl: {=u8:?} }}",
                self.emvreg(),
                self.em2block(),
                self.em4ctrl()
            )
        }
    }
    #[doc = "Energy mode 4 configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Em4conf(pub u32);
    impl Em4conf {
        #[doc = "EM4 voltage regulator enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vregen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "EM4 voltage regulator enable."]
        #[inline(always)]
        pub const fn set_vregen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Backup RTC EM4 wakeup enable."]
        #[must_use]
        #[inline(always)]
        pub const fn burtcwu(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Backup RTC EM4 wakeup enable."]
        #[inline(always)]
        pub const fn set_burtcwu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Select EM4 duty oscillator."]
        #[must_use]
        #[inline(always)]
        pub const fn osc(&self) -> super::vals::Osc {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Osc::from_bits(val as u8)
        }
        #[doc = "Select EM4 duty oscillator."]
        #[inline(always)]
        pub const fn set_osc(&mut self, val: super::vals::Osc) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Disable reset from Backup BOD in EM4."]
        #[must_use]
        #[inline(always)]
        pub const fn bubodrstdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Disable reset from Backup BOD in EM4."]
        #[inline(always)]
        pub const fn set_bubodrstdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "EM4 configuration lock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lockconf(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "EM4 configuration lock enable."]
        #[inline(always)]
        pub const fn set_lockconf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Em4conf {
        #[inline(always)]
        fn default() -> Em4conf {
            Em4conf(0)
        }
    }
    impl core::fmt::Debug for Em4conf {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Em4conf")
                .field("vregen", &self.vregen())
                .field("burtcwu", &self.burtcwu())
                .field("osc", &self.osc())
                .field("bubodrstdis", &self.bubodrstdis())
                .field("lockconf", &self.lockconf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Em4conf {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Em4conf {{ vregen: {=bool:?}, burtcwu: {=bool:?}, osc: {:?}, bubodrstdis: {=bool:?}, lockconf: {=bool:?} }}",
                self.vregen(),
                self.burtcwu(),
                self.osc(),
                self.bubodrstdis(),
                self.lockconf()
            )
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "Backup functionality ready Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn burdy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Backup functionality ready Interrupt Enable."]
        #[inline(always)]
        pub const fn set_burdy(&mut self, val: bool) {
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
            f.debug_struct("Ien").field("burdy", &self.burdy()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ien {{ burdy: {=bool:?} }}", self.burdy())
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "Backup functionality ready Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn burdy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Backup functionality ready Interrupt Flag."]
        #[inline(always)]
        pub const fn set_burdy(&mut self, val: bool) {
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
            f.debug_struct("If").field("burdy", &self.burdy()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "If {{ burdy: {=bool:?} }}", self.burdy())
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
    #[doc = "Memory Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Memctrl(pub u32);
    impl Memctrl {
        #[doc = "RAM block power-down."]
        #[must_use]
        #[inline(always)]
        pub const fn powerdown(&self) -> super::vals::Powerdown {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Powerdown::from_bits(val as u8)
        }
        #[doc = "RAM block power-down."]
        #[inline(always)]
        pub const fn set_powerdown(&mut self, val: super::vals::Powerdown) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
    }
    impl Default for Memctrl {
        #[inline(always)]
        fn default() -> Memctrl {
            Memctrl(0)
        }
    }
    impl core::fmt::Debug for Memctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Memctrl").field("powerdown", &self.powerdown()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Memctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Memctrl {{ powerdown: {:?} }}", self.powerdown())
        }
    }
    #[doc = "Power connection configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pwrconf(pub u32);
    impl Pwrconf {
        #[doc = "BU_VOUT weak enable."]
        #[must_use]
        #[inline(always)]
        pub const fn voutweak(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "BU_VOUT weak enable."]
        #[inline(always)]
        pub const fn set_voutweak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "BU_VOUT medium enable."]
        #[must_use]
        #[inline(always)]
        pub const fn voutmed(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "BU_VOUT medium enable."]
        #[inline(always)]
        pub const fn set_voutmed(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "BU_VOUT strong enable."]
        #[must_use]
        #[inline(always)]
        pub const fn voutstrong(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "BU_VOUT strong enable."]
        #[inline(always)]
        pub const fn set_voutstrong(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Power domain resistor select."]
        #[must_use]
        #[inline(always)]
        pub const fn pwrres(&self) -> super::vals::Pwrres {
            let val = (self.0 >> 3usize) & 0x03;
            super::vals::Pwrres::from_bits(val as u8)
        }
        #[doc = "Power domain resistor select."]
        #[inline(always)]
        pub const fn set_pwrres(&mut self, val: super::vals::Pwrres) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
        }
    }
    impl Default for Pwrconf {
        #[inline(always)]
        fn default() -> Pwrconf {
            Pwrconf(0)
        }
    }
    impl core::fmt::Debug for Pwrconf {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pwrconf")
                .field("voutweak", &self.voutweak())
                .field("voutmed", &self.voutmed())
                .field("voutstrong", &self.voutstrong())
                .field("pwrres", &self.pwrres())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pwrconf {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pwrconf {{ voutweak: {=bool:?}, voutmed: {=bool:?}, voutstrong: {=bool:?}, pwrres: {:?} }}",
                self.voutweak(),
                self.voutmed(),
                self.voutstrong(),
                self.pwrres()
            )
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "BU_VIN Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn buvinpen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "BU_VIN Pin Enable."]
        #[inline(always)]
        pub const fn set_buvinpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            f.debug_struct("Route").field("buvinpen", &self.buvinpen()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Route {{ buvinpen: {=bool:?} }}", self.buvinpen())
        }
    }
    #[doc = "Status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Backup mode ready."]
        #[must_use]
        #[inline(always)]
        pub const fn burdy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Backup mode ready."]
        #[inline(always)]
        pub const fn set_burdy(&mut self, val: bool) {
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
            f.debug_struct("Status").field("burdy", &self.burdy()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Status {{ burdy: {=bool:?} }}", self.burdy())
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BuactPwrcon {
        #[doc = "No connection."]
        None = 0x0,
        #[doc = "Main power and backup power are connected through a diode, allowing current to flow from backup power source to main power source, but not the other way."]
        Bumain = 0x01,
        #[doc = "Main power and backup power are connected through a diode, allowing current to flow from main power source to backup power source, but not the other way."]
        Mainbu = 0x02,
        #[doc = "Main power and backup power are connected without diode."]
        Nodiode = 0x03,
    }
    impl BuactPwrcon {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BuactPwrcon {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BuactPwrcon {
        #[inline(always)]
        fn from(val: u8) -> BuactPwrcon {
            BuactPwrcon::from_bits(val)
        }
    }
    impl From<BuactPwrcon> for u8 {
        #[inline(always)]
        fn from(val: BuactPwrcon) -> u8 {
            BuactPwrcon::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BuinactPwrcon {
        #[doc = "No connection."]
        None = 0x0,
        #[doc = "Main power and backup power are connected through a diode, allowing current to flow from backup power source to main power source, but not the other way."]
        Bumain = 0x01,
        #[doc = "Main power and backup power are connected through a diode, allowing current to flow from main power source to backup power source, but not the other way."]
        Mainbu = 0x02,
        #[doc = "Main power and backup power are connected without diode."]
        Nodiode = 0x03,
    }
    impl BuinactPwrcon {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BuinactPwrcon {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BuinactPwrcon {
        #[inline(always)]
        fn from(val: u8) -> BuinactPwrcon {
            BuinactPwrcon::from_bits(val)
        }
    }
    impl From<BuinactPwrcon> for u8 {
        #[inline(always)]
        fn from(val: BuinactPwrcon) -> u8 {
            BuinactPwrcon::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Lockkey(u16);
    impl Lockkey {
        pub const Unlocked: Self = Self(0x0);
        pub const Locked: Self = Self(0x01);
        #[doc = "Write this key to unlock the registers. Any other value locks them."]
        pub const Unlock: Self = Self(0xade8);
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
                0xade8 => f.write_str("Unlock"),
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
                0xade8 => defmt::write!(f, "Unlock"),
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
    pub enum Osc {
        #[doc = "ULFRCO is available."]
        Ulfrco = 0x0,
        #[doc = "LFRCO is available. Can only be set if LFRCO is running before EM4/backup entry."]
        Lfrco = 0x01,
        #[doc = "LFXO is available. Can only be set if LFXO is available before EM4/backup entry."]
        Lfxo = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Osc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Osc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Osc {
        #[inline(always)]
        fn from(val: u8) -> Osc {
            Osc::from_bits(val)
        }
    }
    impl From<Osc> for u8 {
        #[inline(always)]
        fn from(val: Osc) -> u8 {
            Osc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Powerdown {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "Power down RAM block 3 (address range 0x20018000-0x2001FFFF)."]
        Blk3 = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Power down RAM blocks 2-3 (address range 0x20010000-0x2001FFFF)."]
        Blk23 = 0x06,
        #[doc = "Power down RAM blocks 1-3 (address range 0x20008000-0x2001FFFF)."]
        Blk123 = 0x07,
    }
    impl Powerdown {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Powerdown {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Powerdown {
        #[inline(always)]
        fn from(val: u8) -> Powerdown {
            Powerdown::from_bits(val)
        }
    }
    impl From<Powerdown> for u8 {
        #[inline(always)]
        fn from(val: Powerdown) -> u8 {
            Powerdown::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Probe {
        #[doc = "Disable voltage probe."]
        Disable = 0x0,
        #[doc = "Connect probe to VDD_DREG."]
        Vdddreg = 0x01,
        #[doc = "Connect probe to BU_IN."]
        Buin = 0x02,
        #[doc = "Connect probe to BU_OUT."]
        Buout = 0x03,
    }
    impl Probe {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Probe {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Probe {
        #[inline(always)]
        fn from(val: u8) -> Probe {
            Probe::from_bits(val)
        }
    }
    impl From<Probe> for u8 {
        #[inline(always)]
        fn from(val: Probe) -> u8 {
            Probe::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pwrres {
        #[doc = "Main power and backup power connected with RES0 series resistance."]
        Res0 = 0x0,
        #[doc = "Main power and backup power connected with RES1 series resistance."]
        Res1 = 0x01,
        #[doc = "Main power and backup power connected with RES2 series resistance."]
        Res2 = 0x02,
        #[doc = "Main power and backup power connected with RES3 series resistance."]
        Res3 = 0x03,
    }
    impl Pwrres {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pwrres {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pwrres {
        #[inline(always)]
        fn from(val: u8) -> Pwrres {
            Pwrres::from_bits(val)
        }
    }
    impl From<Pwrres> for u8 {
        #[inline(always)]
        fn from(val: Pwrres) -> u8 {
            Pwrres::to_bits(val)
        }
    }
}
