#[doc = "User data flash page (USERDATA). It holds the manufacturing tokens. Read-only. The base is USERDATA_BASE of the device header (Zlib). The token offsets and sizes are from sl_token_manager_manufacturing.h (Zlib). The validity rules are from sl_clock_manager_init_hal_s2.c (Zlib). Each token is a register of its own size (8 or 16 bits), not a 32-bit register. Erased flash reads all ones, so a token that was not programmed reads 0xFF or 0xFFFF. Only the tokens that the HAL reads are here."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Userdata {
    ptr: *mut u8,
}
unsafe impl Send for Userdata {}
unsafe impl Sync for Userdata {}
impl Userdata {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MFG_LFXO_TUNE token (1 byte). LFXO capacitor tune. The value is valid when it is 0x7F or less."]
    #[inline(always)]
    pub const fn mfg_lfxo_tune(self) -> crate::common::Reg<u8, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x9cusize) as _) }
    }
    #[doc = "MFG_CTUNE token (2 bytes). HFXO CTUNE. The value is valid when it is 0xFF or less."]
    #[inline(always)]
    pub const fn mfg_ctune(self) -> crate::common::Reg<u16, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
}
