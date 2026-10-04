use crate::metadata::ir::*;

pub static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Romtable",
        extends: None,
        description: Some(
            "Cortex-M ROM table peripheral ID registers (ROMTABLE). They hold the chip family and the chip revision. Read-only. Source - efm32gg_romtable.h (Zlib).",
        ),
        items: &[
            BlockItem {
                name: "pid4",
                description: Some("JEP106 bank."),
                array: None,
                byte_offset: 0,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "pid5",
                description: Some("Unused."),
                array: None,
                byte_offset: 4,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "pid6",
                description: Some("Unused."),
                array: None,
                byte_offset: 8,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "pid7",
                description: Some("Unused."),
                array: None,
                byte_offset: 12,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "pid0",
                description: Some("Chip family LSB and chip major revision."),
                array: None,
                byte_offset: 16,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Pid0"),
                }),
            },
            BlockItem {
                name: "pid1",
                description: Some("JEP106 number and chip family MSB."),
                array: None,
                byte_offset: 20,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Pid1"),
                }),
            },
            BlockItem {
                name: "pid2",
                description: Some("Chip minor revision MSB, JEP106 present and JEP106 number."),
                array: None,
                byte_offset: 24,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Pid2"),
                }),
            },
            BlockItem {
                name: "pid3",
                description: Some("Chip minor revision LSB."),
                array: None,
                byte_offset: 28,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Pid3"),
                }),
            },
            BlockItem {
                name: "cid0",
                description: Some("Unused."),
                array: None,
                byte_offset: 32,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Pid0",
            extends: None,
            description: Some("Chip family LSB and chip major revision."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "revmajor",
                    description: Some("Chip major revision."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 6,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "familylsb",
                    description: Some("Bits 1:0 of the chip family."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 6 }),
                    bit_size: 2,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Pid1",
            extends: None,
            description: Some("JEP106 number and chip family MSB."),
            bit_size: 32,
            fields: &[Field {
                name: "familymsb",
                description: Some("Bits 5:2 of the chip family."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 4,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Pid2",
            extends: None,
            description: Some("Chip minor revision MSB, JEP106 present and JEP106 number."),
            bit_size: 32,
            fields: &[Field {
                name: "revminormsb",
                description: Some("Bits 7:4 of the chip minor revision."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                bit_size: 4,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Pid3",
            extends: None,
            description: Some("Chip minor revision LSB."),
            bit_size: 32,
            fields: &[Field {
                name: "revminorlsb",
                description: Some("Bits 3:0 of the chip minor revision."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                bit_size: 4,
                array: None,
                enumm: None,
            }],
        },
    ],
    enums: &[],
};
