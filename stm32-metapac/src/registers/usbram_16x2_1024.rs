
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Usbram",
        extends: None,
        description: Some("USB packet memory (PMA), 1024 bytes, two 16-bit half-words per 32-bit word"),
        items: &[BlockItem {
            name: "mem",
            description: Some("USB packet memory (PMA), 1024 bytes, two 16-bit half-words per 32-bit word"),
            array: Some(Array::Regular(RegularArray { len: 512, stride: 2 })),
            byte_offset: 0x0,
            inner: BlockItemInner::Register(Register {
                access: Access::ReadWrite,
                bit_size: 16,
                fieldset: None,
            }),
        }],
    }],
    fieldsets: &[],
    enums: &[],
};
