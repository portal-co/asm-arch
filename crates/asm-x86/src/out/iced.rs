//! iced-x86 binary backend for i686 (`Encoder::new(32)`).

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use portal_pc_asm_common::types::mem::MemorySize;
use portal_pc_asm_common::types::reg::Reg;

use crate::out::arg::{ArgKind, MemArgKind};
use crate::out::{Writer, WriterCore};

/// Placeholder label type for [`IcedWriter`] when no label tracking is needed.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum NoLabel {}

fn reg_to_iced(r: Reg) -> iced_x86::Register {
    // ModRM order: 0=EAX … 7=EDI. iced EAX discriminant is 37.
    let idx = (r.0 as usize) % 8;
    iced_x86::Register::try_from((iced_x86::Register::EAX as usize) + idx)
        .unwrap_or(iced_x86::Register::EAX)
}

fn mem_kind_to_iced(mk: &MemArgKind<ArgKind>) -> IcedOp {
    match mk {
        MemArgKind::NoMem(ArgKind::Reg { reg, size }) => IcedOp::Reg(reg_to_iced(*reg), *size),
        MemArgKind::NoMem(ArgKind::Lit(v)) => IcedOp::Imm(*v),
        MemArgKind::Mem {
            base,
            offset,
            disp,
            size,
            ..
        } => {
            let base_reg = match base {
                ArgKind::Reg { reg, .. } => reg_to_iced(*reg),
                ArgKind::Lit(_) => iced_x86::Register::None,
            };
            let (idx_reg, scale) = match offset {
                Some((ArgKind::Reg { reg, .. }, s)) => (reg_to_iced(*reg), *s),
                _ => (iced_x86::Register::None, 1),
            };
            IcedOp::Mem(
                iced_x86::MemoryOperand::with_base_index_scale_displ_size(
                    base_reg,
                    idx_reg,
                    scale,
                    *disp as i32 as i64,
                    1,
                ),
                *size,
            )
        }
    }
}

