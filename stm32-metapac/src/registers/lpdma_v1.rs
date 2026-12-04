
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[
        Block {
            name: "Channel",
            extends: None,
            description: None,
            items: &[
                BlockItem {
                    name: "lbar",
                    description: Some("LPDMA channel x linked-list base address register"),
                    array: None,
                    byte_offset: 0x0,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("ChLbar"),
                    }),
                },
                BlockItem {
                    name: "fcr",
                    description: Some("LPDMA channel x flag clear register"),
                    array: None,
                    byte_offset: 0xc,
                    inner: BlockItemInner::Register(Register {
                        access: Access::Write,
                        bit_size: 32,
                        fieldset: Some("ChFcr"),
                    }),
                },
                BlockItem {
                    name: "sr",
                    description: Some("LPDMA channel x status register"),
                    array: None,
                    byte_offset: 0x10,
                    inner: BlockItemInner::Register(Register {
                        access: Access::Read,
                        bit_size: 32,
                        fieldset: Some("ChSr"),
                    }),
                },
                BlockItem {
                    name: "cr",
                    description: Some("LPDMA channel x control register"),
                    array: None,
                    byte_offset: 0x14,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("ChCr"),
                    }),
                },
                BlockItem {
                    name: "tr1",
                    description: Some("LPDMA channel x transfer register 1"),
                    array: None,
                    byte_offset: 0x40,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("ChTr1"),
                    }),
                },
                BlockItem {
                    name: "tr2",
                    description: Some("LPDMA channel x transfer register 2"),
                    array: None,
                    byte_offset: 0x44,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("ChTr2"),
                    }),
                },
                BlockItem {
                    name: "br1",
                    description: Some("LPDMA channel x block register 1"),
                    array: None,
                    byte_offset: 0x48,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("ChBr1"),
                    }),
                },
                BlockItem {
                    name: "sar",
                    description: Some("LPDMA channel x source address register"),
                    array: None,
                    byte_offset: 0x4c,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: None,
                    }),
                },
                BlockItem {
                    name: "dar",
                    description: Some("LPDMA channel x destination address register"),
                    array: None,
                    byte_offset: 0x50,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: None,
                    }),
                },
                BlockItem {
                    name: "llr",
                    description: Some("LPDMA channel x linked-list address register"),
                    array: None,
                    byte_offset: 0x7c,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("ChLlr"),
                    }),
                },
            ],
        },
        Block {
            name: "Lpdma",
            extends: None,
            description: Some("LPDMA"),
            items: &[
                BlockItem {
                    name: "seccfgr",
                    description: Some("LPDMA secure configuration register (not on STM32C5)"),
                    array: None,
                    byte_offset: 0x0,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Seccfgr"),
                    }),
                },
                BlockItem {
                    name: "privcfgr",
                    description: Some("LPDMA privileged configuration register"),
                    array: None,
                    byte_offset: 0x4,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Privcfgr"),
                    }),
                },
                BlockItem {
                    name: "rcfglockr",
                    description: Some("LPDMA configuration lock register"),
                    array: None,
                    byte_offset: 0x8,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Rcfglockr"),
                    }),
                },
                BlockItem {
                    name: "misr",
                    description: Some(
                        "LPDMA nonsecure masked interrupt status register (masked interrupt status register on STM32C5)",
                    ),
                    array: None,
                    byte_offset: 0xc,
                    inner: BlockItemInner::Register(Register {
                        access: Access::Read,
                        bit_size: 32,
                        fieldset: Some("Misr"),
                    }),
                },
                BlockItem {
                    name: "smisr",
                    description: Some("LPDMA secure masked interrupt status register (not on STM32C5)"),
                    array: None,
                    byte_offset: 0x10,
                    inner: BlockItemInner::Register(Register {
                        access: Access::Read,
                        bit_size: 32,
                        fieldset: Some("Misr"),
                    }),
                },
                BlockItem {
                    name: "ch",
                    description: Some("LPDMA channels (4 on STM32U5, up to 8 on STM32WBA2 and STM32C5)"),
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 128 })),
                    byte_offset: 0x50,
                    inner: BlockItemInner::Block(BlockItemBlock { block: "Channel" }),
                },
            ],
        },
    ],
    fieldsets: &[
        FieldSet {
            name: "ChBr1",
            extends: None,
            description: Some("LPDMA channel x block register 1"),
            bit_size: 32,
            fields: &[Field {
                name: "bndt",
                description: Some(
                    "block number of data bytes to transfer from the source. Block size transferred from the source. When the channel is enabled, this field becomes read-only and is decremented, indicating the remaining number of data items in the current source block to be transferred. BNDT[15:0] is programmed in number of bytes, maximum source block size is 64 Kbytes -1. Once the last data transfer is completed (BNDT[15:0] = 0): - if CH[x].LLR.UB1 = 1, this field is updated by the LLI in the memory. - if CH[x].LLR.UB1 = 0 and if there is at least one not null Uxx update bit, this field is internally restored to the programmed value. - if all CH[x].LLR.Uxx = 0 and if CH[x].LLR.LA[15:0] ≠ 0, this field is internally restored to the programmed value (infinite/continuous last LLI). - if CH[x].LLR = 0, this field is kept as zero following the last LLI data transfer. Note: A non-null source block size must be a multiple of the source data width (BNDT[2:0] versus CH[x].TR1.SDW_LOG2[1:0]). Else a user setting error is reported and no transfer is issued.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 16,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "ChCr",
            extends: None,
            description: Some("LPDMA channel x control register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "en",
                    description: Some(
                        "enable. Writing 1 into the field RESET (bit 1) causes the hardware to de-assert this bit, whatever is written into this bit 0. Else: this bit is de-asserted by hardware when there is a transfer error (master bus error or user setting error) or when there is a channel transfer complete (channel ready to be configured, e.g. if LSM=1 at the end of a single execution of the LLI). Else, this bit can be asserted by software. Writing 0 into this EN bit is ignored.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "reset",
                    description: Some(
                        "reset. This bit is write only. Writing 0 has no impact. Writing 1 implies the reset of the following: the channel internal state, SUSP and EN bits (whatever is written receptively in bit 2 and bit 0). The reset is effective when the channel is in steady state, meaning one of the following: - active channel in suspended state (CH[x].SR.SUSPF = 1 and CH[x].SR.IDLEF = CH[x].CR.EN = 1). - channel in disabled state (CH[x].SR.IDLEF = 1 and CH[x].CR.EN = 0). After writing a RESET, to continue using this channel, the user must explicitly reconfigure the channel including the hardware-modified configuration registers (CH[x].BR1, CH[x].SAR and CH[x].DAR) before enabling again the channel.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "susp",
                    description: Some(
                        "suspend. Writing 1 into the field RESET (bit 1) causes the hardware to de-assert this bit, whatever is written into this bit 2. Else: Software must write 1 in order to suspend an active channel i.e. a channel with an on-going LPDMA transfer over its master ports. The software must write 0 in order to resume a suspended channel.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tcie",
                    description: Some("transfer complete interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "htie",
                    description: Some("half transfer complete interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dteie",
                    description: Some("data transfer error interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "uleie",
                    description: Some("update link transfer error interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "useie",
                    description: Some("user setting error interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "suspie",
                    description: Some("completed suspension interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 13 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "toie",
                    description: Some("trigger overrun interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "lsm",
                    description: Some(
                        "Link step mode. First the block transfer is executed as defined by the current internal register file until CH[x].BR1.BNDT[15:0] = 0. Secondly the next linked-list data structure is conditionally uploaded from memory as defined by CH[x].LLR. Then channel execution is completed. Note: This bit must be written when EN=0. This bit is read-only when EN=1.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Lsm"),
                },
                Field {
                    name: "prio",
                    description: Some(
                        "priority level of the channel x LPDMA transfer versus others. Note: This bit must be written when EN = 0. This bit is read-only when EN = 1.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 22 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Prio"),
                },
            ],
        },
        FieldSet {
            name: "ChFcr",
            extends: None,
            description: Some("LPDMA channel x flag clear register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tcf",
                    description: Some("transfer complete flag clear"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "htf",
                    description: Some("half transfer flag clear"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dtef",
                    description: Some("data transfer error flag clear"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ulef",
                    description: Some("update link transfer error flag clear"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "usef",
                    description: Some("user setting error flag clear"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "suspf",
                    description: Some("completed suspension flag clear"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 13 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tof",
                    description: Some("trigger overrun flag clear"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "ChLbar",
            extends: None,
            description: Some("LPDMA channel x linked-list base address register"),
            bit_size: 32,
            fields: &[Field {
                name: "lba",
                description: Some("linked-list base address of LPDMA channel x"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                bit_size: 16,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "ChLlr",
            extends: None,
            description: Some("LPDMA channel x linked-list address register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "la",
                    description: Some(
                        "pointer (16-bit low-significant address) to the next linked-list data structure. If UT1 = UT2 = UB1 = USA = UDA = ULL = 0 and if LA[15:2] = 0, the current LLI is the last one. The channel transfer is completed without any update of the linked-list LPDMA register file. Else, this field is the pointer to the memory address offset from which the next linked-list data structure is automatically fetched from, once the data transfer is completed, in order to conditionally update the linked-list LPDMA internal register file (CH[x].TR1, CH[x].TR2, CH[x].BR1, CH[x].SAR, CH[x].DAR and CH[x].LLR). Note: The user must program the pointer to be 32-bit aligned. The two low-significant bits are write ignored.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 14,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ull",
                    description: Some(
                        "Update CH[x].LLR register from memory. This bit is used to control the update of CH[x].LLR from the memory during the link transfer.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "uda",
                    description: Some(
                        "Update CH[x].DAR register from memory. This bit is used to control the update of CH[x].DAR from the memory during the link transfer.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 27 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "usa",
                    description: Some(
                        "update CH[x].SAR from memory. This bit controls the update of CH[x].SAR from the memory during the link transfer.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 28 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ub1",
                    description: Some(
                        "Update CH[x].BR1 from memory. This bit controls the update of CH[x].BR1 from the memory during the link transfer. If UB1 = 0 and if CH[x].LLR ≠ 0, the linked-list is not completed. CH[x].BR1.BNDT[15:0] is then restored to the programmed value after data transfer is completed and before the link transfer.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 29 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ut2",
                    description: Some(
                        "Update CH[x].TR2 from memory. This bit controls the update of CH[x].TR2 from the memory during the link transfer.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ut1",
                    description: Some(
                        "Update CH[x].TR1 from memory. This bit controls the update of CH[x].TR1 from the memory during the link transfer.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "ChSr",
            extends: None,
            description: Some("LPDMA channel x status register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "idlef",
                    description: Some(
                        "idle flag. This idle flag is de-asserted by hardware when the channel is enabled (CH[x].CR.EN = 1) with a valid channel configuration (no USEF to be immediately reported). This idle flag is asserted after hard reset or by hardware when the channel is back in idle state (in suspended or disabled state).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tcf",
                    description: Some(
                        "transfer complete flag. A transfer complete event is either a block transfer complete, a LLI transfer complete including the upload of the next LLI if any, or the full linked-list completion, depending on the transfer complete event mode (CH[x].TR2.TCEM[1:0]).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "htf",
                    description: Some(
                        "half transfer flag. A half-transfer event is a half-block transfer that occurs when half of the bytes of the source block size (rounded-up integer of CH[x].BR1.BNDT[15:0]/2) has been transferred to the destination.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dtef",
                    description: Some("data transfer error flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ulef",
                    description: Some("update link transfer error flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "usef",
                    description: Some("user setting error flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "suspf",
                    description: Some("completed suspension flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 13 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tof",
                    description: Some("trigger overrun flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "ChTr1",
            extends: None,
            description: Some("LPDMA channel x transfer register 1"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "sdw",
                    description: Some(
                        "binary logarithm of the source data width of a single in bytes. Note: Setting a 8-byte data width causes a user setting error to be reported and no transfer is issued. A source block size must be a multiple of the source data width (CH[x].BR1.BNDT[2:0] versus SDW_LOG2[1:0]). Otherwise, a user setting error is reported and no transfer is issued. A source single transfer must have an aligned address with its data width (start address CH[x].SAR[2:0] versus SDW_LOG2[1:0]). Otherwise, a user setting error is reported and none transfer is issued.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Dw"),
                },
                Field {
                    name: "sinc",
                    description: Some(
                        "source incrementing single. The source address, pointed by CH[x].SAR, is kept constant after a single transfer or is incremented by the offset value corresponding to a contiguous data after a single transfer.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pam",
                    description: Some(
                        "padding/alignment mode. If DDW_LOG2[1:0] = SDW_LOG2[1:0], this bit is ignored. Else, it selects padding (zero- or sign-extension) when the destination data width is higher than the source data width, or truncation (left or right) when it is lower.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pam"),
                },
                Field {
                    name: "ssec",
                    description: Some(
                        "security attribute of the LPDMA transfer from the source (not on STM32C5). If SECCFGR.SECx = 1 and the access is secure: This is a secure register bit. This bit can only be read by a secure software. This bit must be written by a secure software when SECCFGR.SECx =1 . A secure write is ignored when SECCFGR.SECx = 0. When SECCFGR.SECx is de-asserted, this SSEC bit is also de-asserted by hardware (on a secure reconfiguration of the channel as non-secure), and the LPDMA transfer from the source is non-secure.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 15 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ddw",
                    description: Some(
                        "binary logarithm of the destination data width of a single, in bytes. Note: Setting a 8-byte data width causes a user setting error to be reported and none transfer is issued. A destination single transfer must have an aligned address with its data width (start address CH[x].DAR[2:0] versus DDW_LOG2[1:0]). Otherwise a user setting error is reported and no transfer is issued.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Dw"),
                },
                Field {
                    name: "dinc",
                    description: Some(
                        "destination incrementing single. The destination address, pointed by CH[x].DAR, is kept constant after a single transfer, or is incremented by the offset value corresponding to a contiguous data after a single transfer.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 19 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dsec",
                    description: Some(
                        "security attribute of the LPDMA transfer to the destination (not on STM32C5). If SECCFGR.SECx = 1 and the access is secure: This is a secure register bit. This bit can only be read by a secure software. This bit must be written by a secure software when SECCFGR.SECx = 1. A secure write is ignored when SECCFGR.SECx = 0. When SECCFGR.SECx is de-asserted, this DSEC bit is also de-asserted by hardware (on a secure reconfiguration of the channel as non-secure), and the LPDMA transfer to the destination is non-secure.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "ChTr2",
            extends: None,
            description: Some("LPDMA channel x transfer register 2"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "reqsel",
                    description: Some(
                        "LPDMA hardware request selection (REQSEL[4:0] on STM32U5, REQSEL[5:0] on STM32WBA2, REQSEL[6:0] on STM32C5). These bits are ignored if channel x is activated (CH[x].CR.EN asserted) with SWREQ = 1 (software request for a memory-to-memory transfer). The user must not assign a same input hardware request (same REQSEL value) to different active LPDMA channels (CH[x].CR.EN = 1 and CH[x].TR2.SWREQ = 0 for these channels). LPDMA is not intended to hardware support the case of simultaneous enabled channels incorrectly configured with a same hardware peripheral request signal, and there is no user setting error reporting.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 7,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "swreq",
                    description: Some(
                        "software request. This bit is internally taken into account when CH[x].CR.EN is asserted.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Swreq"),
                },
                Field {
                    name: "breq",
                    description: Some(
                        "Block hardware request. If the channel x is activated (CH[x].CR.EN asserted) with SWREQ = 1 (software request for a memory-to-memory transfer), this bit is ignored.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Breq"),
                },
                Field {
                    name: "pfreq",
                    description: Some(
                        "Hardware request in peripheral flow control mode. 0 = the block transfer completion is controlled by LPDMA (CH[x].BR1.BNDT), 1 = the block transfer can be early completed by the peripheral itself. Ignored if SWREQ = 1. Only on STM32C5, and only on the channels implemented with peripheral early termination (otherwise reserved).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "trigm",
                    description: Some(
                        "trigger mode. These bits define the transfer granularity for its conditioning by the trigger. If the channel x is enabled (CH[x].CR.EN asserted) with TRIGPOL[1:0] = 00 or 11, these TRIGM[1:0] bits are ignored. Else, a LPDMA transfer is conditioned by at least one trigger hit. The LPDMA monitoring of a trigger for channel x is started when the channel is enabled/loaded with a new active trigger configuration: rising or falling edge on a selected trigger (TRIGPOL[1:0] = 01 or respectively TRIGPOL[1:0] = 10). The monitoring of this trigger is kept active during the triggered and uncompleted (data or link) transfer; and if a new trigger is detected then, this hit is internally memorized to grant the next transfer, as long as the defined rising or falling edge is not modified, and the TRIGSEL is not modified, and the channel is enabled. Transferring a next LLIn+1 that updates the CH[x].TR2 with a new value for any of TRIGSEL or TRIGPOL[1:0], resets the monitoring, trashing the memorized hit of the formerly defined LLIn trigger. After a first new trigger hitn+1 is memorized, if another second trigger hitn+2 is detected and if the hitn triggered transfer is still not completed, hitn+2 is lost and not memorized. A trigger overrun flag is reported (CH[x].SR.TOF =1 ), and an interrupt is generated if enabled (CH[x].CR.TOIE = 1). The channel is not automatically disabled by hardware due to a trigger overrun.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Trigm"),
                },
                Field {
                    name: "trigsel",
                    description: Some(
                        "trigger event input selection (TRIGSEL[4:0] on STM32U5 and STM32WBA2, TRIGSEL[5:0] on STM32C5). These bits select the trigger event input of the LPDMA transfer, with an active trigger event if TRIGPOL[1:0] ≠ 00.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 6,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "trigpol",
                    description: Some(
                        "trigger event polarity. These bits define the polarity of the selected trigger event input defined by TRIGSEL.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Trigpol"),
                },
                Field {
                    name: "tcem",
                    description: Some(
                        "transfer complete event mode. These bits define the transfer granularity for the transfer complete and half transfer complete events generation. Note: If the initial LLI0 data transfer is null/void (directly programmed by the internal register file with CH[x].BR1.BNDT[15:0] = 0), then neither the complete transfer event nor the half transfer event is generated in block mode; in LLI mode the half transfer event is not generated, and the transfer complete event is generated when is completed the loading of the LLI1.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Tcem"),
                },
            ],
        },
        FieldSet {
            name: "Misr",
            extends: None,
            description: Some("LPDMA (secure / nonsecure) masked interrupt status register"),
            bit_size: 32,
            fields: &[Field {
                name: "mis",
                description: Some("masked interrupt status of channel x"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Privcfgr",
            extends: None,
            description: Some("LPDMA privileged configuration register"),
            bit_size: 32,
            fields: &[Field {
                name: "priv_",
                description: Some("privileged state of channel x"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Rcfglockr",
            extends: None,
            description: Some("LPDMA configuration lock register"),
            bit_size: 32,
            fields: &[Field {
                name: "lock",
                description: Some("lock the configuration of SECx and PRIVx (channel x), until a global reset"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Seccfgr",
            extends: None,
            description: Some("LPDMA secure configuration register"),
            bit_size: 32,
            fields: &[Field {
                name: "sec",
                description: Some("secure state of channel x"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                enumm: None,
            }],
        },
    ],
    enums: &[
        Enum {
            name: "Breq",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Block",
                    description: Some(
                        "the selected hardware request is driven by a peripheral with a hardware request/acknowledge protocol at a block level.",
                    ),
                    value: 1,
                },
                EnumVariant {
                    name: "Burst",
                    description: Some(
                        "the selected hardware request is driven by a peripheral with a hardware request/acknowledge protocol at a single level (LPDMA has no bursts; named Burst for consistency with GPDMA).",
                    ),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Dw",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Byte",
                    description: Some("byte"),
                    value: 0,
                },
                EnumVariant {
                    name: "HalfWord",
                    description: Some("half-word (2 bytes)"),
                    value: 1,
                },
                EnumVariant {
                    name: "Word",
                    description: Some("word (4 bytes)"),
                    value: 2,
                },
            ],
        },
        Enum {
            name: "Lsm",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "LinkStep",
                    description: Some("channel executed once for the current LLI"),
                    value: 1,
                },
                EnumVariant {
                    name: "RunToCompletion",
                    description: Some(
                        "channel executed for the full linked-list and completed at the end of the last LLI (CH[x].LLR = 0). The 16 low-significant bits of the link address are null (LA[15:0] = 0) and all the update bits are null (UT1 = UB1 = UT2 = USA = UDA = ULL = 0). Then CH[x].BR1.BNDT[15:0] = 0.",
                    ),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Pam",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "SignExtendOrRightTruncate",
                    description: Some(
                        "If destination is wider: source data is transferred as right aligned, sign extended up to the destination data width\nIf source is wider: source data is transferred as left-aligned, right-truncated down to the destination data width",
                    ),
                    value: 1,
                },
                EnumVariant {
                    name: "ZeroExtendOrLeftTruncate",
                    description: Some(
                        "If destination is wider: source data is transferred as right aligned, padded with 0s up to the destination data width\nIf source is wider: source data is transferred as right aligned, left-truncated down to the destination data width",
                    ),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Prio",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "High",
                    description: Some("high priority"),
                    value: 3,
                },
                EnumVariant {
                    name: "LowWithHighWeight",
                    description: Some("low priority, high weight"),
                    value: 2,
                },
                EnumVariant {
                    name: "LowWithLowWeight",
                    description: Some("low priority, low weight"),
                    value: 0,
                },
                EnumVariant {
                    name: "LowWithMidWeight",
                    description: Some("low priority, mid weight"),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "Swreq",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Hardware",
                    description: Some(
                        "no software request. The selected hardware request REQSEL is taken into account.",
                    ),
                    value: 0,
                },
                EnumVariant {
                    name: "Software",
                    description: Some(
                        "software request for a memory-to-memory transfer. The default selected hardware request as per REQSEL is ignored.",
                    ),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "Tcem",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "EachBlock",
                    description: Some(
                        "at block level (when CH[x].BR1.BNDT[15:0] = 0): the complete (and the half) transfer event is generated at the (respectively half of the) end of a block.",
                    ),
                    value: 0,
                },
                EnumVariant {
                    name: "EachBlockAlt",
                    description: Some("same as 00"),
                    value: 1,
                },
                EnumVariant {
                    name: "EachLinkedListItem",
                    description: Some(
                        "at LLI level: the complete transfer event is generated at the end of the LLI transfer, including the update of the LLI if any. The half transfer event is generated at the half of the LLI data transfer (the LLI data transfer being a block transfer), if any data transfer.",
                    ),
                    value: 2,
                },
                EnumVariant {
                    name: "LastLinkedListItem",
                    description: Some(
                        "at channel level: the complete transfer event is generated at the end of the last LLI transfer. The half transfer event is generated at the half of the data transfer of the last LLI. The last LLI updates the link address CH[x].LLR.LA[15:2] to zero and clears all the CH[x].LLR update bits (UT1, UT2, UB1, USA, UDA and ULL). If the channel transfer is continuous/infinite, no event is generated.",
                    ),
                    value: 3,
                },
            ],
        },
        Enum {
            name: "Trigm",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Block",
                    description: Some(
                        "at block level: the first single read of each block transfer is conditioned by one hit trigger.",
                    ),
                    value: 0,
                },
                EnumVariant {
                    name: "BlockAlt",
                    description: Some("same as 00"),
                    value: 1,
                },
                EnumVariant {
                    name: "Burst",
                    description: Some(
                        "at programmed single level: each programmed single read is conditioned by one hit trigger (LPDMA has no bursts; named Burst for consistency with GPDMA).",
                    ),
                    value: 3,
                },
                EnumVariant {
                    name: "LinkedListItem",
                    description: Some(
                        "at link level: a LLI link transfer is conditioned by one hit trigger. The LLI data transfer (if any) is not conditioned.",
                    ),
                    value: 2,
                },
            ],
        },
        Enum {
            name: "Trigpol",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "FallingEdge",
                    description: Some("trigger on the falling edge"),
                    value: 2,
                },
                EnumVariant {
                    name: "None",
                    description: Some("no trigger (masked trigger event)"),
                    value: 0,
                },
                EnumVariant {
                    name: "NoneAlt",
                    description: Some("same as 00"),
                    value: 3,
                },
                EnumVariant {
                    name: "RisingEdge",
                    description: Some("trigger on the rising edge"),
                    value: 1,
                },
            ],
        },
    ],
};
