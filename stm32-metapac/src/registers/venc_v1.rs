
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Venc",
        extends: None,
        description: Some("Video encoder."),
        items: &[BlockItem {
            name: "swreg",
            description: Some(
                "VENC software register x (meaning per index, see RM0486 VENC_SWREGx). Indices 4, 160-230, 234-235, 239-255, 292-293, 445-448 and 450-496 are reserved. SWREG63 and SWREG296 are read-only, SWREG96-159 are write-only.",
            ),
            array: Some(Array::Regular(RegularArray { len: 499, stride: 4 })),
            byte_offset: 0x0,
            inner: BlockItemInner::Register(Register {
                access: Access::ReadWrite,
                bit_size: 32,
                fieldset: None,
            }),
        }],
    }],
    fieldsets: &[],
    enums: &[],
};
