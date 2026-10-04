#[doc = "Cortex-M ROM table peripheral ID registers (ROMTABLE). They hold the chip family and the chip revision. Read-only. Source - efm32gg_romtable.h (Zlib)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Romtable {
    ptr: *mut u8,
}
unsafe impl Send for Romtable {}
unsafe impl Sync for Romtable {}
impl Romtable {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "JEP106 bank."]
    #[inline(always)]
    pub const fn pid4(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Unused."]
    #[inline(always)]
    pub const fn pid5(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Unused."]
    #[inline(always)]
    pub const fn pid6(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Unused."]
    #[inline(always)]
    pub const fn pid7(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Chip family LSB and chip major revision."]
    #[inline(always)]
    pub const fn pid0(self) -> crate::common::Reg<regs::Pid0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "JEP106 number and chip family MSB."]
    #[inline(always)]
    pub const fn pid1(self) -> crate::common::Reg<regs::Pid1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Chip minor revision MSB, JEP106 present and JEP106 number."]
    #[inline(always)]
    pub const fn pid2(self) -> crate::common::Reg<regs::Pid2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Chip minor revision LSB."]
    #[inline(always)]
    pub const fn pid3(self) -> crate::common::Reg<regs::Pid3, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Unused."]
    #[inline(always)]
    pub const fn cid0(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
}
pub mod regs {
    #[doc = "Chip family LSB and chip major revision."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid0(pub u32);
    impl Pid0 {
        #[doc = "Chip major revision."]
        #[must_use]
        #[inline(always)]
        pub const fn revmajor(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Chip major revision."]
        #[inline(always)]
        pub const fn set_revmajor(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Bits 1:0 of the chip family."]
        #[must_use]
        #[inline(always)]
        pub const fn familylsb(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x03;
            val as u8
        }
        #[doc = "Bits 1:0 of the chip family."]
        #[inline(always)]
        pub const fn set_familylsb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val as u32) & 0x03) << 6usize);
        }
    }
    impl Default for Pid0 {
        #[inline(always)]
        fn default() -> Pid0 {
            Pid0(0)
        }
    }
    impl core::fmt::Debug for Pid0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pid0")
                .field("revmajor", &self.revmajor())
                .field("familylsb", &self.familylsb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pid0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pid0 {{ revmajor: {=u8:?}, familylsb: {=u8:?} }}",
                self.revmajor(),
                self.familylsb()
            )
        }
    }
    #[doc = "JEP106 number and chip family MSB."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid1(pub u32);
    impl Pid1 {
        #[doc = "Bits 5:2 of the chip family."]
        #[must_use]
        #[inline(always)]
        pub const fn familymsb(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Bits 5:2 of the chip family."]
        #[inline(always)]
        pub const fn set_familymsb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for Pid1 {
        #[inline(always)]
        fn default() -> Pid1 {
            Pid1(0)
        }
    }
    impl core::fmt::Debug for Pid1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pid1").field("familymsb", &self.familymsb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pid1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Pid1 {{ familymsb: {=u8:?} }}", self.familymsb())
        }
    }
    #[doc = "Chip minor revision MSB, JEP106 present and JEP106 number."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid2(pub u32);
    impl Pid2 {
        #[doc = "Bits 7:4 of the chip minor revision."]
        #[must_use]
        #[inline(always)]
        pub const fn revminormsb(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Bits 7:4 of the chip minor revision."]
        #[inline(always)]
        pub const fn set_revminormsb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Pid2 {
        #[inline(always)]
        fn default() -> Pid2 {
            Pid2(0)
        }
    }
    impl core::fmt::Debug for Pid2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pid2")
                .field("revminormsb", &self.revminormsb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pid2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Pid2 {{ revminormsb: {=u8:?} }}", self.revminormsb())
        }
    }
    #[doc = "Chip minor revision LSB."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pid3(pub u32);
    impl Pid3 {
        #[doc = "Bits 3:0 of the chip minor revision."]
        #[must_use]
        #[inline(always)]
        pub const fn revminorlsb(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Bits 3:0 of the chip minor revision."]
        #[inline(always)]
        pub const fn set_revminorlsb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Pid3 {
        #[inline(always)]
        fn default() -> Pid3 {
            Pid3(0)
        }
    }
    impl core::fmt::Debug for Pid3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pid3")
                .field("revminorlsb", &self.revminorlsb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pid3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Pid3 {{ revminorlsb: {=u8:?} }}", self.revminorlsb())
        }
    }
}
