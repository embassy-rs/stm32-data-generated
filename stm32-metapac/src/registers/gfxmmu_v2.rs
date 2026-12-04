
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Gfxmmu",
        extends: None,
        description: Some("GFXMMU."),
        items: &[
            BlockItem {
                name: "cr",
                description: Some("GFXMMU configuration register."),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr"),
                }),
            },
            BlockItem {
                name: "sr",
                description: Some("GFXMMU status register."),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Sr"),
                }),
            },
            BlockItem {
                name: "fcr",
                description: Some("GFXMMU flag clear register."),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::Write,
                    bit_size: 32,
                    fieldset: Some("Fcr"),
                }),
            },
            BlockItem {
                name: "ccr",
                description: Some("GFXMMU cache control register. Not available on STM32U5Fx/5Gx."),
                array: None,
                byte_offset: 0xc,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Ccr"),
                }),
            },
            BlockItem {
                name: "dvr",
                description: Some("GFXMMU default value register."),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Dvr"),
                }),
            },
            BlockItem {
                name: "bcr",
                description: Some("GFXMMU buffer x configuration register."),
                array: Some(Array::Regular(RegularArray { len: 4, stride: 4 })),
                byte_offset: 0x20,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Bcr"),
                }),
            },
            BlockItem {
                name: "lutl",
                description: Some("GFXMMU LUT entry x low."),
                array: Some(Array::Regular(RegularArray { len: 1024, stride: 8 })),
                byte_offset: 0x1000,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lutl"),
                }),
            },
            BlockItem {
                name: "luth",
                description: Some("GFXMMU LUT entry x high."),
                array: Some(Array::Regular(RegularArray { len: 1024, stride: 8 })),
                byte_offset: 0x1004,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Luth"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Bcr",
            extends: None,
            description: Some("GFXMMU buffer configuration register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pbo",
                    description: Some("Physical buffer offset. Offset of the physical buffer."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 19,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pbba",
                    description: Some("Physical buffer base address. Base address MSB of the physical buffer."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 23 }),
                    bit_size: 9,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Ccr",
            extends: None,
            description: Some("GFXMMU cache control register. Not available on STM32U5Fx/5Gx."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "ff",
                    description: Some(
                        "Force flush. When set, the cache entries are flushed. This bit is reset by hardware when the flushing is complete. Write 0 has no effect.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "fi",
                    description: Some(
                        "Force invalidate. When set, the cache entries are invalidated. This bit is reset by hardware when the invalidation is complete. Write 0 has no effect.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cr",
            extends: None,
            description: Some("GFXMMU configuration register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "boie",
                    description: Some(
                        "Buffer overflow interrupt enable. This bit enables the buffer x overflow interrupt.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 4, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "ameie",
                    description: Some(
                        "AHB master error interrupt enable. This bit enables the AHB master error interrupt.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bm",
                    description: Some("192 Block mode. This bit defines the number of blocks per line."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 6 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Bm192"),
                },
                Field {
                    name: "ce",
                    description: Some("Cache enable. This bit enables the cache unit. Not available on STM32U5Fx/5Gx."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cl",
                    description: Some(
                        "Cache lock. This bit lock the cache onto the buffer defined in the CLB field. Not available on STM32U5Fx/5Gx.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "clb",
                    description: Some(
                        "Cache lock buffer. This field select the buffer on which the cache is locked. Not available on STM32U5Fx/5Gx.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Clb"),
                },
                Field {
                    name: "fc",
                    description: Some(
                        "Force caching. This bit force the caching into the cache regardless of the MPU attributes.  The cache must be enable (CE bit set). Not available on STM32U5Fx/5Gx.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pd",
                    description: Some(
                        "Prefetch disable. This bit disables the prefetch of the cache. Not available on STM32U5Fx/5Gx.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "oc",
                    description: Some(
                        "Outter cachability. This bit configure the cachability of an access generated by the GFXMMU cache. Not available on STM32U5Fx/5Gx.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ob",
                    description: Some(
                        "Outter bufferability. This bit configure the bufferability of an access generated by the GFXMMU cache. Not available on STM32U5Fx/5Gx.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ace",
                    description: Some("Address cache enable. Only available on STM32U5Fx/5Gx."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 20 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "aclb",
                    description: Some(
                        "Address cache lock buffer. Selects the buffer on which the address cache is locked. Only available on STM32U5Fx/5Gx.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 21 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Clb"),
                },
            ],
        },
        FieldSet {
            name: "Dvr",
            extends: None,
            description: Some("GFXMMU default value register."),
            bit_size: 32,
            fields: &[Field {
                name: "dv",
                description: Some(
                    "Default value. This field indicates the default 32-bit value which is returned when a master accesses a virtual memory location not physically mapped.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 32,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Fcr",
            extends: None,
            description: Some("GFXMMU flag clear register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cbof",
                    description: Some(
                        "Clear buffer overflow flag. Writing 1 clears the buffer x overflow flag in the GFXMMU_SR register.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 4, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "camef",
                    description: Some(
                        "Clear AHB master error flag. Writing 1 clears the AHB master error flag in the GFXMMU_SR register.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Luth",
            extends: None,
            description: Some("GFXMMU LUT entry high."),
            bit_size: 32,
            fields: &[Field {
                name: "lo",
                description: Some("Line offset. Line offset of line number x (i.e. offset of block 0 of line x)."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                bit_size: 18,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Lutl",
            extends: None,
            description: Some("GFXMMU LUT entry low."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "en",
                    description: Some("Line enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "fvb",
                    description: Some("First Valid Block. Number of the first valid block of line number x."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "lvb",
                    description: Some("Last Valid Block. Number of the last valid block of line number X."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Sr",
            extends: None,
            description: Some("GFXMMU status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "bof",
                    description: Some(
                        "Buffer overflow flag. This bit is set when an overflow occurs during the offset calculation of buffer x. It is cleared by writing 1 to CBOF.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 4, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "amef",
                    description: Some(
                        "AHB master error flag. This bit is set when an AHB error happens during a transaction. It is cleared by writing 1 to CAMEF.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "Bm192",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Blocks192",
                    description: Some("192 blocks per line."),
                    value: 1,
                },
                EnumVariant {
                    name: "Blocks256",
                    description: Some("256 blocks per line."),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Clb",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "LockedOnBuffer0",
                    description: Some("Locked on buffer 0."),
                    value: 0,
                },
                EnumVariant {
                    name: "LockedOnBuffer1",
                    description: Some("Locked on buffer 1."),
                    value: 1,
                },
                EnumVariant {
                    name: "LockedOnBuffer2",
                    description: Some("Locked on buffer 2."),
                    value: 2,
                },
                EnumVariant {
                    name: "LockedOnBuffer3",
                    description: Some("Locked on buffer 3."),
                    value: 3,
                },
            ],
        },
    ],
};
