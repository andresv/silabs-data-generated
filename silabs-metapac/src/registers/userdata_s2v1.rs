use crate::metadata::ir::*;

pub static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Userdata",
        extends: None,
        description: Some(
            "User data flash page (USERDATA). It holds the manufacturing tokens. Read-only. The base is USERDATA_BASE of the device header (Zlib). The token offsets and sizes are from sl_token_manager_manufacturing.h (Zlib). The validity rules are from sl_clock_manager_init_hal_s2.c (Zlib). Each token is a register of its own size (8 or 16 bits), not a 32-bit register. Erased flash reads all ones, so a token that was not programmed reads 0xFF or 0xFFFF. Only the tokens that the HAL reads are here.",
        ),
        items: &[
            BlockItem {
                name: "mfg_lfxo_tune",
                description: Some(
                    "MFG_LFXO_TUNE token (1 byte). LFXO capacitor tune. The value is valid when it is 0x7F or less.",
                ),
                array: None,
                byte_offset: 156,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 8,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "mfg_ctune",
                description: Some("MFG_CTUNE token (2 bytes). HFXO CTUNE. The value is valid when it is 0xFF or less."),
                array: None,
                byte_offset: 256,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 16,
                    fieldset: None,
                }),
            },
        ],
    }],
    fieldsets: &[],
    enums: &[],
};
