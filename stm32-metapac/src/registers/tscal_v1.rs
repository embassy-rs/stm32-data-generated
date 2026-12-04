
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Tscal",
        extends: None,
        description: Some("Temperature Sensor Factory Calibration"),
        items: &[BlockItem {
            name: "data",
            description: Some(
                "Factory calibration value (raw halfword; only the low bits matching the ADC resolution are valid, upper bits must be masked)",
            ),
            array: None,
            byte_offset: 0x0,
            inner: BlockItemInner::Register(Register {
                access: Access::Read,
                bit_size: 16,
                fieldset: None,
            }),
        }],
    }],
    fieldsets: &[],
    enums: &[],
};
