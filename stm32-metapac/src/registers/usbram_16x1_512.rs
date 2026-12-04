
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Usbram",
        extends: None,
        description: Some(
            "USB packet memory (PMA), 512 bytes, one 16-bit half-word per 32-bit APB word (element n is PMA bytes 2n..2n+1, APB offset = 2 x PMA address)",
        ),
        items: &[BlockItem {
            name: "mem",
            description: Some(
                "USB packet memory (PMA), 512 bytes, one 16-bit half-word per 32-bit APB word (element n is PMA bytes 2n..2n+1, APB offset = 2 x PMA address)",
            ),
            array: Some(Array::Regular(RegularArray { len: 256, stride: 4 })),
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