enum IcedOp {
    Reg(iced_x86::Register, #[allow(dead_code)] MemorySize),
    Imm(u64),
    Mem(iced_x86::MemoryOperand, #[allow(dead_code)] MemorySize),
}

/// Binary assembler backend for i686 using `iced_x86::Encoder` in 32-bit mode.
pub struct IcedWriter<L = NoLabel> {
    buf: Vec<u8>,
    ip: u64,
    labels: BTreeMap<L, usize>,
}

impl<L> IcedWriter<L> {
    /// Create a new writer. `base_ip` is the virtual address the code will run at.
    pub fn new(base_ip: u64) -> Self {
        Self {
            buf: Vec::new(),
            ip: base_ip,
            labels: BTreeMap::new(),
        }
    }

    /// Return the assembled bytes.
    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    /// Return the assembled bytes and the recorded label→offset map.
    pub fn into_parts(self) -> (Vec<u8>, BTreeMap<L, usize>) {
        (self.buf, self.labels)
    }

    /// Current byte offset (number of bytes assembled so far).
    pub fn offset(&self) -> usize {
        self.buf.len()
    }

    fn encode_instr(&mut self, instr: iced_x86::Instruction) -> Result<(), core::fmt::Error> {
        let mut enc = iced_x86::Encoder::new(32);
        let n = enc
            .encode(&instr, self.ip)
            .unwrap_or_else(|e| panic!("iced encoding error (backend bug): {e}"));
        let bytes = enc.take_buffer();
        self.ip += n as u64;
        self.buf.extend_from_slice(&bytes);
        Ok(())
    }

    fn binop_r32(
        &mut self,
        r_rm: iced_x86::Code,
        rm_r: iced_x86::Code,
        rm_imm: iced_x86::Code,
        dest: &(dyn crate::out::arg::MemArg + '_),
        src: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), core::fmt::Error> {
        let d = mem_kind_to_iced(&dest.concrete_mem_kind());
        let s = mem_kind_to_iced(&src.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => {
                iced_x86::Instruction::with2(r_rm, *dr, *sr)
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Reg(dr, _), IcedOp::Imm(v)) => {
                iced_x86::Instruction::with2(rm_imm, *dr, *v as i32)
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => {
                iced_x86::Instruction::with2(r_rm, *dr, sm.clone())
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => {
                iced_x86::Instruction::with2(rm_r, dm.clone(), *sr)
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Mem(dm, _), IcedOp::Imm(v)) => {
                iced_x86::Instruction::with2(rm_imm, dm.clone(), *v as i32)
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }
}

impl<L, Context> WriterCore<Context> for IcedWriter<L> {
    type Error = core::fmt::Error;

    fn mov(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        dest: &(dyn crate::out::arg::MemArg + '_),
        src: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&dest.concrete_mem_kind());
        let s = mem_kind_to_iced(&src.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => {
                iced_x86::Instruction::with2(iced_x86::Code::Mov_r32_rm32, *dr, *sr)
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Reg(dr, _), IcedOp::Imm(v)) => {
                iced_x86::Instruction::with2(iced_x86::Code::Mov_r32_imm32, *dr, *v as u32)
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => {
                iced_x86::Instruction::with2(iced_x86::Code::Mov_r32_rm32, *dr, sm.clone())
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => {
                iced_x86::Instruction::with2(iced_x86::Code::Mov_rm32_r32, dm.clone(), *sr)
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Mem(dm, _), IcedOp::Imm(v)) => {
                iced_x86::Instruction::with2(iced_x86::Code::Mov_rm32_imm32, dm.clone(), *v as i32)
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn add(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        a: &(dyn crate::out::arg::MemArg + '_),
        b: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        self.binop_r32(
            iced_x86::Code::Add_r32_rm32,
            iced_x86::Code::Add_rm32_r32,
            iced_x86::Code::Add_rm32_imm32,
            a,
            b,
        )
    }

    fn sub(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        a: &(dyn crate::out::arg::MemArg + '_),
        b: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        self.binop_r32(
            iced_x86::Code::Sub_r32_rm32,
            iced_x86::Code::Sub_rm32_r32,
            iced_x86::Code::Sub_rm32_imm32,
            a,
            b,
        )
    }

    fn and(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        a: &(dyn crate::out::arg::MemArg + '_),
        b: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        self.binop_r32(
            iced_x86::Code::And_r32_rm32,
            iced_x86::Code::And_rm32_r32,
            iced_x86::Code::And_rm32_imm32,
            a,
            b,
        )
    }

    fn or(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        a: &(dyn crate::out::arg::MemArg + '_),
        b: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        self.binop_r32(
            iced_x86::Code::Or_r32_rm32,
            iced_x86::Code::Or_rm32_r32,
            iced_x86::Code::Or_rm32_imm32,
            a,
            b,
        )
    }

    fn xor(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        a: &(dyn crate::out::arg::MemArg + '_),
        b: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        self.binop_r32(
            iced_x86::Code::Xor_r32_rm32,
            iced_x86::Code::Xor_rm32_r32,
            iced_x86::Code::Xor_rm32_imm32,
            a,
            b,
        )
    }

    fn push(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        op: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        let o = mem_kind_to_iced(&op.concrete_mem_kind());
        let instr = match &o {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(iced_x86::Code::Push_r32, *r)
                .unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(iced_x86::Code::Push_rm32, m.clone())
                .unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Imm(v) => iced_x86::Instruction::with1(iced_x86::Code::Pushd_imm32, *v as i32)
                .unwrap_or_else(|e| panic!("iced: {e}")),
        };
        self.encode_instr(instr)
    }

    fn pop(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        op: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        let o = mem_kind_to_iced(&op.concrete_mem_kind());
        let instr = match &o {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(iced_x86::Code::Pop_r32, *r)
                .unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(iced_x86::Code::Pop_rm32, m.clone())
                .unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn call(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        op: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        let o = mem_kind_to_iced(&op.concrete_mem_kind());
        let instr = match &o {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(iced_x86::Code::Call_rm32, *r)
                .unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(iced_x86::Code::Call_rm32, m.clone())
                .unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn jmp(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        op: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        let o = mem_kind_to_iced(&op.concrete_mem_kind());
        let instr = match &o {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(iced_x86::Code::Jmp_rm32, *r)
                .unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(iced_x86::Code::Jmp_rm32, m.clone())
                .unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn ret(&mut self, _ctx: &mut Context, _cfg: crate::X86Arch) -> Result<(), Self::Error> {
        self.encode_instr(iced_x86::Instruction::with(iced_x86::Code::Retnd))
    }

    fn leave(&mut self, _ctx: &mut Context, _cfg: crate::X86Arch) -> Result<(), Self::Error> {
        self.encode_instr(iced_x86::Instruction::with(iced_x86::Code::Leaved))
    }

    fn lea(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        dest: &(dyn crate::out::arg::MemArg + '_),
        src: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&dest.concrete_mem_kind());
        let s = mem_kind_to_iced(&src.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => {
                iced_x86::Instruction::with2(iced_x86::Code::Lea_r32_m, *dr, sm.clone())
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => {
                let mem = iced_x86::MemoryOperand::with_base(*sr);
                iced_x86::Instruction::with2(iced_x86::Code::Lea_r32_m, *dr, mem)
                    .unwrap_or_else(|e| panic!("iced: {e}"))
            }
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn cmp(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        a: &(dyn crate::out::arg::MemArg + '_),
        b: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), Self::Error> {
        self.binop_r32(
            iced_x86::Code::Cmp_r32_rm32,
            iced_x86::Code::Cmp_rm32_r32,
            iced_x86::Code::Cmp_rm32_imm32,
            a,
            b,
        )
    }

    fn current_offset(&self) -> Option<usize> {
        Some(self.buf.len())
    }
}

impl<L: Clone + Ord, Context> Writer<L, Context> for IcedWriter<L> {
    fn set_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        s: L,
    ) -> Result<(), Self::Error> {
        self.labels.insert(s, self.buf.len());
        Ok(())
    }
}
