#[doc = "USART peripheral."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usart {
    ptr: *mut u8,
}
unsafe impl Send for Usart {}
unsafe impl Sync for Usart {}
impl Usart {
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
    #[doc = "USART Frame Format Register."]
    #[inline(always)]
    pub const fn frame(self) -> crate::common::Reg<regs::Frame, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "USART Trigger Control register."]
    #[inline(always)]
    pub const fn trigctrl(self) -> crate::common::Reg<regs::Trigctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "USART Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Clock Control Register."]
    #[inline(always)]
    pub const fn clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "RX Buffer Data Extended Register."]
    #[inline(always)]
    pub const fn rxdatax(self) -> crate::common::Reg<regs::Rxdatax, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "RX Buffer Data Register."]
    #[inline(always)]
    pub const fn rxdata(self) -> crate::common::Reg<regs::Rxdata, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "RX Buffer Double Data Extended Register."]
    #[inline(always)]
    pub const fn rxdoublex(self) -> crate::common::Reg<regs::Rxdoublex, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "RX FIFO Double Data Register."]
    #[inline(always)]
    pub const fn rxdouble(self) -> crate::common::Reg<regs::Rxdouble, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "RX Buffer Data Extended Peek Register."]
    #[inline(always)]
    pub const fn rxdataxp(self) -> crate::common::Reg<regs::Rxdataxp, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "RX Buffer Double Data Extended Peek Register."]
    #[inline(always)]
    pub const fn rxdoublexp(self) -> crate::common::Reg<regs::Rxdoublexp, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "TX Buffer Data Extended Register."]
    #[inline(always)]
    pub const fn txdatax(self) -> crate::common::Reg<regs::Txdatax, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "TX Buffer Data Register."]
    #[inline(always)]
    pub const fn txdata(self) -> crate::common::Reg<regs::Txdata, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "TX Buffer Double Data Extended Register."]
    #[inline(always)]
    pub const fn txdoublex(self) -> crate::common::Reg<regs::Txdoublex, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "TX Buffer Double Data Register."]
    #[inline(always)]
    pub const fn txdouble(self) -> crate::common::Reg<regs::Txdouble, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register (IFS in the reference manual)."]
    #[inline(always)]
    pub const fn if_set(self) -> crate::common::Reg<regs::Ifs, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register (IFC in the reference manual)."]
    #[inline(always)]
    pub const fn if_clr(self) -> crate::common::Reg<regs::Ifc, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "IrDA Control Register."]
    #[inline(always)]
    pub const fn irctrl(self) -> crate::common::Reg<regs::Irctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "USART Input Register."]
    #[inline(always)]
    pub const fn input(self) -> crate::common::Reg<regs::Input, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "I2S Control Register."]
    #[inline(always)]
    pub const fn i2sctrl(self) -> crate::common::Reg<regs::I2sctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
}
pub mod regs {
    #[doc = "Clock Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clkdiv(pub u32);
    impl Clkdiv {
        #[doc = "Fractional Clock Divider."]
        #[must_use]
        #[inline(always)]
        pub const fn div(&self) -> u16 {
            let val = (self.0 >> 6usize) & 0x7fff;
            val as u16
        }
        #[doc = "Fractional Clock Divider."]
        #[inline(always)]
        pub const fn set_div(&mut self, val: u16) {
            self.0 = (self.0 & !(0x7fff << 6usize)) | (((val as u32) & 0x7fff) << 6usize);
        }
    }
    impl Default for Clkdiv {
        #[inline(always)]
        fn default() -> Clkdiv {
            Clkdiv(0)
        }
    }
    impl core::fmt::Debug for Clkdiv {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clkdiv").field("div", &self.div()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clkdiv {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Clkdiv {{ div: {=u16:?} }}", self.div())
        }
    }
    #[doc = "Command Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmd(pub u32);
    impl Cmd {
        #[doc = "Receiver Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Enable."]
        #[inline(always)]
        pub const fn set_rxen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Receiver Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdis(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Disable."]
        #[inline(always)]
        pub const fn set_rxdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Transmitter Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Enable."]
        #[inline(always)]
        pub const fn set_txen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Transmitter Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn txdis(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Disable."]
        #[inline(always)]
        pub const fn set_txdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Master Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn masteren(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Master Enable."]
        #[inline(always)]
        pub const fn set_masteren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Master Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn masterdis(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Master Disable."]
        #[inline(always)]
        pub const fn set_masterdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Receiver Block Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxblocken(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Block Enable."]
        #[inline(always)]
        pub const fn set_rxblocken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Receiver Block Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxblockdis(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Block Disable."]
        #[inline(always)]
        pub const fn set_rxblockdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Transmitter Tristate Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txtrien(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Tristate Enable."]
        #[inline(always)]
        pub const fn set_txtrien(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Transmitter Tristate Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn txtridis(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Tristate Disable."]
        #[inline(always)]
        pub const fn set_txtridis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Clear TX."]
        #[must_use]
        #[inline(always)]
        pub const fn cleartx(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Clear TX."]
        #[inline(always)]
        pub const fn set_cleartx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Clear RX."]
        #[must_use]
        #[inline(always)]
        pub const fn clearrx(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Clear RX."]
        #[inline(always)]
        pub const fn set_clearrx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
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
                .field("rxen", &self.rxen())
                .field("rxdis", &self.rxdis())
                .field("txen", &self.txen())
                .field("txdis", &self.txdis())
                .field("masteren", &self.masteren())
                .field("masterdis", &self.masterdis())
                .field("rxblocken", &self.rxblocken())
                .field("rxblockdis", &self.rxblockdis())
                .field("txtrien", &self.txtrien())
                .field("txtridis", &self.txtridis())
                .field("cleartx", &self.cleartx())
                .field("clearrx", &self.clearrx())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmd {{ rxen: {=bool:?}, rxdis: {=bool:?}, txen: {=bool:?}, txdis: {=bool:?}, masteren: {=bool:?}, masterdis: {=bool:?}, rxblocken: {=bool:?}, rxblockdis: {=bool:?}, txtrien: {=bool:?}, txtridis: {=bool:?}, cleartx: {=bool:?}, clearrx: {=bool:?} }}",
                self.rxen(),
                self.rxdis(),
                self.txen(),
                self.txdis(),
                self.masteren(),
                self.masterdis(),
                self.rxblocken(),
                self.rxblockdis(),
                self.txtrien(),
                self.txtridis(),
                self.cleartx(),
                self.clearrx()
            )
        }
    }
    #[doc = "Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl(pub u32);
    impl Ctrl {
        #[doc = "USART Synchronous Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sync(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "USART Synchronous Mode."]
        #[inline(always)]
        pub const fn set_sync(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Loopback Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn loopbk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Loopback Enable."]
        #[inline(always)]
        pub const fn set_loopbk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Collision Check Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ccen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Collision Check Enable."]
        #[inline(always)]
        pub const fn set_ccen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Multi-Processor Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mpm(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-Processor Mode."]
        #[inline(always)]
        pub const fn set_mpm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Multi-Processor Address-Bit."]
        #[must_use]
        #[inline(always)]
        pub const fn mpab(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-Processor Address-Bit."]
        #[inline(always)]
        pub const fn set_mpab(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Oversampling."]
        #[must_use]
        #[inline(always)]
        pub const fn ovs(&self) -> super::vals::Ovs {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::Ovs::from_bits(val as u8)
        }
        #[doc = "Oversampling."]
        #[inline(always)]
        pub const fn set_ovs(&mut self, val: super::vals::Ovs) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
        #[doc = "Clock Polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn clkpol(&self) -> super::vals::Clkpol {
            let val = (self.0 >> 8usize) & 0x01;
            super::vals::Clkpol::from_bits(val as u8)
        }
        #[doc = "Clock Polarity."]
        #[inline(always)]
        pub const fn set_clkpol(&mut self, val: super::vals::Clkpol) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
        }
        #[doc = "Clock Edge For Setup/Sample."]
        #[must_use]
        #[inline(always)]
        pub const fn clkpha(&self) -> super::vals::Clkpha {
            let val = (self.0 >> 9usize) & 0x01;
            super::vals::Clkpha::from_bits(val as u8)
        }
        #[doc = "Clock Edge For Setup/Sample."]
        #[inline(always)]
        pub const fn set_clkpha(&mut self, val: super::vals::Clkpha) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
        }
        #[doc = "Most Significant Bit First."]
        #[must_use]
        #[inline(always)]
        pub const fn msbf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Most Significant Bit First."]
        #[inline(always)]
        pub const fn set_msbf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Action On Slave-Select In Master Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn csma(&self) -> super::vals::Csma {
            let val = (self.0 >> 11usize) & 0x01;
            super::vals::Csma::from_bits(val as u8)
        }
        #[doc = "Action On Slave-Select In Master Mode."]
        #[inline(always)]
        pub const fn set_csma(&mut self, val: super::vals::Csma) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
        }
        #[doc = "TX Buffer Interrupt Level."]
        #[must_use]
        #[inline(always)]
        pub const fn txbil(&self) -> super::vals::Txbil {
            let val = (self.0 >> 12usize) & 0x01;
            super::vals::Txbil::from_bits(val as u8)
        }
        #[doc = "TX Buffer Interrupt Level."]
        #[inline(always)]
        pub const fn set_txbil(&mut self, val: super::vals::Txbil) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val.to_bits() as u32) & 0x01) << 12usize);
        }
        #[doc = "Receiver Input Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn rxinv(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Input Invert."]
        #[inline(always)]
        pub const fn set_rxinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Transmitter output Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn txinv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter output Invert."]
        #[inline(always)]
        pub const fn set_txinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Chip Select Invert."]
        #[must_use]
        #[inline(always)]
        pub const fn csinv(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Chip Select Invert."]
        #[inline(always)]
        pub const fn set_csinv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Automatic Chip Select."]
        #[must_use]
        #[inline(always)]
        pub const fn autocs(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Automatic Chip Select."]
        #[inline(always)]
        pub const fn set_autocs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Automatic TX Tristate."]
        #[must_use]
        #[inline(always)]
        pub const fn autotri(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Automatic TX Tristate."]
        #[inline(always)]
        pub const fn set_autotri(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "SmartCard Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn scmode(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "SmartCard Mode."]
        #[inline(always)]
        pub const fn set_scmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "SmartCard Retransmit."]
        #[must_use]
        #[inline(always)]
        pub const fn scretrans(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "SmartCard Retransmit."]
        #[inline(always)]
        pub const fn set_scretrans(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Skip Parity Error Frames."]
        #[must_use]
        #[inline(always)]
        pub const fn skipperrf(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Skip Parity Error Frames."]
        #[inline(always)]
        pub const fn set_skipperrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Bit 8 Default Value."]
        #[must_use]
        #[inline(always)]
        pub const fn bit8dv(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Bit 8 Default Value."]
        #[inline(always)]
        pub const fn set_bit8dv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Halt DMA On Error."]
        #[must_use]
        #[inline(always)]
        pub const fn errsdma(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Halt DMA On Error."]
        #[inline(always)]
        pub const fn set_errsdma(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Disable RX On Error."]
        #[must_use]
        #[inline(always)]
        pub const fn errsrx(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Disable RX On Error."]
        #[inline(always)]
        pub const fn set_errsrx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Disable TX On Error."]
        #[must_use]
        #[inline(always)]
        pub const fn errstx(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Disable TX On Error."]
        #[inline(always)]
        pub const fn set_errstx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "TX Delay Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn txdelay(&self) -> super::vals::Txdelay {
            let val = (self.0 >> 26usize) & 0x03;
            super::vals::Txdelay::from_bits(val as u8)
        }
        #[doc = "TX Delay Transmission."]
        #[inline(always)]
        pub const fn set_txdelay(&mut self, val: super::vals::Txdelay) {
            self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
        }
        #[doc = "Byteswap In Double Accesses."]
        #[must_use]
        #[inline(always)]
        pub const fn byteswap(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Byteswap In Double Accesses."]
        #[inline(always)]
        pub const fn set_byteswap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Always Transmit When RX Not Full."]
        #[must_use]
        #[inline(always)]
        pub const fn autotx(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Always Transmit When RX Not Full."]
        #[inline(always)]
        pub const fn set_autotx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Majority Vote Disable."]
        #[must_use]
        #[inline(always)]
        pub const fn mvdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Majority Vote Disable."]
        #[inline(always)]
        pub const fn set_mvdis(&mut self, val: bool) {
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
                .field("sync", &self.sync())
                .field("loopbk", &self.loopbk())
                .field("ccen", &self.ccen())
                .field("mpm", &self.mpm())
                .field("mpab", &self.mpab())
                .field("ovs", &self.ovs())
                .field("clkpol", &self.clkpol())
                .field("clkpha", &self.clkpha())
                .field("msbf", &self.msbf())
                .field("csma", &self.csma())
                .field("txbil", &self.txbil())
                .field("rxinv", &self.rxinv())
                .field("txinv", &self.txinv())
                .field("csinv", &self.csinv())
                .field("autocs", &self.autocs())
                .field("autotri", &self.autotri())
                .field("scmode", &self.scmode())
                .field("scretrans", &self.scretrans())
                .field("skipperrf", &self.skipperrf())
                .field("bit8dv", &self.bit8dv())
                .field("errsdma", &self.errsdma())
                .field("errsrx", &self.errsrx())
                .field("errstx", &self.errstx())
                .field("txdelay", &self.txdelay())
                .field("byteswap", &self.byteswap())
                .field("autotx", &self.autotx())
                .field("mvdis", &self.mvdis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ctrl {{ sync: {=bool:?}, loopbk: {=bool:?}, ccen: {=bool:?}, mpm: {=bool:?}, mpab: {=bool:?}, ovs: {:?}, clkpol: {:?}, clkpha: {:?}, msbf: {=bool:?}, csma: {:?}, txbil: {:?}, rxinv: {=bool:?}, txinv: {=bool:?}, csinv: {=bool:?}, autocs: {=bool:?}, autotri: {=bool:?}, scmode: {=bool:?}, scretrans: {=bool:?}, skipperrf: {=bool:?}, bit8dv: {=bool:?}, errsdma: {=bool:?}, errsrx: {=bool:?}, errstx: {=bool:?}, txdelay: {:?}, byteswap: {=bool:?}, autotx: {=bool:?}, mvdis: {=bool:?} }}",
                self.sync(),
                self.loopbk(),
                self.ccen(),
                self.mpm(),
                self.mpab(),
                self.ovs(),
                self.clkpol(),
                self.clkpha(),
                self.msbf(),
                self.csma(),
                self.txbil(),
                self.rxinv(),
                self.txinv(),
                self.csinv(),
                self.autocs(),
                self.autotri(),
                self.scmode(),
                self.scretrans(),
                self.skipperrf(),
                self.bit8dv(),
                self.errsdma(),
                self.errsrx(),
                self.errstx(),
                self.txdelay(),
                self.byteswap(),
                self.autotx(),
                self.mvdis()
            )
        }
    }
    #[doc = "USART Frame Format Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Frame(pub u32);
    impl Frame {
        #[doc = "Data-Bit Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn databits(&self) -> super::vals::Databits {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::Databits::from_bits(val as u8)
        }
        #[doc = "Data-Bit Mode."]
        #[inline(always)]
        pub const fn set_databits(&mut self, val: super::vals::Databits) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "Parity-Bit Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn parity(&self) -> super::vals::Parity {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Parity::from_bits(val as u8)
        }
        #[doc = "Parity-Bit Mode."]
        #[inline(always)]
        pub const fn set_parity(&mut self, val: super::vals::Parity) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Stop-Bit Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn stopbits(&self) -> super::vals::Stopbits {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Stopbits::from_bits(val as u8)
        }
        #[doc = "Stop-Bit Mode."]
        #[inline(always)]
        pub const fn set_stopbits(&mut self, val: super::vals::Stopbits) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
    }
    impl Default for Frame {
        #[inline(always)]
        fn default() -> Frame {
            Frame(0)
        }
    }
    impl core::fmt::Debug for Frame {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Frame")
                .field("databits", &self.databits())
                .field("parity", &self.parity())
                .field("stopbits", &self.stopbits())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Frame {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Frame {{ databits: {:?}, parity: {:?}, stopbits: {:?} }}",
                self.databits(),
                self.parity(),
                self.stopbits()
            )
        }
    }
    #[doc = "I2S Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct I2sctrl(pub u32);
    impl I2sctrl {
        #[doc = "Enable I2S Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable I2S Mode."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Stero or Mono."]
        #[must_use]
        #[inline(always)]
        pub const fn mono(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Stero or Mono."]
        #[inline(always)]
        pub const fn set_mono(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Justification of I2S Data."]
        #[must_use]
        #[inline(always)]
        pub const fn justify(&self) -> super::vals::Justify {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Justify::from_bits(val as u8)
        }
        #[doc = "Justification of I2S Data."]
        #[inline(always)]
        pub const fn set_justify(&mut self, val: super::vals::Justify) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "Separate DMA Request For Left/Right Data."]
        #[must_use]
        #[inline(always)]
        pub const fn dmasplit(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Separate DMA Request For Left/Right Data."]
        #[inline(always)]
        pub const fn set_dmasplit(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Delay on I2S data."]
        #[must_use]
        #[inline(always)]
        pub const fn delay(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Delay on I2S data."]
        #[inline(always)]
        pub const fn set_delay(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "I2S Word Format."]
        #[must_use]
        #[inline(always)]
        pub const fn format(&self) -> super::vals::Format {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Format::from_bits(val as u8)
        }
        #[doc = "I2S Word Format."]
        #[inline(always)]
        pub const fn set_format(&mut self, val: super::vals::Format) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
    }
    impl Default for I2sctrl {
        #[inline(always)]
        fn default() -> I2sctrl {
            I2sctrl(0)
        }
    }
    impl core::fmt::Debug for I2sctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("I2sctrl")
                .field("en", &self.en())
                .field("mono", &self.mono())
                .field("justify", &self.justify())
                .field("dmasplit", &self.dmasplit())
                .field("delay", &self.delay())
                .field("format", &self.format())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for I2sctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "I2sctrl {{ en: {=bool:?}, mono: {=bool:?}, justify: {:?}, dmasplit: {=bool:?}, delay: {=bool:?}, format: {:?} }}",
                self.en(),
                self.mono(),
                self.justify(),
                self.dmasplit(),
                self.delay(),
                self.format()
            )
        }
    }
    #[doc = "Interrupt Enable Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ien(pub u32);
    impl Ien {
        #[doc = "TX Complete Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TX Complete Interrupt Enable."]
        #[inline(always)]
        pub const fn set_txc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TX Buffer Level Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txbl(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TX Buffer Level Interrupt Enable."]
        #[inline(always)]
        pub const fn set_txbl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "RX Data Valid Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdatav(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "RX Data Valid Interrupt Enable."]
        #[inline(always)]
        pub const fn set_rxdatav(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "RX Buffer Full Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfull(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "RX Buffer Full Interrupt Enable."]
        #[inline(always)]
        pub const fn set_rxfull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "RX Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxof(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "RX Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_rxof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "RX Underflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxuf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "RX Underflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_rxuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TX Overflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txof(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "TX Overflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_txof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "TX Underflow Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txuf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "TX Underflow Interrupt Enable."]
        #[inline(always)]
        pub const fn set_txuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Parity Error Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn perr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Parity Error Interrupt Enable."]
        #[inline(always)]
        pub const fn set_perr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Framing Error Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Framing Error Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ferr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Multi-Processor Address Frame Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mpaf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-Processor Address Frame Interrupt Enable."]
        #[inline(always)]
        pub const fn set_mpaf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Slave-Select In Master Mode Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ssm(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Slave-Select In Master Mode Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ssm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Collision Check Fail Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ccf(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Collision Check Fail Interrupt Enable."]
        #[inline(always)]
        pub const fn set_ccf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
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
                .field("txc", &self.txc())
                .field("txbl", &self.txbl())
                .field("rxdatav", &self.rxdatav())
                .field("rxfull", &self.rxfull())
                .field("rxof", &self.rxof())
                .field("rxuf", &self.rxuf())
                .field("txof", &self.txof())
                .field("txuf", &self.txuf())
                .field("perr", &self.perr())
                .field("ferr", &self.ferr())
                .field("mpaf", &self.mpaf())
                .field("ssm", &self.ssm())
                .field("ccf", &self.ccf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ien {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ien {{ txc: {=bool:?}, txbl: {=bool:?}, rxdatav: {=bool:?}, rxfull: {=bool:?}, rxof: {=bool:?}, rxuf: {=bool:?}, txof: {=bool:?}, txuf: {=bool:?}, perr: {=bool:?}, ferr: {=bool:?}, mpaf: {=bool:?}, ssm: {=bool:?}, ccf: {=bool:?} }}",
                self.txc(),
                self.txbl(),
                self.rxdatav(),
                self.rxfull(),
                self.rxof(),
                self.rxuf(),
                self.txof(),
                self.txuf(),
                self.perr(),
                self.ferr(),
                self.mpaf(),
                self.ssm(),
                self.ccf()
            )
        }
    }
    #[doc = "Interrupt Flag Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct If(pub u32);
    impl If {
        #[doc = "TX Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TX Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TX Buffer Level Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txbl(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TX Buffer Level Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txbl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "RX Data Valid Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdatav(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "RX Data Valid Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxdatav(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "RX Buffer Full Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfull(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "RX Buffer Full Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxfull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "RX Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxof(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "RX Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "RX Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxuf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "RX Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TX Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txof(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "TX Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "TX Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txuf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "TX Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Parity Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn perr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Parity Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_perr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Framing Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Framing Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ferr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Multi-Processor Address Frame Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn mpaf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Multi-Processor Address Frame Interrupt Flag."]
        #[inline(always)]
        pub const fn set_mpaf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Slave-Select In Master Mode Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ssm(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Slave-Select In Master Mode Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ssm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Collision Check Fail Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccf(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Collision Check Fail Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ccf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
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
                .field("txc", &self.txc())
                .field("txbl", &self.txbl())
                .field("rxdatav", &self.rxdatav())
                .field("rxfull", &self.rxfull())
                .field("rxof", &self.rxof())
                .field("rxuf", &self.rxuf())
                .field("txof", &self.txof())
                .field("txuf", &self.txuf())
                .field("perr", &self.perr())
                .field("ferr", &self.ferr())
                .field("mpaf", &self.mpaf())
                .field("ssm", &self.ssm())
                .field("ccf", &self.ccf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for If {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "If {{ txc: {=bool:?}, txbl: {=bool:?}, rxdatav: {=bool:?}, rxfull: {=bool:?}, rxof: {=bool:?}, rxuf: {=bool:?}, txof: {=bool:?}, txuf: {=bool:?}, perr: {=bool:?}, ferr: {=bool:?}, mpaf: {=bool:?}, ssm: {=bool:?}, ccf: {=bool:?} }}",
                self.txc(),
                self.txbl(),
                self.rxdatav(),
                self.rxfull(),
                self.rxof(),
                self.rxuf(),
                self.txof(),
                self.txuf(),
                self.perr(),
                self.ferr(),
                self.mpaf(),
                self.ssm(),
                self.ccf()
            )
        }
    }
    #[doc = "Interrupt Flag Clear Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ifc(pub u32);
    impl Ifc {
        #[doc = "Clear TX Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Clear TX Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear RX Buffer Full Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfull(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Clear RX Buffer Full Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxfull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Clear RX Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxof(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Clear RX Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Clear RX Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxuf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Clear RX Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Clear TX Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txof(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Clear TX Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Clear TX Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txuf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Clear TX Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Clear Parity Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn perr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Parity Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_perr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Clear Framing Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Framing Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ferr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Clear Multi-Processor Address Frame Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn mpaf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Multi-Processor Address Frame Interrupt Flag."]
        #[inline(always)]
        pub const fn set_mpaf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Clear Slave-Select In Master Mode Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ssm(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Slave-Select In Master Mode Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ssm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Clear Collision Check Fail Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccf(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Collision Check Fail Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ccf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
    }
    impl Default for Ifc {
        #[inline(always)]
        fn default() -> Ifc {
            Ifc(0)
        }
    }
    impl core::fmt::Debug for Ifc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ifc")
                .field("txc", &self.txc())
                .field("rxfull", &self.rxfull())
                .field("rxof", &self.rxof())
                .field("rxuf", &self.rxuf())
                .field("txof", &self.txof())
                .field("txuf", &self.txuf())
                .field("perr", &self.perr())
                .field("ferr", &self.ferr())
                .field("mpaf", &self.mpaf())
                .field("ssm", &self.ssm())
                .field("ccf", &self.ccf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ifc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ifc {{ txc: {=bool:?}, rxfull: {=bool:?}, rxof: {=bool:?}, rxuf: {=bool:?}, txof: {=bool:?}, txuf: {=bool:?}, perr: {=bool:?}, ferr: {=bool:?}, mpaf: {=bool:?}, ssm: {=bool:?}, ccf: {=bool:?} }}",
                self.txc(),
                self.rxfull(),
                self.rxof(),
                self.rxuf(),
                self.txof(),
                self.txuf(),
                self.perr(),
                self.ferr(),
                self.mpaf(),
                self.ssm(),
                self.ccf()
            )
        }
    }
    #[doc = "Interrupt Flag Set Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ifs(pub u32);
    impl Ifs {
        #[doc = "Set TX Complete Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Set TX Complete Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Set RX Buffer Full Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfull(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Set RX Buffer Full Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxfull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Set RX Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxof(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Set RX Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Set RX Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rxuf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Set RX Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_rxuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Set TX Overflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txof(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Set TX Overflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Set TX Underflow Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn txuf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Set TX Underflow Interrupt Flag."]
        #[inline(always)]
        pub const fn set_txuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Set Parity Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn perr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Set Parity Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_perr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Set Framing Error Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Set Framing Error Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ferr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Set Multi-Processor Address Frame Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn mpaf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Set Multi-Processor Address Frame Interrupt Flag."]
        #[inline(always)]
        pub const fn set_mpaf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Set Slave-Select in Master mode Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ssm(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Set Slave-Select in Master mode Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ssm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Set Collision Check Fail Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccf(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Set Collision Check Fail Interrupt Flag."]
        #[inline(always)]
        pub const fn set_ccf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
    }
    impl Default for Ifs {
        #[inline(always)]
        fn default() -> Ifs {
            Ifs(0)
        }
    }
    impl core::fmt::Debug for Ifs {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ifs")
                .field("txc", &self.txc())
                .field("rxfull", &self.rxfull())
                .field("rxof", &self.rxof())
                .field("rxuf", &self.rxuf())
                .field("txof", &self.txof())
                .field("txuf", &self.txuf())
                .field("perr", &self.perr())
                .field("ferr", &self.ferr())
                .field("mpaf", &self.mpaf())
                .field("ssm", &self.ssm())
                .field("ccf", &self.ccf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ifs {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ifs {{ txc: {=bool:?}, rxfull: {=bool:?}, rxof: {=bool:?}, rxuf: {=bool:?}, txof: {=bool:?}, txuf: {=bool:?}, perr: {=bool:?}, ferr: {=bool:?}, mpaf: {=bool:?}, ssm: {=bool:?}, ccf: {=bool:?} }}",
                self.txc(),
                self.rxfull(),
                self.rxof(),
                self.rxuf(),
                self.txof(),
                self.txuf(),
                self.perr(),
                self.ferr(),
                self.mpaf(),
                self.ssm(),
                self.ccf()
            )
        }
    }
    #[doc = "USART Input Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Input(pub u32);
    impl Input {
        #[doc = "RX PRS Channel Select."]
        #[must_use]
        #[inline(always)]
        pub const fn rxprssel(&self) -> super::vals::Rxprssel {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::Rxprssel::from_bits(val as u8)
        }
        #[doc = "RX PRS Channel Select."]
        #[inline(always)]
        pub const fn set_rxprssel(&mut self, val: super::vals::Rxprssel) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "PRS RX Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxprs(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "PRS RX Enable."]
        #[inline(always)]
        pub const fn set_rxprs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Input {
        #[inline(always)]
        fn default() -> Input {
            Input(0)
        }
    }
    impl core::fmt::Debug for Input {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Input")
                .field("rxprssel", &self.rxprssel())
                .field("rxprs", &self.rxprs())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Input {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Input {{ rxprssel: {:?}, rxprs: {=bool:?} }}",
                self.rxprssel(),
                self.rxprs()
            )
        }
    }
    #[doc = "IrDA Control Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Irctrl(pub u32);
    impl Irctrl {
        #[doc = "Enable IrDA Module."]
        #[must_use]
        #[inline(always)]
        pub const fn iren(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable IrDA Module."]
        #[inline(always)]
        pub const fn set_iren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "IrDA TX Pulse Width."]
        #[must_use]
        #[inline(always)]
        pub const fn irpw(&self) -> super::vals::Irpw {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Irpw::from_bits(val as u8)
        }
        #[doc = "IrDA TX Pulse Width."]
        #[inline(always)]
        pub const fn set_irpw(&mut self, val: super::vals::Irpw) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "IrDA RX Filter."]
        #[must_use]
        #[inline(always)]
        pub const fn irfilt(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "IrDA RX Filter."]
        #[inline(always)]
        pub const fn set_irfilt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IrDA PRS Channel Select."]
        #[must_use]
        #[inline(always)]
        pub const fn irprssel(&self) -> super::vals::Irprssel {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Irprssel::from_bits(val as u8)
        }
        #[doc = "IrDA PRS Channel Select."]
        #[inline(always)]
        pub const fn set_irprssel(&mut self, val: super::vals::Irprssel) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "IrDA PRS Channel Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn irprsen(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "IrDA PRS Channel Enable."]
        #[inline(always)]
        pub const fn set_irprsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Irctrl {
        #[inline(always)]
        fn default() -> Irctrl {
            Irctrl(0)
        }
    }
    impl core::fmt::Debug for Irctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Irctrl")
                .field("iren", &self.iren())
                .field("irpw", &self.irpw())
                .field("irfilt", &self.irfilt())
                .field("irprssel", &self.irprssel())
                .field("irprsen", &self.irprsen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Irctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Irctrl {{ iren: {=bool:?}, irpw: {:?}, irfilt: {=bool:?}, irprssel: {:?}, irprsen: {=bool:?} }}",
                self.iren(),
                self.irpw(),
                self.irfilt(),
                self.irprssel(),
                self.irprsen()
            )
        }
    }
    #[doc = "I/O Routing Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Route(pub u32);
    impl Route {
        #[doc = "RX Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxpen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "RX Pin Enable."]
        #[inline(always)]
        pub const fn set_rxpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TX Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txpen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TX Pin Enable."]
        #[inline(always)]
        pub const fn set_txpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CS Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cspen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "CS Pin Enable."]
        #[inline(always)]
        pub const fn set_cspen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "CLK Pin Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn clkpen(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "CLK Pin Enable."]
        #[inline(always)]
        pub const fn set_clkpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "I/O Location."]
        #[must_use]
        #[inline(always)]
        pub const fn location(&self) -> super::vals::Location {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Location::from_bits(val as u8)
        }
        #[doc = "I/O Location."]
        #[inline(always)]
        pub const fn set_location(&mut self, val: super::vals::Location) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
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
                .field("rxpen", &self.rxpen())
                .field("txpen", &self.txpen())
                .field("cspen", &self.cspen())
                .field("clkpen", &self.clkpen())
                .field("location", &self.location())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Route {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Route {{ rxpen: {=bool:?}, txpen: {=bool:?}, cspen: {=bool:?}, clkpen: {=bool:?}, location: {:?} }}",
                self.rxpen(),
                self.txpen(),
                self.cspen(),
                self.clkpen(),
                self.location()
            )
        }
    }
    #[doc = "RX Buffer Data Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxdata(pub u32);
    impl Rxdata {
        #[doc = "RX Data."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdata(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "RX Data."]
        #[inline(always)]
        pub const fn set_rxdata(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Rxdata {
        #[inline(always)]
        fn default() -> Rxdata {
            Rxdata(0)
        }
    }
    impl core::fmt::Debug for Rxdata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rxdata").field("rxdata", &self.rxdata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rxdata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Rxdata {{ rxdata: {=u8:?} }}", self.rxdata())
        }
    }
    #[doc = "RX Buffer Data Extended Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxdatax(pub u32);
    impl Rxdatax {
        #[doc = "RX Data."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdata(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "RX Data."]
        #[inline(always)]
        pub const fn set_rxdata(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Data Parity Error."]
        #[must_use]
        #[inline(always)]
        pub const fn perr(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Data Parity Error."]
        #[inline(always)]
        pub const fn set_perr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Data Framing Error."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Data Framing Error."]
        #[inline(always)]
        pub const fn set_ferr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Rxdatax {
        #[inline(always)]
        fn default() -> Rxdatax {
            Rxdatax(0)
        }
    }
    impl core::fmt::Debug for Rxdatax {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rxdatax")
                .field("rxdata", &self.rxdata())
                .field("perr", &self.perr())
                .field("ferr", &self.ferr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rxdatax {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rxdatax {{ rxdata: {=u16:?}, perr: {=bool:?}, ferr: {=bool:?} }}",
                self.rxdata(),
                self.perr(),
                self.ferr()
            )
        }
    }
    #[doc = "RX Buffer Data Extended Peek Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxdataxp(pub u32);
    impl Rxdataxp {
        #[doc = "RX Data Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdatap(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "RX Data Peek."]
        #[inline(always)]
        pub const fn set_rxdatap(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Data Parity Error Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn perrp(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Data Parity Error Peek."]
        #[inline(always)]
        pub const fn set_perrp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Data Framing Error Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn ferrp(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Data Framing Error Peek."]
        #[inline(always)]
        pub const fn set_ferrp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Rxdataxp {
        #[inline(always)]
        fn default() -> Rxdataxp {
            Rxdataxp(0)
        }
    }
    impl core::fmt::Debug for Rxdataxp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rxdataxp")
                .field("rxdatap", &self.rxdatap())
                .field("perrp", &self.perrp())
                .field("ferrp", &self.ferrp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rxdataxp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rxdataxp {{ rxdatap: {=u16:?}, perrp: {=bool:?}, ferrp: {=bool:?} }}",
                self.rxdatap(),
                self.perrp(),
                self.ferrp()
            )
        }
    }
    #[doc = "RX FIFO Double Data Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxdouble(pub u32);
    impl Rxdouble {
        #[doc = "RX Data 0."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdata0(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "RX Data 0."]
        #[inline(always)]
        pub const fn set_rxdata0(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "RX Data 1."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdata1(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "RX Data 1."]
        #[inline(always)]
        pub const fn set_rxdata1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
    }
    impl Default for Rxdouble {
        #[inline(always)]
        fn default() -> Rxdouble {
            Rxdouble(0)
        }
    }
    impl core::fmt::Debug for Rxdouble {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rxdouble")
                .field("rxdata0", &self.rxdata0())
                .field("rxdata1", &self.rxdata1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rxdouble {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rxdouble {{ rxdata0: {=u8:?}, rxdata1: {=u8:?} }}",
                self.rxdata0(),
                self.rxdata1()
            )
        }
    }
    #[doc = "RX Buffer Double Data Extended Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxdoublex(pub u32);
    impl Rxdoublex {
        #[doc = "RX Data 0."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdata0(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "RX Data 0."]
        #[inline(always)]
        pub const fn set_rxdata0(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Data Parity Error 0."]
        #[must_use]
        #[inline(always)]
        pub const fn perr0(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Data Parity Error 0."]
        #[inline(always)]
        pub const fn set_perr0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Data Framing Error 0."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr0(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Data Framing Error 0."]
        #[inline(always)]
        pub const fn set_ferr0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "RX Data 1."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdata1(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x01ff;
            val as u16
        }
        #[doc = "RX Data 1."]
        #[inline(always)]
        pub const fn set_rxdata1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 16usize)) | (((val as u32) & 0x01ff) << 16usize);
        }
        #[doc = "Data Parity Error 1."]
        #[must_use]
        #[inline(always)]
        pub const fn perr1(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Data Parity Error 1."]
        #[inline(always)]
        pub const fn set_perr1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Data Framing Error 1."]
        #[must_use]
        #[inline(always)]
        pub const fn ferr1(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Data Framing Error 1."]
        #[inline(always)]
        pub const fn set_ferr1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Rxdoublex {
        #[inline(always)]
        fn default() -> Rxdoublex {
            Rxdoublex(0)
        }
    }
    impl core::fmt::Debug for Rxdoublex {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rxdoublex")
                .field("rxdata0", &self.rxdata0())
                .field("perr0", &self.perr0())
                .field("ferr0", &self.ferr0())
                .field("rxdata1", &self.rxdata1())
                .field("perr1", &self.perr1())
                .field("ferr1", &self.ferr1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rxdoublex {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rxdoublex {{ rxdata0: {=u16:?}, perr0: {=bool:?}, ferr0: {=bool:?}, rxdata1: {=u16:?}, perr1: {=bool:?}, ferr1: {=bool:?} }}",
                self.rxdata0(),
                self.perr0(),
                self.ferr0(),
                self.rxdata1(),
                self.perr1(),
                self.ferr1()
            )
        }
    }
    #[doc = "RX Buffer Double Data Extended Peek Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxdoublexp(pub u32);
    impl Rxdoublexp {
        #[doc = "RX Data 0 Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdatap0(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "RX Data 0 Peek."]
        #[inline(always)]
        pub const fn set_rxdatap0(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Data Parity Error 0 Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn perrp0(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Data Parity Error 0 Peek."]
        #[inline(always)]
        pub const fn set_perrp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Data Framing Error 0 Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn ferrp0(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Data Framing Error 0 Peek."]
        #[inline(always)]
        pub const fn set_ferrp0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "RX Data 1 Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdatap1(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x01ff;
            val as u16
        }
        #[doc = "RX Data 1 Peek."]
        #[inline(always)]
        pub const fn set_rxdatap1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 16usize)) | (((val as u32) & 0x01ff) << 16usize);
        }
        #[doc = "Data Parity Error 1 Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn perrp1(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Data Parity Error 1 Peek."]
        #[inline(always)]
        pub const fn set_perrp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Data Framing Error 1 Peek."]
        #[must_use]
        #[inline(always)]
        pub const fn ferrp1(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Data Framing Error 1 Peek."]
        #[inline(always)]
        pub const fn set_ferrp1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Rxdoublexp {
        #[inline(always)]
        fn default() -> Rxdoublexp {
            Rxdoublexp(0)
        }
    }
    impl core::fmt::Debug for Rxdoublexp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rxdoublexp")
                .field("rxdatap0", &self.rxdatap0())
                .field("perrp0", &self.perrp0())
                .field("ferrp0", &self.ferrp0())
                .field("rxdatap1", &self.rxdatap1())
                .field("perrp1", &self.perrp1())
                .field("ferrp1", &self.ferrp1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rxdoublexp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rxdoublexp {{ rxdatap0: {=u16:?}, perrp0: {=bool:?}, ferrp0: {=bool:?}, rxdatap1: {=u16:?}, perrp1: {=bool:?}, ferrp1: {=bool:?} }}",
                self.rxdatap0(),
                self.perrp0(),
                self.ferrp0(),
                self.rxdatap1(),
                self.perrp1(),
                self.ferrp1()
            )
        }
    }
    #[doc = "USART Status Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status(pub u32);
    impl Status {
        #[doc = "Receiver Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn rxens(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Receiver Enable Status."]
        #[inline(always)]
        pub const fn set_rxens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Transmitter Enable Status."]
        #[must_use]
        #[inline(always)]
        pub const fn txens(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Enable Status."]
        #[inline(always)]
        pub const fn set_txens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "SPI Master Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn master(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "SPI Master Mode."]
        #[inline(always)]
        pub const fn set_master(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Block Incoming Data."]
        #[must_use]
        #[inline(always)]
        pub const fn rxblock(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Block Incoming Data."]
        #[inline(always)]
        pub const fn set_rxblock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Transmitter Tristated."]
        #[must_use]
        #[inline(always)]
        pub const fn txtri(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Transmitter Tristated."]
        #[inline(always)]
        pub const fn set_txtri(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "TX Complete."]
        #[must_use]
        #[inline(always)]
        pub const fn txc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "TX Complete."]
        #[inline(always)]
        pub const fn set_txc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TX Buffer Level."]
        #[must_use]
        #[inline(always)]
        pub const fn txbl(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "TX Buffer Level."]
        #[inline(always)]
        pub const fn set_txbl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "RX Data Valid."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdatav(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "RX Data Valid."]
        #[inline(always)]
        pub const fn set_rxdatav(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "RX FIFO Full."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfull(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "RX FIFO Full."]
        #[inline(always)]
        pub const fn set_rxfull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "TX Buffer Expects Double Right Data."]
        #[must_use]
        #[inline(always)]
        pub const fn txbdright(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "TX Buffer Expects Double Right Data."]
        #[inline(always)]
        pub const fn set_txbdright(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "TX Buffer Expects Single Right Data."]
        #[must_use]
        #[inline(always)]
        pub const fn txbsright(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "TX Buffer Expects Single Right Data."]
        #[inline(always)]
        pub const fn set_txbsright(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "RX Data Right."]
        #[must_use]
        #[inline(always)]
        pub const fn rxdatavright(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "RX Data Right."]
        #[inline(always)]
        pub const fn set_rxdatavright(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "RX Full of Right Data."]
        #[must_use]
        #[inline(always)]
        pub const fn rxfullright(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "RX Full of Right Data."]
        #[inline(always)]
        pub const fn set_rxfullright(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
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
                .field("rxens", &self.rxens())
                .field("txens", &self.txens())
                .field("master", &self.master())
                .field("rxblock", &self.rxblock())
                .field("txtri", &self.txtri())
                .field("txc", &self.txc())
                .field("txbl", &self.txbl())
                .field("rxdatav", &self.rxdatav())
                .field("rxfull", &self.rxfull())
                .field("txbdright", &self.txbdright())
                .field("txbsright", &self.txbsright())
                .field("rxdatavright", &self.rxdatavright())
                .field("rxfullright", &self.rxfullright())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Status {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Status {{ rxens: {=bool:?}, txens: {=bool:?}, master: {=bool:?}, rxblock: {=bool:?}, txtri: {=bool:?}, txc: {=bool:?}, txbl: {=bool:?}, rxdatav: {=bool:?}, rxfull: {=bool:?}, txbdright: {=bool:?}, txbsright: {=bool:?}, rxdatavright: {=bool:?}, rxfullright: {=bool:?} }}",
                self.rxens(),
                self.txens(),
                self.master(),
                self.rxblock(),
                self.txtri(),
                self.txc(),
                self.txbl(),
                self.rxdatav(),
                self.rxfull(),
                self.txbdright(),
                self.txbsright(),
                self.rxdatavright(),
                self.rxfullright()
            )
        }
    }
    #[doc = "USART Trigger Control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Trigctrl(pub u32);
    impl Trigctrl {
        #[doc = "Trigger PRS Channel Select."]
        #[must_use]
        #[inline(always)]
        pub const fn tsel(&self) -> super::vals::Tsel {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Tsel::from_bits(val as u8)
        }
        #[doc = "Trigger PRS Channel Select."]
        #[inline(always)]
        pub const fn set_tsel(&mut self, val: super::vals::Tsel) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Receive Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rxten(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Receive Trigger Enable."]
        #[inline(always)]
        pub const fn set_rxten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Transmit Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn txten(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit Trigger Enable."]
        #[inline(always)]
        pub const fn set_txten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "AUTOTX Trigger Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn autotxten(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "AUTOTX Trigger Enable."]
        #[inline(always)]
        pub const fn set_autotxten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for Trigctrl {
        #[inline(always)]
        fn default() -> Trigctrl {
            Trigctrl(0)
        }
    }
    impl core::fmt::Debug for Trigctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Trigctrl")
                .field("tsel", &self.tsel())
                .field("rxten", &self.rxten())
                .field("txten", &self.txten())
                .field("autotxten", &self.autotxten())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Trigctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Trigctrl {{ tsel: {:?}, rxten: {=bool:?}, txten: {=bool:?}, autotxten: {=bool:?} }}",
                self.tsel(),
                self.rxten(),
                self.txten(),
                self.autotxten()
            )
        }
    }
    #[doc = "TX Buffer Data Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Txdata(pub u32);
    impl Txdata {
        #[doc = "TX Data."]
        #[must_use]
        #[inline(always)]
        pub const fn txdata(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "TX Data."]
        #[inline(always)]
        pub const fn set_txdata(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Txdata {
        #[inline(always)]
        fn default() -> Txdata {
            Txdata(0)
        }
    }
    impl core::fmt::Debug for Txdata {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Txdata").field("txdata", &self.txdata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Txdata {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Txdata {{ txdata: {=u8:?} }}", self.txdata())
        }
    }
    #[doc = "TX Buffer Data Extended Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Txdatax(pub u32);
    impl Txdatax {
        #[doc = "TX Data."]
        #[must_use]
        #[inline(always)]
        pub const fn txdatax(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "TX Data."]
        #[inline(always)]
        pub const fn set_txdatax(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Unblock RX After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn ubrxat(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Unblock RX After Transmission."]
        #[inline(always)]
        pub const fn set_ubrxat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Set TXTRI After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn txtriat(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Set TXTRI After Transmission."]
        #[inline(always)]
        pub const fn set_txtriat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Transmit Data As Break."]
        #[must_use]
        #[inline(always)]
        pub const fn txbreak(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit Data As Break."]
        #[inline(always)]
        pub const fn set_txbreak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Clear TXEN After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn txdisat(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Clear TXEN After Transmission."]
        #[inline(always)]
        pub const fn set_txdisat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Enable RX After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn rxenat(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Enable RX After Transmission."]
        #[inline(always)]
        pub const fn set_rxenat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Txdatax {
        #[inline(always)]
        fn default() -> Txdatax {
            Txdatax(0)
        }
    }
    impl core::fmt::Debug for Txdatax {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Txdatax")
                .field("txdatax", &self.txdatax())
                .field("ubrxat", &self.ubrxat())
                .field("txtriat", &self.txtriat())
                .field("txbreak", &self.txbreak())
                .field("txdisat", &self.txdisat())
                .field("rxenat", &self.rxenat())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Txdatax {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Txdatax {{ txdatax: {=u16:?}, ubrxat: {=bool:?}, txtriat: {=bool:?}, txbreak: {=bool:?}, txdisat: {=bool:?}, rxenat: {=bool:?} }}",
                self.txdatax(),
                self.ubrxat(),
                self.txtriat(),
                self.txbreak(),
                self.txdisat(),
                self.rxenat()
            )
        }
    }
    #[doc = "TX Buffer Double Data Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Txdouble(pub u32);
    impl Txdouble {
        #[doc = "TX Data."]
        #[must_use]
        #[inline(always)]
        pub const fn txdata0(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "TX Data."]
        #[inline(always)]
        pub const fn set_txdata0(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "TX Data."]
        #[must_use]
        #[inline(always)]
        pub const fn txdata1(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "TX Data."]
        #[inline(always)]
        pub const fn set_txdata1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
    }
    impl Default for Txdouble {
        #[inline(always)]
        fn default() -> Txdouble {
            Txdouble(0)
        }
    }
    impl core::fmt::Debug for Txdouble {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Txdouble")
                .field("txdata0", &self.txdata0())
                .field("txdata1", &self.txdata1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Txdouble {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Txdouble {{ txdata0: {=u8:?}, txdata1: {=u8:?} }}",
                self.txdata0(),
                self.txdata1()
            )
        }
    }
    #[doc = "TX Buffer Double Data Extended Register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Txdoublex(pub u32);
    impl Txdoublex {
        #[doc = "TX Data."]
        #[must_use]
        #[inline(always)]
        pub const fn txdata0(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "TX Data."]
        #[inline(always)]
        pub const fn set_txdata0(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Unblock RX After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn ubrxat0(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Unblock RX After Transmission."]
        #[inline(always)]
        pub const fn set_ubrxat0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Set TXTRI After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn txtriat0(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Set TXTRI After Transmission."]
        #[inline(always)]
        pub const fn set_txtriat0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Transmit Data As Break."]
        #[must_use]
        #[inline(always)]
        pub const fn txbreak0(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit Data As Break."]
        #[inline(always)]
        pub const fn set_txbreak0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Clear TXEN After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn txdisat0(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Clear TXEN After Transmission."]
        #[inline(always)]
        pub const fn set_txdisat0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Enable RX After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn rxenat0(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Enable RX After Transmission."]
        #[inline(always)]
        pub const fn set_rxenat0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "TX Data."]
        #[must_use]
        #[inline(always)]
        pub const fn txdata1(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x01ff;
            val as u16
        }
        #[doc = "TX Data."]
        #[inline(always)]
        pub const fn set_txdata1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 16usize)) | (((val as u32) & 0x01ff) << 16usize);
        }
        #[doc = "Unblock RX After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn ubrxat1(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Unblock RX After Transmission."]
        #[inline(always)]
        pub const fn set_ubrxat1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Set TXTRI After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn txtriat1(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Set TXTRI After Transmission."]
        #[inline(always)]
        pub const fn set_txtriat1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Transmit Data As Break."]
        #[must_use]
        #[inline(always)]
        pub const fn txbreak1(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit Data As Break."]
        #[inline(always)]
        pub const fn set_txbreak1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Clear TXEN After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn txdisat1(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Clear TXEN After Transmission."]
        #[inline(always)]
        pub const fn set_txdisat1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Enable RX After Transmission."]
        #[must_use]
        #[inline(always)]
        pub const fn rxenat1(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Enable RX After Transmission."]
        #[inline(always)]
        pub const fn set_rxenat1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Txdoublex {
        #[inline(always)]
        fn default() -> Txdoublex {
            Txdoublex(0)
        }
    }
    impl core::fmt::Debug for Txdoublex {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Txdoublex")
                .field("txdata0", &self.txdata0())
                .field("ubrxat0", &self.ubrxat0())
                .field("txtriat0", &self.txtriat0())
                .field("txbreak0", &self.txbreak0())
                .field("txdisat0", &self.txdisat0())
                .field("rxenat0", &self.rxenat0())
                .field("txdata1", &self.txdata1())
                .field("ubrxat1", &self.ubrxat1())
                .field("txtriat1", &self.txtriat1())
                .field("txbreak1", &self.txbreak1())
                .field("txdisat1", &self.txdisat1())
                .field("rxenat1", &self.rxenat1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Txdoublex {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Txdoublex {{ txdata0: {=u16:?}, ubrxat0: {=bool:?}, txtriat0: {=bool:?}, txbreak0: {=bool:?}, txdisat0: {=bool:?}, rxenat0: {=bool:?}, txdata1: {=u16:?}, ubrxat1: {=bool:?}, txtriat1: {=bool:?}, txbreak1: {=bool:?}, txdisat1: {=bool:?}, rxenat1: {=bool:?} }}",
                self.txdata0(),
                self.ubrxat0(),
                self.txtriat0(),
                self.txbreak0(),
                self.txdisat0(),
                self.rxenat0(),
                self.txdata1(),
                self.ubrxat1(),
                self.txtriat1(),
                self.txbreak1(),
                self.txdisat1(),
                self.rxenat1()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clkpha {
        #[doc = "Data is sampled on the leading edge and set-up on the trailing edge of the bus clock in synchronous mode."]
        Sampleleading = 0x0,
        #[doc = "Data is set-up on the leading edge and sampled on the trailing edge of the bus clock in synchronous mode."]
        Sampletrailing = 0x01,
    }
    impl Clkpha {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clkpha {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clkpha {
        #[inline(always)]
        fn from(val: u8) -> Clkpha {
            Clkpha::from_bits(val)
        }
    }
    impl From<Clkpha> for u8 {
        #[inline(always)]
        fn from(val: Clkpha) -> u8 {
            Clkpha::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clkpol {
        #[doc = "The bus clock used in synchronous mode has a low base value."]
        Idlelow = 0x0,
        #[doc = "The bus clock used in synchronous mode has a high base value."]
        Idlehigh = 0x01,
    }
    impl Clkpol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clkpol {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clkpol {
        #[inline(always)]
        fn from(val: u8) -> Clkpol {
            Clkpol::from_bits(val)
        }
    }
    impl From<Clkpol> for u8 {
        #[inline(always)]
        fn from(val: Clkpol) -> u8 {
            Clkpol::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Csma {
        #[doc = "No action taken."]
        Noaction = 0x0,
        #[doc = "Go to secondary mode."]
        Gotoslavemode = 0x01,
    }
    impl Csma {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Csma {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Csma {
        #[inline(always)]
        fn from(val: u8) -> Csma {
            Csma::from_bits(val)
        }
    }
    impl From<Csma> for u8 {
        #[inline(always)]
        fn from(val: Csma) -> u8 {
            Csma::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Databits {
        _RESERVED_0 = 0x0,
        #[doc = "Each frame contains 4 data bits."]
        Four = 0x01,
        #[doc = "Each frame contains 5 data bits."]
        Five = 0x02,
        #[doc = "Each frame contains 6 data bits."]
        Six = 0x03,
        #[doc = "Each frame contains 7 data bits."]
        Seven = 0x04,
        #[doc = "Each frame contains 8 data bits."]
        Eight = 0x05,
        #[doc = "Each frame contains 9 data bits."]
        Nine = 0x06,
        #[doc = "Each frame contains 10 data bits."]
        Ten = 0x07,
        #[doc = "Each frame contains 11 data bits."]
        Eleven = 0x08,
        #[doc = "Each frame contains 12 data bits."]
        Twelve = 0x09,
        #[doc = "Each frame contains 13 data bits."]
        Thirteen = 0x0a,
        #[doc = "Each frame contains 14 data bits."]
        Fourteen = 0x0b,
        #[doc = "Each frame contains 15 data bits."]
        Fifteen = 0x0c,
        #[doc = "Each frame contains 16 data bits."]
        Sixteen = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Databits {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Databits {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Databits {
        #[inline(always)]
        fn from(val: u8) -> Databits {
            Databits::from_bits(val)
        }
    }
    impl From<Databits> for u8 {
        #[inline(always)]
        fn from(val: Databits) -> u8 {
            Databits::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Format {
        #[doc = "32-bit word, 32-bit data."]
        W32d32 = 0x0,
        #[doc = "32-bit word, 32-bit data with 8 lsb masked."]
        W32d24m = 0x01,
        #[doc = "32-bit word, 24-bit data."]
        W32d24 = 0x02,
        #[doc = "32-bit word, 16-bit data."]
        W32d16 = 0x03,
        #[doc = "32-bit word, 8-bit data."]
        W32d8 = 0x04,
        #[doc = "16-bit word, 16-bit data."]
        W16d16 = 0x05,
        #[doc = "16-bit word, 8-bit data."]
        W16d8 = 0x06,
        #[doc = "8-bit word, 8-bit data."]
        W8d8 = 0x07,
    }
    impl Format {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Format {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Format {
        #[inline(always)]
        fn from(val: u8) -> Format {
            Format::from_bits(val)
        }
    }
    impl From<Format> for u8 {
        #[inline(always)]
        fn from(val: Format) -> u8 {
            Format::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Irprssel {
        #[doc = "PRS Channel 0 selected."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected."]
        Prsch7 = 0x07,
    }
    impl Irprssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Irprssel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Irprssel {
        #[inline(always)]
        fn from(val: u8) -> Irprssel {
            Irprssel::from_bits(val)
        }
    }
    impl From<Irprssel> for u8 {
        #[inline(always)]
        fn from(val: Irprssel) -> u8 {
            Irprssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Irpw {
        #[doc = "IrDA pulse width is 1/16 for OVS=0 and 1/8 for OVS=1."]
        One = 0x0,
        #[doc = "IrDA pulse width is 2/16 for OVS=0 and 2/8 for OVS=1."]
        Two = 0x01,
        #[doc = "IrDA pulse width is 3/16 for OVS=0 and 3/8 for OVS=1."]
        Three = 0x02,
        #[doc = "IrDA pulse width is 4/16 for OVS=0 and 4/8 for OVS=1."]
        Four = 0x03,
    }
    impl Irpw {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Irpw {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Irpw {
        #[inline(always)]
        fn from(val: u8) -> Irpw {
            Irpw::from_bits(val)
        }
    }
    impl From<Irpw> for u8 {
        #[inline(always)]
        fn from(val: Irpw) -> u8 {
            Irpw::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Justify {
        #[doc = "Data is left-justified."]
        Left = 0x0,
        #[doc = "Data is right-justified."]
        Right = 0x01,
    }
    impl Justify {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Justify {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Justify {
        #[inline(always)]
        fn from(val: u8) -> Justify {
            Justify::from_bits(val)
        }
    }
    impl From<Justify> for u8 {
        #[inline(always)]
        fn from(val: Justify) -> u8 {
            Justify::to_bits(val)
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
        #[doc = "Location 3."]
        Loc3 = 0x03,
        #[doc = "Location 4."]
        Loc4 = 0x04,
        #[doc = "Location 5."]
        Loc5 = 0x05,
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
    pub enum Ovs {
        #[doc = "Regular UART mode with 16X oversampling in asynchronous mode."]
        X16 = 0x0,
        #[doc = "Double speed with 8X oversampling in asynchronous mode."]
        X8 = 0x01,
        #[doc = "6X oversampling in asynchronous mode."]
        X6 = 0x02,
        #[doc = "Quadruple speed with 4X oversampling in asynchronous mode."]
        X4 = 0x03,
    }
    impl Ovs {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ovs {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ovs {
        #[inline(always)]
        fn from(val: u8) -> Ovs {
            Ovs::from_bits(val)
        }
    }
    impl From<Ovs> for u8 {
        #[inline(always)]
        fn from(val: Ovs) -> u8 {
            Ovs::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Parity {
        #[doc = "Parity bits are not used."]
        None = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "Even parity are used. Parity bits are automatically generated and checked by hardware."]
        Even = 0x02,
        #[doc = "Odd parity is used. Parity bits are automatically generated and checked by hardware."]
        Odd = 0x03,
    }
    impl Parity {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Parity {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Parity {
        #[inline(always)]
        fn from(val: u8) -> Parity {
            Parity::from_bits(val)
        }
    }
    impl From<Parity> for u8 {
        #[inline(always)]
        fn from(val: Parity) -> u8 {
            Parity::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Rxprssel {
        #[doc = "PRS Channel 0 selected."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected."]
        Prsch7 = 0x07,
        #[doc = "PRS Channel 8 selected."]
        Prsch8 = 0x08,
        #[doc = "PRS Channel 9 selected."]
        Prsch9 = 0x09,
        #[doc = "PRS Channel 10 selected."]
        Prsch10 = 0x0a,
        #[doc = "PRS Channel 11 selected."]
        Prsch11 = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Rxprssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Rxprssel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Rxprssel {
        #[inline(always)]
        fn from(val: u8) -> Rxprssel {
            Rxprssel::from_bits(val)
        }
    }
    impl From<Rxprssel> for u8 {
        #[inline(always)]
        fn from(val: Rxprssel) -> u8 {
            Rxprssel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Stopbits {
        #[doc = "The transmitter generates a half stop bit. Stop-bits are not verified by receiver."]
        Half = 0x0,
        #[doc = "One stop bit is generated and verified."]
        One = 0x01,
        #[doc = "The transmitter generates one and a half stop bit. The receiver verifies the first stop bit."]
        Oneandahalf = 0x02,
        #[doc = "The transmitter generates two stop bits. The receiver checks the first stop-bit only."]
        Two = 0x03,
    }
    impl Stopbits {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Stopbits {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Stopbits {
        #[inline(always)]
        fn from(val: u8) -> Stopbits {
            Stopbits::from_bits(val)
        }
    }
    impl From<Stopbits> for u8 {
        #[inline(always)]
        fn from(val: Stopbits) -> u8 {
            Stopbits::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Tsel {
        #[doc = "PRS Channel 0 selected."]
        Prsch0 = 0x0,
        #[doc = "PRS Channel 1 selected."]
        Prsch1 = 0x01,
        #[doc = "PRS Channel 2 selected."]
        Prsch2 = 0x02,
        #[doc = "PRS Channel 3 selected."]
        Prsch3 = 0x03,
        #[doc = "PRS Channel 4 selected."]
        Prsch4 = 0x04,
        #[doc = "PRS Channel 5 selected."]
        Prsch5 = 0x05,
        #[doc = "PRS Channel 6 selected."]
        Prsch6 = 0x06,
        #[doc = "PRS Channel 7 selected."]
        Prsch7 = 0x07,
    }
    impl Tsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Tsel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Tsel {
        #[inline(always)]
        fn from(val: u8) -> Tsel {
            Tsel::from_bits(val)
        }
    }
    impl From<Tsel> for u8 {
        #[inline(always)]
        fn from(val: Tsel) -> u8 {
            Tsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Txbil {
        #[doc = "TXBL and the TXBL interrupt flag are set when the transmit buffer becomes empty. TXBL is cleared when the buffer becomes nonempty."]
        Empty = 0x0,
        #[doc = "TXBL and TXBLIF are set when the transmit buffer goes from full to half-full or empty. TXBL is cleared when the buffer becomes full."]
        Halffull = 0x01,
    }
    impl Txbil {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Txbil {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Txbil {
        #[inline(always)]
        fn from(val: u8) -> Txbil {
            Txbil::from_bits(val)
        }
    }
    impl From<Txbil> for u8 {
        #[inline(always)]
        fn from(val: Txbil) -> u8 {
            Txbil::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Txdelay {
        #[doc = "Frames are transmitted immediately."]
        None = 0x0,
        #[doc = "Transmission of new frames are delayed by a single baud period."]
        Single = 0x01,
        #[doc = "Transmission of new frames are delayed by two baud periods."]
        Double = 0x02,
        #[doc = "Transmission of new frames are delayed by three baud periods."]
        Triple = 0x03,
    }
    impl Txdelay {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Txdelay {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Txdelay {
        #[inline(always)]
        fn from(val: u8) -> Txdelay {
            Txdelay::from_bits(val)
        }
    }
    impl From<Txdelay> for u8 {
        #[inline(always)]
        fn from(val: Txdelay) -> u8 {
            Txdelay::to_bits(val)
        }
    }
}
