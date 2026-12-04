
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Uid",
        extends: None,
        description: Some("Device Factory programmed 96-bit unique device identifier"),
        items: &[BlockItem {
            name: "uid",
            description: Some("Factory programmed 96-bit unique device identifier (3 words)"),
            array: Some(Array::Cursed(CursedArray { offsets: &[0, 4, 20] })),
            byte_offset: 0x0,
            inner: BlockItemInner::Register(Register {
                access: Access::Read,
                bit_size: 32,
                fieldset: None,
            }),
        }],
    }],
    fieldsets: &[],
    enums: &[],
};
