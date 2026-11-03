//! iced-x86 backend for assembling machine code.
#![allow(unused)]

extern crate alloc;
use alloc::collections::BTreeMap;
#[cfg(feature = "rewindable-writer")]
use alloc::vec::Vec;
use core::fmt::Display;
#[cfg(feature = "rewindable-writer")]
use sha3::{Digest, Sha3_256};

use crate::out::{Writer, WriterCore};
use crate::{ConditionCode, X64Arch};

/// Placeholder label type for [`IcedWriter`] when no label tracking is needed.
///
/// This is an uninhabited type — it can never be constructed — so a
/// `BTreeMap<NoLabel, usize>` is always empty and zero-cost.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum NoLabel {}

/// Helper functions for translating iced-x86 components to crate types.
#[cfg(feature = "iced")]
mod helpers {
    use super::*;
    use crate::out::arg::{ArgKind, MemArgKind};
    use portal_pc_asm_common::types::{mem::MemorySize, reg::Reg};

    /// Convert an iced register to our Reg type.
    pub fn iced_register_to_reg(reg: iced_x86::Register) -> Option<Reg> {
        (reg as u32).try_into().ok().map(Reg)
    }

    /// Convert an iced operand to our MemArgKind.
    pub fn iced_operand_to_mem_arg_kind(
        instr: &iced_x86::Instruction,
        op_index: u32,
    ) -> Option<MemArgKind<ArgKind>> {
        if op_index >= instr.op_count() {
            return None;
        }
        match instr.op_kind(op_index) {
            iced_x86::OpKind::Register => {
                let reg = instr.op_register(op_index);
                iced_register_to_reg(reg).map(|r| {
                    let size = MemorySize::_64; // default for registers
                    MemArgKind::NoMem(ArgKind::Reg { reg: r, size })
                })
            }
            iced_x86::OpKind::Immediate8 | iced_x86::OpKind::Immediate8_2nd => {
                Some(MemArgKind::NoMem(ArgKind::Lit(instr.immediate8() as u64)))
            }
            iced_x86::OpKind::Immediate16 => {
                Some(MemArgKind::NoMem(ArgKind::Lit(instr.immediate16() as u64)))
            }
            iced_x86::OpKind::Immediate32 => {
                Some(MemArgKind::NoMem(ArgKind::Lit(instr.immediate32() as u64)))
            }
            iced_x86::OpKind::Immediate64 => {
                Some(MemArgKind::NoMem(ArgKind::Lit(instr.immediate64())))
            }
            iced_x86::OpKind::Immediate8to16
            | iced_x86::OpKind::Immediate8to32
            | iced_x86::OpKind::Immediate8to64 => Some(MemArgKind::NoMem(ArgKind::Lit(
                instr.immediate8to64() as u64,
            ))),
            iced_x86::OpKind::Memory => {
                let base = iced_register_to_reg(instr.memory_base());
                let index = iced_register_to_reg(instr.memory_index());
                let scale = instr.memory_index_scale();
                let disp = instr.memory_displacement64() as u32;
                let size = match instr.memory_size().size() {
                    1 => MemorySize::_8,
                    2 => MemorySize::_16,
                    4 => MemorySize::_32,
                    8 => MemorySize::_64,
                    _ => MemorySize::_64,
                };
                let reg_class = crate::RegisterClass::Gpr; // default, could be Xmm for floats
                let offset = index.map(|idx| {
                    (
                        ArgKind::Reg {
                            reg: idx,
                            size: MemorySize::_64,
                        },
                        scale as u32,
                    )
                });
                Some(MemArgKind::Mem {
                    base: base
                        .map(|r| ArgKind::Reg {
                            reg: r,
                            size: MemorySize::_64,
                        })
                        .unwrap_or(ArgKind::Lit(0)), // dummy if no base
                    offset,
                    disp,
                    size,
                    reg_class,
                    segment: crate::out::arg::Segment::None,
                })
            }
            _ => None,
        }
    }

    /// Get the first operand as MemArgKind.
    pub fn op0(instr: &iced_x86::Instruction) -> Option<MemArgKind<ArgKind>> {
        iced_operand_to_mem_arg_kind(instr, 0)
    }

    /// Get the second operand as MemArgKind.
    pub fn op1(instr: &iced_x86::Instruction) -> Option<MemArgKind<ArgKind>> {
        iced_operand_to_mem_arg_kind(instr, 1)
    }

    /// Get the third operand as MemArgKind.
    pub fn op2(instr: &iced_x86::Instruction) -> Option<MemArgKind<ArgKind>> {
        iced_operand_to_mem_arg_kind(instr, 2)
    }
}

/// Default instruction handler that translates as many iced instructions as feasible to Writer calls.
#[cfg(feature = "iced")]
pub fn default_instruction_handler<Context, W, L>(
    writer: &mut W,
    ctx: &mut Context,
    arch: &crate::X64Arch,
    labels: &mut alloc::collections::BTreeMap<u64, L>,
    instr: &iced_x86::Instruction,
    ip: u64,
    raw_bytes: &[u8],
) -> Result<(), W::Error>
where
    W: crate::out::Writer<L, Context>,
    L: From<u64> + Clone + core::fmt::Display,
{
    use helpers::*;
    use iced_x86::Mnemonic;
    let dest = op0(instr);
    let dest = dest.as_ref().map(|m| m as &dyn crate::out::arg::MemArg);
    let src = op1(instr);
    let src = src.as_ref().map(|m| m as &dyn crate::out::arg::MemArg);
    let val = op2(instr);
    let val = val.as_ref().map(|m| m as &dyn crate::out::arg::MemArg);

    match instr.mnemonic() {
        Mnemonic::Mov => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.mov(ctx, *arch, d, s)?;
            }
        }
        Mnemonic::Add => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.add(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::Sub => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.sub(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::Cmp => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.cmp(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::And => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.and(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::Or => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.or(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::Xor => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.eor(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::Shl => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.shl(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::Shr => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.shr(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::Sar => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.sar(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::Not => {
            if let Some(op) = dest {
                writer.not(ctx, *arch, op)?;
            }
        }
        Mnemonic::Lea => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.lea(ctx, *arch, d, s)?;
            }
        }
        Mnemonic::Movsx => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.movsx(ctx, *arch, d, s)?;
            }
        }
        Mnemonic::Movzx => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.movzx(ctx, *arch, d, s)?;
            }
        }
        Mnemonic::Push => {
            if let Some(op) = dest {
                writer.push(ctx, *arch, op)?;
            }
        }
        Mnemonic::Pop => {
            if let Some(op) = dest {
                writer.pop(ctx, *arch, op)?;
            }
        }
        Mnemonic::Pushf => {
            writer.pushf(ctx, *arch)?;
        }
        Mnemonic::Popf => {
            writer.popf(ctx, *arch)?;
        }
        Mnemonic::Call => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.call_label(ctx, *arch, label)?;
            } else if let Some(op) = dest {
                writer.call(ctx, *arch, op)?;
            }
        }
        Mnemonic::Jmp => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jmp_label(ctx, *arch, label)?;
            } else if let Some(op) = dest {
                writer.jmp(ctx, *arch, op)?;
            }
        }
        Mnemonic::Ret => {
            writer.ret(ctx, *arch)?;
        }
        Mnemonic::Hlt => {
            writer.hlt(ctx, *arch)?;
        }
        Mnemonic::Xchg => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.xchg(ctx, *arch, d, s)?;
            }
        }
        Mnemonic::Imul => {
            if let (Some(a), Some(b)) = (dest, src) {
                writer.mul(ctx, *arch, a, b)?;
            }
        }
        Mnemonic::Idiv => {
            if let Some(b) = src {
                writer.idiv(ctx, *arch, dest.unwrap_or(b), b)?;
            }
        }
        Mnemonic::Div => {
            if let Some(b) = src {
                writer.div(ctx, *arch, dest.unwrap_or(b), b)?;
            }
        }
        Mnemonic::Addsd => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.fadd(ctx, *arch, d, s)?;
            }
        }
        Mnemonic::Subsd => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.fsub(ctx, *arch, d, s)?;
            }
        }
        Mnemonic::Mulsd => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.fmul(ctx, *arch, d, s)?;
            }
        }
        Mnemonic::Divsd => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.fdiv(ctx, *arch, d, s)?;
            }
        }
        Mnemonic::Movsd => {
            if let (Some(d), Some(s)) = (dest, src) {
                writer.fmov(ctx, *arch, d, s)?;
            }
        }
        // Conditional moves
        Mnemonic::Cmovo => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::O, op, v)?;
            }
        }
        Mnemonic::Cmovno => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::NO, op, v)?;
            }
        }
        Mnemonic::Cmovb => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::B, op, v)?;
            }
        }
        Mnemonic::Cmovae => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::NB, op, v)?;
            }
        }
        Mnemonic::Cmove => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::E, op, v)?;
            }
        }
        Mnemonic::Cmovne => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::NE, op, v)?;
            }
        }
        Mnemonic::Cmovbe => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::NA, op, v)?;
            }
        }
        Mnemonic::Cmova => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::A, op, v)?;
            }
        }
        Mnemonic::Cmovs => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::S, op, v)?;
            }
        }
        Mnemonic::Cmovns => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::NS, op, v)?;
            }
        }
        Mnemonic::Cmovp => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::P, op, v)?;
            }
        }
        Mnemonic::Cmovnp => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::NP, op, v)?;
            }
        }
        Mnemonic::Cmovl => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::L, op, v)?;
            }
        }
        Mnemonic::Cmovge => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::NL, op, v)?;
            }
        }
        Mnemonic::Cmovle => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::NG, op, v)?;
            }
        }
        Mnemonic::Cmovg => {
            if let (Some(op), Some(v)) = (dest, src) {
                writer.cmovcc(ctx, *arch, crate::ConditionCode::G, op, v)?;
            }
        }
        // Conditional jumps
        Mnemonic::Jo => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::O, label)?;
            }
        }
        Mnemonic::Jno => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::NO, label)?;
            }
        }
        Mnemonic::Jb => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::B, label)?;
            }
        }
        Mnemonic::Jae => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::NB, label)?;
            }
        }
        Mnemonic::Je => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::E, label)?;
            }
        }
        Mnemonic::Jne => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::NE, label)?;
            }
        }
        Mnemonic::Jbe => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::NA, label)?;
            }
        }
        Mnemonic::Ja => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::A, label)?;
            }
        }
        Mnemonic::Js => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::S, label)?;
            }
        }
        Mnemonic::Jns => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::NS, label)?;
            }
        }
        Mnemonic::Jp => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::P, label)?;
            }
        }
        Mnemonic::Jnp => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::NP, label)?;
            }
        }
        Mnemonic::Jl => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::L, label)?;
            }
        }
        Mnemonic::Jge => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::NL, label)?;
            }
        }
        Mnemonic::Jle => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::NG, label)?;
            }
        }
        Mnemonic::Jg => {
            if instr.op0_kind() == iced_x86::OpKind::NearBranch16
                || instr.op0_kind() == iced_x86::OpKind::NearBranch32
                || instr.op0_kind() == iced_x86::OpKind::NearBranch64
            {
                let target = instr.near_branch64();
                let label = labels
                    .entry(target)
                    .or_insert_with(|| L::from(target))
                    .clone();
                writer.jcc_label(ctx, *arch, crate::ConditionCode::G, label)?;
            }
        }
        // For unsupported instructions, emit as raw bytes
        _ => {
            writer.db(ctx, *arch, raw_bytes)?;
        }
    }
    Ok(())
}

use crate::out::arg::{ArgKind, MemArgKind};
use portal_pc_asm_common::types::{mem::MemorySize, reg::Reg};

fn reg_to_iced(r: Reg) -> iced_x86::Register {
    // Blitz ModRM order: 0=RAX, 1=RCX, 2=RDX, 3=RBX, 4=RSP, 5=RBP, 6=RSI, 7=RDI, 8=R8..15=R15.
    // iced-x86 64-bit GPR discriminants: RAX=53, RCX=54, RDX=55, RBX=56, RSP=57, RBP=58, …
    // Reg::CTX = Reg(255) — the context register, which maps to R15 in x86-64.
    let idx = if r.0 == 255 { 15usize } else { r.0 as usize };
    iced_x86::Register::try_from(idx + 53).unwrap_or(iced_x86::Register::RAX)
}

fn xmm_to_iced(r: Reg) -> iced_x86::Register {
    let n = if r.0 == 255 { 15usize } else { r.0 as usize };
    iced_x86::Register::try_from((iced_x86::Register::XMM0 as usize) + n)
        .unwrap_or(iced_x86::Register::XMM0)
}

fn reg_to_iced32(r: Reg) -> iced_x86::Register {
    let n = if r.0 == 255 { 15usize } else { r.0 as usize };
    iced_x86::Register::try_from((iced_x86::Register::EAX as usize) + n)
        .unwrap_or(iced_x86::Register::EAX)
}

/// Extract the raw blitz `Reg` from a register-class arg, if it is one.
fn arg_reg(mk: &MemArgKind<ArgKind>) -> Option<Reg> {
    match mk {
        MemArgKind::NoMem(ArgKind::Reg { reg, .. }) => Some(*reg),
        _ => None,
    }
}

fn reg_to_iced_sized(r: Reg, size: MemorySize) -> iced_x86::Register {
    // For 8-bit sub-registers the iced discriminants differ from 64-bit:
    //   AL=1, CL=2, DL=3, BL=4 (Reg 0-3: offset +1)
    //   SPL=9, BPL=10, SIL=11, DIL=12 (Reg 4-7: offset +5)
    // For all other sizes (16/32/64) reg_to_iced gives the 64-bit form, which
    // is correct for the arithmetic ops we use them in.
    if size == MemorySize::_8 {
        let idx = r.0 as usize;
        let disc = if idx < 4 { idx + 1 } else if idx < 8 { idx + 5 } else { return reg_to_iced(r) };
        iced_x86::Register::try_from(disc).unwrap_or(reg_to_iced(r))
    } else {
        reg_to_iced(r)
    }
}

fn mem_kind_to_iced(mk: &MemArgKind<ArgKind>) -> IcedOp {
    match mk {
        MemArgKind::NoMem(ArgKind::Reg { reg, size }) => {
            IcedOp::Reg(reg_to_iced_sized(*reg, *size), *size)
        }
        MemArgKind::NoMem(ArgKind::Lit(v)) => IcedOp::Imm(*v),
        MemArgKind::Mem { base, offset, disp, size, .. } => {
            let base_reg = match base {
                ArgKind::Reg { reg, .. } => reg_to_iced(*reg),
                ArgKind::Lit(_) => iced_x86::Register::None,
            };
            let (idx_reg, scale) = match offset {
                Some((ArgKind::Reg { reg, .. }, s)) => (reg_to_iced(*reg), *s),
                _ => (iced_x86::Register::None, 1),
            };
            IcedOp::Mem(iced_x86::MemoryOperand::with_base_index_scale_displ_size(
                base_reg, idx_reg, scale, *disp as i32 as i64, 1,
            ), *size)
        }
    }
}

enum IcedOp {
    Reg(iced_x86::Register, MemorySize),
    Imm(u64),
    Mem(iced_x86::MemoryOperand, MemorySize),
}

/// Binary assembler backend for x86-64 using `iced_x86::Encoder`.
///
/// Implements [`WriterCore`] by encoding each instruction to machine bytes.
/// Does not use `code_asm` — operands are constructed at runtime from
/// [`MemArgKind`] values and encoded via the lower-level `Instruction` API.
///
/// The type parameter `L` is the label type used with [`Writer<L, Context>`].
/// It defaults to [`NoLabel`], which means label tracking is compiled away at
/// zero cost. Specify a concrete `L` (e.g. `u32` or a custom enum) to record
/// label→byte-offset mappings via [`set_label`](Writer::set_label).
/// Relocation kind for an unresolved (external) label, surfaced by
/// [`IcedWriter::into_parts_with_relocs`]. All x86-64 label fixups patch a
/// 4-byte rel32 field, but the *kind* of reference differs: a branch target
/// (CALL/JMP/Jcc) maps to `R_X86_64_PLT32`, while a RIP-relative address load
/// (LEA) maps to `R_X86_64_PC32`.
#[cfg(feature = "iced")]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AsmRelocKind {
    /// rel32 PC-relative branch target (CALL/JMP/Jcc) → `R_X86_64_PLT32`.
    X86Branch32,
    /// rel32 RIP-relative address reference (LEA) → `R_X86_64_PC32`.
    X86Pcrel32,
}

/// An unresolved external relocation: a label fixup whose label was never
/// defined via [`set_label`](crate::out::Writer::set_label) within this buffer,
/// so it must become an undefined-symbol relocation in the output object file.
#[cfg(feature = "iced")]
#[derive(Clone, Debug)]
pub struct UnresolvedReloc<L> {
    /// Byte offset within the code buffer of the 4-byte rel32 field to relocate.
    pub byte_offset: usize,
    /// The label (symbol) the relocation targets.
    pub label: L,
    /// The relocation kind / encoding.
    pub kind: AsmRelocKind,
    /// Relocation addend. For x86-64 rel32 this is `byte_offset - instr_end`
    /// (i.e. `-4` for every form here), encoding the PC-relative bias the
    /// instruction semantics require on top of the linker's `S - P` term.
    pub addend: i64,
}

/// Pending forward-reference fixup recorded by `lea_label`, `jmp_label`, `jcc_label`.
#[cfg(feature = "iced")]
#[derive(Clone, PartialEq, Eq, Debug)]
struct IcedFixup<L> {
    /// Byte offset within `buf` of the 4-byte rel32/disp32 field to patch.
    patch_offset: usize,
    /// Byte offset of the instruction's end (i.e. the next instruction's start).
    /// The patch value is `(target - instr_end) as i32`.
    instr_end: usize,
    label: L,
    /// Relocation kind to use if this fixup is never resolved internally.
    kind: AsmRelocKind,
}

/// A self-contained region drained from an [`IcedWriter`].
///
/// This is intentionally private: callers interact with it only through
/// `RewindableCodeWriter` and cannot mutate its bytes or label metadata.
#[cfg(feature = "rewindable-writer")]
pub struct IcedBlob<L> {
    bytes: Vec<u8>,
    labels: BTreeMap<L, usize>,
    pending_fixups: Vec<IcedFixup<L>>,
    resolved_fixups: Vec<IcedFixup<L>>,
    hash: portal_solutions_asm_writer::CodeHash,
}

#[cfg(feature = "iced")]
pub struct IcedWriter<L = NoLabel> {
    buf: alloc::vec::Vec<u8>,
    ip: u64,
    labels: alloc::collections::BTreeMap<L, usize>,
    pending_fixups: alloc::vec::Vec<IcedFixup<L>>,
    // Keep resolved references too: a drained blob may contain a backward or
    // intra-blob branch whose encoded displacement must be rebased on append.
    resolved_fixups: alloc::vec::Vec<IcedFixup<L>>,
}

#[cfg(feature = "iced")]
impl<L> IcedWriter<L> {
    /// Create a new writer. `base_ip` is the virtual address the code will run at
    /// (used by the encoder for RIP-relative references).
    pub fn new(base_ip: u64) -> Self {
        Self {
            buf: alloc::vec::Vec::new(),
            ip: base_ip,
            labels: alloc::collections::BTreeMap::new(),
            pending_fixups: alloc::vec::Vec::new(),
            resolved_fixups: alloc::vec::Vec::new(),
        }
    }

    /// Return the assembled bytes, discarding any recorded label offsets.
    pub fn into_bytes(self) -> alloc::vec::Vec<u8> {
        self.buf
    }

    /// Return the assembled bytes and the recorded label→offset map.
    pub fn into_parts(self) -> (alloc::vec::Vec<u8>, alloc::collections::BTreeMap<L, usize>) {
        (self.buf, self.labels)
    }

    /// Like [`into_parts`](Self::into_parts), but additionally returns the
    /// fixups that were never resolved internally (their label was never passed
    /// to [`set_label`](crate::out::Writer::set_label)). These are external
    /// references that must become undefined-symbol relocations in the output
    /// object file. The 4-byte rel32 fields they point at are left as zero in
    /// the returned buffer (the addend on each [`UnresolvedReloc`] carries the
    /// PC-relative bias the linker must add).
    pub fn into_parts_with_relocs(
        self,
    ) -> (
        alloc::vec::Vec<u8>,
        alloc::collections::BTreeMap<L, usize>,
        alloc::vec::Vec<UnresolvedReloc<L>>,
    ) {
        let relocs = self
            .pending_fixups
            .into_iter()
            .map(|f| UnresolvedReloc {
                byte_offset: f.patch_offset,
                label: f.label,
                kind: f.kind,
                addend: f.patch_offset as i64 - f.instr_end as i64,
            })
            .collect();
        (self.buf, self.labels, relocs)
    }

    /// Current byte offset (number of bytes assembled so far).
    pub fn offset(&self) -> usize {
        self.buf.len()
    }

    #[cfg(feature = "rewindable-writer")]
    fn hash_blob(bytes: &[u8]) -> portal_solutions_asm_writer::CodeHash {
        // Domain-separate this encoding from every other ISA and future blob
        // format revision. Exact blob equality remains mandatory after a hash
        // match, so a digest collision can never cause unsafe sharing.
        let mut hasher = Sha3_256::new();
        hasher.update(b"portal-solutions-asm-writer/x86-64/v1");
        hasher.update(bytes);
        portal_solutions_asm_writer::CodeHash(hasher.finalize().into())
    }

    fn encode_instr(&mut self, instr: iced_x86::Instruction) -> Result<(), core::fmt::Error> {
        let mut enc = iced_x86::Encoder::new(64);
        let n = enc.encode(&instr, self.ip)
            .unwrap_or_else(|e| panic!("iced encoding error (backend bug): {e}"));
        let bytes = enc.take_buffer();
        self.ip += n as u64;
        self.buf.extend_from_slice(&bytes);
        Ok(())
    }

    fn op_to_reg(op: &IcedOp) -> iced_x86::Register {
        match op {
            IcedOp::Reg(r, _) => *r,
            _ => iced_x86::Register::RAX,
        }
    }

    fn op_to_mem(op: &IcedOp) -> iced_x86::MemoryOperand {
        match op {
            IcedOp::Mem(m, _) => m.clone(),
            IcedOp::Reg(r, _) => iced_x86::MemoryOperand::with_base(*r),
            _ => iced_x86::MemoryOperand::with_base(iced_x86::Register::RAX),
        }
    }

    fn size_of(op: &IcedOp) -> MemorySize {
        match op {
            IcedOp::Reg(_, s) | IcedOp::Mem(_, s) => *s,
            IcedOp::Imm(_) => MemorySize::_64,
        }
    }

    /// Convert a register to the correctly-sized form for `size`.
    ///
    /// For _8: `r` is assumed to already be the 8-bit form (from `reg_to_iced_sized`).
    /// For _16/_32: `r` is assumed to be the 64-bit form; arithmetic converts it.
    /// For _64: returned unchanged.
    ///
    /// iced GPR discriminants: AL=1..R15L=20, AX=21..R15W=36, EAX=37..R15D=52, RAX=53..R15=68.
    /// Within each tier the blitz register order (RAX=0,RCX=1,RDX=2,RBX=3,RSP=4,RBP=5,RSI=6,
    /// RDI=7,R8=8..R15=15) maps directly: e.g. EAX = 37+0, ECX = 37+1, R8D = 37+8 = 45.
    fn gpr_for_size(r: iced_x86::Register, size: MemorySize) -> iced_x86::Register {
        let disc = r as usize;
        match size {
            MemorySize::_8 => r, // already the 8-bit form from reg_to_iced_sized
            MemorySize::_16 => {
                if disc < 53 { return r; } // already non-64-bit
                iced_x86::Register::try_from(disc - 32).unwrap_or(r)
            }
            MemorySize::_32 => {
                if disc < 53 { return r; }
                iced_x86::Register::try_from(disc - 16).unwrap_or(r)
            }
            _ => r, // _64 or unknown: unchanged
        }
    }

    /// Emit a rotate (rol/ror): value in `a`, count in CL or an immediate.
    fn encode_rotate(
        &mut self,
        a: &(dyn crate::out::arg::MemArg + '_),
        b: &(dyn crate::out::arg::MemArg + '_),
        cl64: iced_x86::Code,
        imm64: iced_x86::Code,
        cl32: iced_x86::Code,
        imm32: iced_x86::Code,
    ) -> Result<(), core::fmt::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let sc = mem_kind_to_iced(&b.concrete_mem_kind());
        let sz = Self::size_of(&d);
        let dr = Self::gpr_for_size(Self::op_to_reg(&d), sz);
        let instr = match &sc {
            IcedOp::Imm(v) => {
                let code = if matches!(sz, MemorySize::_32) { imm32 } else { imm64 };
                iced_x86::Instruction::with2(code, dr, *v as u32)
            }
            // CL is explicit in iced's model even though encoded implicitly.
            IcedOp::Reg(sr, _) if *sr == iced_x86::Register::CL => {
                let code = if matches!(sz, MemorySize::_32) { cl32 } else { cl64 };
                // CL is explicit in iced's model even though encoded implicitly.
                iced_x86::Instruction::with2(code, dr, iced_x86::Register::CL)
            }
            _ => return Ok(()),
        };
        let instr = match instr {
            Ok(i) => i,
            Err(e) => panic!("iced rotate: {e}"),
        };
        self.encode_instr(instr)
    }

    /// Emit a reg-reg bit-scan op (tzcnt/lzcnt/popcnt): `code dst, src`,
    /// 64-bit or 32-bit by the destination's declared size.
    fn encode_bit_scan(
        &mut self,
        dst: &(dyn crate::out::arg::MemArg + '_),
        src: &(dyn crate::out::arg::MemArg + '_),
        code64: iced_x86::Code,
        code32: iced_x86::Code,
    ) -> Result<(), core::fmt::Error> {
        let d = mem_kind_to_iced(&dst.concrete_mem_kind());
        let sc = mem_kind_to_iced(&src.concrete_mem_kind());
        let sz = Self::size_of(&d);
        let code = if matches!(sz, MemorySize::_32) { code32 } else { code64 };
        let dr = Self::gpr_for_size(Self::op_to_reg(&d), sz);
        let instr = match &sc {
            IcedOp::Reg(sr, _) => {
                let sr = Self::gpr_for_size(*sr, sz);
                iced_x86::Instruction::with2(code, dr, sr)
            }
            IcedOp::Mem(sm, _) => iced_x86::Instruction::with2(code, dr, sm.clone()),
            _ => return Ok(()),
        };
        let instr = match instr {
            Ok(i) => i,
            Err(e) => panic!("iced bit-scan: {e}"),
        };
        self.encode_instr(instr)
    }

    /// Emit an XMM binary op `code dest, src` where `dest` is an XMM register and
    /// `src` is an XMM register or a memory source.
    fn fp_xmm_binop(
        &mut self,
        code: iced_x86::Code,
        dest: &(dyn crate::out::arg::MemArg + '_),
        src: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), core::fmt::Error> {
        let dmk = dest.concrete_mem_kind();
        let Some(d) = arg_reg(&dmk) else { return Ok(()); };
        let dr = xmm_to_iced(d);
        let smk = src.concrete_mem_kind();
        let instr = match arg_reg(&smk) {
            Some(s) => iced_x86::Instruction::with2(code, dr, xmm_to_iced(s))
                .unwrap_or_else(|e| panic!("iced: {e}")),
            None => match mem_kind_to_iced(&smk) {
                IcedOp::Mem(sm, _) => iced_x86::Instruction::with2(code, dr, sm.clone())
                    .unwrap_or_else(|e| panic!("iced: {e}")),
                _ => return Ok(()),
            },
        };
        self.encode_instr(instr)
    }

    /// Emit an XMM move. `reg_code` is used for `xmm <- xmm/mem`, `mem_code` for
    /// `mem <- xmm`. Both register operands are XMM.
    fn fp_xmm_mov(
        &mut self,
        reg_code: iced_x86::Code,
        mem_code: iced_x86::Code,
        dest: &(dyn crate::out::arg::MemArg + '_),
        src: &(dyn crate::out::arg::MemArg + '_),
    ) -> Result<(), core::fmt::Error> {
        let dmk = dest.concrete_mem_kind();
        let smk = src.concrete_mem_kind();
        let instr = match (arg_reg(&dmk), arg_reg(&smk)) {
            (Some(d), Some(s)) => iced_x86::Instruction::with2(reg_code, xmm_to_iced(d), xmm_to_iced(s))
                .unwrap_or_else(|e| panic!("iced: {e}")),
            (Some(d), None) => match mem_kind_to_iced(&smk) {
                IcedOp::Mem(sm, _) => iced_x86::Instruction::with2(reg_code, xmm_to_iced(d), sm.clone())
                    .unwrap_or_else(|e| panic!("iced: {e}")),
                _ => return Ok(()),
            },
            (None, Some(s)) => match mem_kind_to_iced(&dmk) {
                IcedOp::Mem(dm, _) => iced_x86::Instruction::with2(mem_code, dm.clone(), xmm_to_iced(s))
                    .unwrap_or_else(|e| panic!("iced: {e}")),
                _ => return Ok(()),
            },
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }
}

#[cfg(feature = "iced")]
impl<L, Context> crate::out::WriterCore<Context> for IcedWriter<L> {
    type Error = core::fmt::Error;

    fn hlt(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        self.encode_instr(iced_x86::Instruction::with(iced_x86::Code::Hlt))
    }

    fn ret(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        self.encode_instr(iced_x86::Instruction::with(iced_x86::Code::Retnq))
    }

    fn pushf(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        self.encode_instr(iced_x86::Instruction::with(iced_x86::Code::Pushfq))
    }

    fn popf(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        self.encode_instr(iced_x86::Instruction::with(iced_x86::Code::Popfq))
    }

    fn mov(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&dest.concrete_mem_kind());
        let s = mem_kind_to_iced(&src.concrete_mem_kind());
        let sz = Self::size_of(&d);
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => {
                let dr = Self::gpr_for_size(*dr, sz);
                let sr = Self::gpr_for_size(*sr, sz);
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Mov_r8_rm8,
                    MemorySize::_16 => iced_x86::Code::Mov_r16_rm16,
                    MemorySize::_32 => iced_x86::Code::Mov_r32_rm32,
                    _               => iced_x86::Code::Mov_r64_rm64,
                };
                iced_x86::Instruction::with2(code, dr, sr).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Reg(dr, _), IcedOp::Imm(v)) => {
                let dr = Self::gpr_for_size(*dr, sz);
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Mov_r8_imm8,
                    MemorySize::_16 => iced_x86::Code::Mov_r16_imm16,
                    MemorySize::_32 => iced_x86::Code::Mov_r32_imm32,
                    _               => iced_x86::Code::Mov_r64_imm64,
                };
                iced_x86::Instruction::with2(code, dr, *v).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => {
                let dr = Self::gpr_for_size(*dr, sz);
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Mov_r8_rm8,
                    MemorySize::_16 => iced_x86::Code::Mov_r16_rm16,
                    MemorySize::_32 => iced_x86::Code::Mov_r32_rm32,
                    _               => iced_x86::Code::Mov_r64_rm64,
                };
                iced_x86::Instruction::with2(code, dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => {
                let sr = Self::gpr_for_size(*sr, sz);
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Mov_rm8_r8,
                    MemorySize::_16 => iced_x86::Code::Mov_rm16_r16,
                    MemorySize::_32 => iced_x86::Code::Mov_rm32_r32,
                    _               => iced_x86::Code::Mov_rm64_r64,
                };
                iced_x86::Instruction::with2(code, dm.clone(), sr).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Mem(dm, _), IcedOp::Imm(v)) => {
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Mov_rm8_imm8,
                    MemorySize::_16 => iced_x86::Code::Mov_rm16_imm16,
                    MemorySize::_32 => iced_x86::Code::Mov_rm32_imm32,
                    _               => iced_x86::Code::Mov_rm64_imm32,
                };
                iced_x86::Instruction::with2(code, dm.clone(), *v as i32).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn mov64(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, r: &(dyn crate::out::arg::MemArg + '_), val: u64) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&r.concrete_mem_kind());
        let reg = Self::op_to_reg(&d);
        self.encode_instr(iced_x86::Instruction::with2(iced_x86::Code::Mov_r64_imm64, reg, val).unwrap_or_else(|e| panic!("iced: {e}")))
    }

    fn xchg(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&dest.concrete_mem_kind());
        let s = mem_kind_to_iced(&src.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => {
                iced_x86::Instruction::with2(iced_x86::Code::Xchg_rm64_r64, *dr, *sr).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => {
                iced_x86::Instruction::with2(iced_x86::Code::Xchg_rm64_r64, dm.clone(), *sr).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn push(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, op: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let o = mem_kind_to_iced(&op.concrete_mem_kind());
        let instr = match &o {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(iced_x86::Code::Push_rm64, *r).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(iced_x86::Code::Push_rm64, m.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn pop(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, op: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let o = mem_kind_to_iced(&op.concrete_mem_kind());
        let instr = match &o {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(iced_x86::Code::Pop_rm64, *r).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(iced_x86::Code::Pop_rm64, m.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn call(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, op: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let o = mem_kind_to_iced(&op.concrete_mem_kind());
        let instr = match &o {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(iced_x86::Code::Call_rm64, *r).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(iced_x86::Code::Call_rm64, m.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn jmp(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, op: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let o = mem_kind_to_iced(&op.concrete_mem_kind());
        let instr = match &o {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(iced_x86::Code::Jmp_rm64, *r).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(iced_x86::Code::Jmp_rm64, m.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn add(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Add_r64_rm64, *dr, *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Add_rm64_imm32, *dr, *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => iced_x86::Instruction::with2(iced_x86::Code::Add_r64_rm64, *dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Add_rm64_r64, dm.clone(), *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Add_rm64_imm32, dm.clone(), *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn sub(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Sub_r64_rm64, *dr, *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Sub_rm64_imm32, *dr, *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => iced_x86::Instruction::with2(iced_x86::Code::Sub_r64_rm64, *dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Sub_rm64_r64, dm.clone(), *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Sub_rm64_imm32, dm.clone(), *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn and(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::And_r64_rm64, *dr, *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::And_rm64_imm32, *dr, *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => iced_x86::Instruction::with2(iced_x86::Code::And_r64_rm64, *dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::And_rm64_r64, dm.clone(), *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::And_rm64_imm32, dm.clone(), *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn or(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Or_r64_rm64, *dr, *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Or_rm64_imm32, *dr, *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => iced_x86::Instruction::with2(iced_x86::Code::Or_r64_rm64, *dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Or_rm64_r64, dm.clone(), *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Or_rm64_imm32, dm.clone(), *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn eor(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Xor_r64_rm64, *dr, *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Xor_rm64_imm32, *dr, *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => iced_x86::Instruction::with2(iced_x86::Code::Xor_r64_rm64, *dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Xor_rm64_r64, dm.clone(), *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Xor_rm64_imm32, dm.clone(), *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn shl(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let sz = Self::size_of(&d);
        let dr = Self::gpr_for_size(Self::op_to_reg(&d), sz);
        let instr = match &s {
            IcedOp::Imm(v) => {
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Shl_rm8_imm8,
                    MemorySize::_16 => iced_x86::Code::Shl_rm16_imm8,
                    MemorySize::_32 => iced_x86::Code::Shl_rm32_imm8,
                    _               => iced_x86::Code::Shl_rm64_imm8,
                };
                iced_x86::Instruction::with2(code, dr, *v as u32).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            // CL is explicit in iced's model even though encoded implicitly.
            IcedOp::Reg(sr, _) if *sr == iced_x86::Register::CL => {
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Shl_rm8_CL,
                    MemorySize::_16 => iced_x86::Code::Shl_rm16_CL,
                    MemorySize::_32 => iced_x86::Code::Shl_rm32_CL,
                    _               => iced_x86::Code::Shl_rm64_CL,
                };
                iced_x86::Instruction::with2(code, dr, iced_x86::Register::CL).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn shr(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let sz = Self::size_of(&d);
        let dr = Self::gpr_for_size(Self::op_to_reg(&d), sz);
        let instr = match &s {
            IcedOp::Imm(v) => {
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Shr_rm8_imm8,
                    MemorySize::_16 => iced_x86::Code::Shr_rm16_imm8,
                    MemorySize::_32 => iced_x86::Code::Shr_rm32_imm8,
                    _               => iced_x86::Code::Shr_rm64_imm8,
                };
                iced_x86::Instruction::with2(code, dr, *v as u32).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            IcedOp::Reg(sr, _) if *sr == iced_x86::Register::CL => {
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Shr_rm8_CL,
                    MemorySize::_16 => iced_x86::Code::Shr_rm16_CL,
                    MemorySize::_32 => iced_x86::Code::Shr_rm32_CL,
                    _               => iced_x86::Code::Shr_rm64_CL,
                };
                iced_x86::Instruction::with2(code, dr, iced_x86::Register::CL).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn sar(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let sz = Self::size_of(&d);
        let dr = Self::gpr_for_size(Self::op_to_reg(&d), sz);
        let instr = match &s {
            IcedOp::Imm(v) => {
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Sar_rm8_imm8,
                    MemorySize::_16 => iced_x86::Code::Sar_rm16_imm8,
                    MemorySize::_32 => iced_x86::Code::Sar_rm32_imm8,
                    _               => iced_x86::Code::Sar_rm64_imm8,
                };
                iced_x86::Instruction::with2(code, dr, *v as u32).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            IcedOp::Reg(sr, _) if *sr == iced_x86::Register::CL => {
                let code = match sz {
                    MemorySize::_8  => iced_x86::Code::Sar_rm8_CL,
                    MemorySize::_16 => iced_x86::Code::Sar_rm16_CL,
                    MemorySize::_32 => iced_x86::Code::Sar_rm32_CL,
                    _               => iced_x86::Code::Sar_rm64_CL,
                };
                iced_x86::Instruction::with2(code, dr, iced_x86::Register::CL).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn cmp(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let instr = match (&d, &s) {
            (IcedOp::Reg(dr, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Cmp_r64_rm64, *dr, *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Cmp_rm64_imm32, *dr, *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Reg(dr, _), IcedOp::Mem(sm, _)) => iced_x86::Instruction::with2(iced_x86::Code::Cmp_r64_rm64, *dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Reg(sr, _)) => iced_x86::Instruction::with2(iced_x86::Code::Cmp_rm64_r64, dm.clone(), *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            (IcedOp::Mem(dm, _), IcedOp::Imm(v)) => iced_x86::Instruction::with2(iced_x86::Code::Cmp_rm64_imm32, dm.clone(), *v as i32).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn cmp0(&mut self, ctx: &mut Context, cfg: crate::X64Arch, op: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let zero = MemArgKind::NoMem(ArgKind::Lit(0u64));
        let zero_ref: &dyn crate::out::arg::MemArg = &zero;
        self.cmp(ctx, cfg, op, zero_ref)
    }

    fn not(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, op: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let o = mem_kind_to_iced(&op.concrete_mem_kind());
        let instr = match &o {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(iced_x86::Code::Not_rm64, *r).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(iced_x86::Code::Not_rm64, m.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn lea(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&dest.concrete_mem_kind());
        let s = mem_kind_to_iced(&src.concrete_mem_kind());
        let sz = Self::size_of(&d);
        let dr = Self::gpr_for_size(Self::op_to_reg(&d), sz);
        let sm = Self::op_to_mem(&s);
        let code = match sz {
            MemorySize::_16 => iced_x86::Code::Lea_r16_m,
            MemorySize::_32 => iced_x86::Code::Lea_r32_m,
            _               => iced_x86::Code::Lea_r64_m,
        };
        self.encode_instr(iced_x86::Instruction::with2(code, dr, sm).unwrap_or_else(|e| panic!("iced: {e}")))
    }

    fn mul(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&a.concrete_mem_kind());
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let sz = Self::size_of(&d);
        let (code, dr) = match sz {
            MemorySize::_16 => (iced_x86::Code::Imul_r16_rm16, Self::gpr_for_size(Self::op_to_reg(&d), sz)),
            MemorySize::_32 => (iced_x86::Code::Imul_r32_rm32, Self::gpr_for_size(Self::op_to_reg(&d), sz)),
            _               => (iced_x86::Code::Imul_r64_rm64, Self::op_to_reg(&d)),
        };
        let instr = match &s {
            IcedOp::Reg(sr, _) => iced_x86::Instruction::with2(code, dr, Self::gpr_for_size(*sr, sz)).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(sm, _) => iced_x86::Instruction::with2(code, dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn div(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, _a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let sz = Self::size_of(&s);
        let code = match sz {
            MemorySize::_8  => iced_x86::Code::Div_rm8,
            MemorySize::_16 => iced_x86::Code::Div_rm16,
            MemorySize::_32 => iced_x86::Code::Div_rm32,
            _               => iced_x86::Code::Div_rm64,
        };
        let instr = match &s {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(code, *r).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(code, m.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn idiv(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, _a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let s = mem_kind_to_iced(&b.concrete_mem_kind());
        let sz = Self::size_of(&s);
        let code = match sz {
            MemorySize::_8  => iced_x86::Code::Idiv_rm8,
            MemorySize::_16 => iced_x86::Code::Idiv_rm16,
            MemorySize::_32 => iced_x86::Code::Idiv_rm32,
            _               => iced_x86::Code::Idiv_rm64,
        };
        let instr = match &s {
            IcedOp::Reg(r, _) => iced_x86::Instruction::with1(code, *r).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(m, _) => iced_x86::Instruction::with1(code, m.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn movsx(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&dest.concrete_mem_kind());
        let s = mem_kind_to_iced(&src.concrete_mem_kind());
        let dr = Self::op_to_reg(&d);
        let code = match Self::size_of(&s) {
            MemorySize::_8 => iced_x86::Code::Movsx_r64_rm8,
            MemorySize::_16 => iced_x86::Code::Movsx_r64_rm16,
            // 32-bit source: sign-extend to 64 bits via MOVSXD.
            MemorySize::_32 => iced_x86::Code::Movsxd_r64_rm32,
            _ => iced_x86::Code::Movsx_r64_rm16,
        };
        let instr = match &s {
            // Size the source register to match the opcode (e.g. RAX -> EAX for MOVSXD).
            IcedOp::Reg(sr, _) => {
                let sized = Self::gpr_for_size(*sr, Self::size_of(&s));
                iced_x86::Instruction::with2(code, dr, sized).unwrap_or_else(|e| panic!("iced: {e}"))
            }
            IcedOp::Mem(sm, _) => iced_x86::Instruction::with2(code, dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn movzx(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let d = mem_kind_to_iced(&dest.concrete_mem_kind());
        let s = mem_kind_to_iced(&src.concrete_mem_kind());
        let dr = Self::op_to_reg(&d);
        let code = match Self::size_of(&s) {
            MemorySize::_8 => iced_x86::Code::Movzx_r64_rm8,
            MemorySize::_16 => iced_x86::Code::Movzx_r64_rm16,
            _ => iced_x86::Code::Movzx_r64_rm16,
        };
        let instr = match &s {
            IcedOp::Reg(sr, _) => iced_x86::Instruction::with2(code, dr, *sr).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(sm, _) => iced_x86::Instruction::with2(code, dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn rol(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.encode_rotate(a, b, iced_x86::Code::Rol_rm64_CL, iced_x86::Code::Rol_rm64_imm8, iced_x86::Code::Rol_rm32_CL, iced_x86::Code::Rol_rm32_imm8)
    }
    fn ror(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.encode_rotate(a, b, iced_x86::Code::Ror_rm64_CL, iced_x86::Code::Ror_rm64_imm8, iced_x86::Code::Ror_rm32_CL, iced_x86::Code::Ror_rm32_imm8)
    }
    fn tzcnt(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dst: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.encode_bit_scan(dst, src, iced_x86::Code::Tzcnt_r64_rm64, iced_x86::Code::Tzcnt_r32_rm32)
    }
    fn lzcnt(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dst: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.encode_bit_scan(dst, src, iced_x86::Code::Lzcnt_r64_rm64, iced_x86::Code::Lzcnt_r32_rm32)
    }
    fn popcnt(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dst: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.encode_bit_scan(dst, src, iced_x86::Code::Popcnt_r64_rm64, iced_x86::Code::Popcnt_r32_rm32)
    }
    fn cmovcc(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, cond: crate::ConditionCode, op: &(dyn crate::out::arg::MemArg + '_), val: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        use crate::ConditionCode::*;
        let d = mem_kind_to_iced(&op.concrete_mem_kind());
        let s = mem_kind_to_iced(&val.concrete_mem_kind());
        let sz = Self::size_of(&d);
        let dr = Self::gpr_for_size(Self::op_to_reg(&d), sz);
        // cmovcc is defined for 16/32/64-bit only; no 8-bit form in x86-64.
        let code = match (cond, sz) {
            (O,  MemorySize::_16) => iced_x86::Code::Cmovo_r16_rm16,
            (O,  MemorySize::_32) => iced_x86::Code::Cmovo_r32_rm32,
            (O,  _)               => iced_x86::Code::Cmovo_r64_rm64,
            (NO, MemorySize::_16) => iced_x86::Code::Cmovno_r16_rm16,
            (NO, MemorySize::_32) => iced_x86::Code::Cmovno_r32_rm32,
            (NO, _)               => iced_x86::Code::Cmovno_r64_rm64,
            (B,  MemorySize::_16) => iced_x86::Code::Cmovb_r16_rm16,
            (B,  MemorySize::_32) => iced_x86::Code::Cmovb_r32_rm32,
            (B,  _)               => iced_x86::Code::Cmovb_r64_rm64,
            (NB, MemorySize::_16) => iced_x86::Code::Cmovae_r16_rm16,
            (NB, MemorySize::_32) => iced_x86::Code::Cmovae_r32_rm32,
            (NB, _)               => iced_x86::Code::Cmovae_r64_rm64,
            (E,  MemorySize::_16) => iced_x86::Code::Cmove_r16_rm16,
            (E,  MemorySize::_32) => iced_x86::Code::Cmove_r32_rm32,
            (E,  _)               => iced_x86::Code::Cmove_r64_rm64,
            (NE, MemorySize::_16) => iced_x86::Code::Cmovne_r16_rm16,
            (NE, MemorySize::_32) => iced_x86::Code::Cmovne_r32_rm32,
            (NE, _)               => iced_x86::Code::Cmovne_r64_rm64,
            (NA, MemorySize::_16) => iced_x86::Code::Cmovbe_r16_rm16,
            (NA, MemorySize::_32) => iced_x86::Code::Cmovbe_r32_rm32,
            (NA, _)               => iced_x86::Code::Cmovbe_r64_rm64,
            (A,  MemorySize::_16) => iced_x86::Code::Cmova_r16_rm16,
            (A,  MemorySize::_32) => iced_x86::Code::Cmova_r32_rm32,
            (A,  _)               => iced_x86::Code::Cmova_r64_rm64,
            (S,  MemorySize::_16) => iced_x86::Code::Cmovs_r16_rm16,
            (S,  MemorySize::_32) => iced_x86::Code::Cmovs_r32_rm32,
            (S,  _)               => iced_x86::Code::Cmovs_r64_rm64,
            (NS, MemorySize::_16) => iced_x86::Code::Cmovns_r16_rm16,
            (NS, MemorySize::_32) => iced_x86::Code::Cmovns_r32_rm32,
            (NS, _)               => iced_x86::Code::Cmovns_r64_rm64,
            (P,  MemorySize::_16) => iced_x86::Code::Cmovp_r16_rm16,
            (P,  MemorySize::_32) => iced_x86::Code::Cmovp_r32_rm32,
            (P,  _)               => iced_x86::Code::Cmovp_r64_rm64,
            (NP, MemorySize::_16) => iced_x86::Code::Cmovnp_r16_rm16,
            (NP, MemorySize::_32) => iced_x86::Code::Cmovnp_r32_rm32,
            (NP, _)               => iced_x86::Code::Cmovnp_r64_rm64,
            (L,  MemorySize::_16) => iced_x86::Code::Cmovl_r16_rm16,
            (L,  MemorySize::_32) => iced_x86::Code::Cmovl_r32_rm32,
            (L,  _)               => iced_x86::Code::Cmovl_r64_rm64,
            (NL, MemorySize::_16) => iced_x86::Code::Cmovge_r16_rm16,
            (NL, MemorySize::_32) => iced_x86::Code::Cmovge_r32_rm32,
            (NL, _)               => iced_x86::Code::Cmovge_r64_rm64,
            (NG, MemorySize::_16) => iced_x86::Code::Cmovle_r16_rm16,
            (NG, MemorySize::_32) => iced_x86::Code::Cmovle_r32_rm32,
            (NG, _)               => iced_x86::Code::Cmovle_r64_rm64,
            (G,  MemorySize::_16) => iced_x86::Code::Cmovg_r16_rm16,
            (G,  MemorySize::_32) => iced_x86::Code::Cmovg_r32_rm32,
            (G,  _)               => iced_x86::Code::Cmovg_r64_rm64,
        };
        let instr = match &s {
            IcedOp::Reg(sr, _) => iced_x86::Instruction::with2(code, dr, Self::gpr_for_size(*sr, sz)).unwrap_or_else(|e| panic!("iced: {e}")),
            IcedOp::Mem(sm, _) => iced_x86::Instruction::with2(code, dr, sm.clone()).unwrap_or_else(|e| panic!("iced: {e}")),
            _ => return Ok(()),
        };
        self.encode_instr(instr)
    }

    fn fadd(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Addsd_xmm_xmmm64, dest, src)
    }

    fn fsub(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Subsd_xmm_xmmm64, dest, src)
    }

    fn fmul(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Mulsd_xmm_xmmm64, dest, src)
    }

    fn fdiv(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Divsd_xmm_xmmm64, dest, src)
    }

    fn fmov(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_mov(iced_x86::Code::Movsd_xmm_xmmm64, iced_x86::Code::Movsd_xmmm64_xmm, dest, src)
    }

    fn fadd_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Addss_xmm_xmmm32, dest, src)
    }

    fn fsub_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Subss_xmm_xmmm32, dest, src)
    }

    fn fmul_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Mulss_xmm_xmmm32, dest, src)
    }

    fn fdiv_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Divss_xmm_xmmm32, dest, src)
    }

    fn fmov_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_mov(iced_x86::Code::Movss_xmm_xmmm32, iced_x86::Code::Movss_xmmm32_xmm, dest, src)
    }

    fn fmin(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Minsd_xmm_xmmm64, dest, src)
    }

    fn fmax(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Maxsd_xmm_xmmm64, dest, src)
    }

    fn fmin_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Minss_xmm_xmmm32, dest, src)
    }

    fn fmax_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Maxss_xmm_xmmm32, dest, src)
    }

    fn fsqrt(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Sqrtsd_xmm_xmmm64, dest, src)
    }

    fn fsqrt_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Sqrtss_xmm_xmmm32, dest, src)
    }

    fn fcvt_s_d(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Cvtsd2ss_xmm_xmmm64, dest, src)
    }

    fn fcvt_d_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        self.fp_xmm_binop(iced_x86::Code::Cvtss2sd_xmm_xmmm32, dest, src)
    }

    fn fmov_gp_to_d(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Movq_xmm_rm64, xmm_to_iced(d), reg_to_iced(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn fmov_d_to_gp(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Movq_rm64_xmm, reg_to_iced(d), xmm_to_iced(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn fmov_gp_to_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Movd_xmm_rm32, xmm_to_iced(d), reg_to_iced32(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn fmov_s_to_gp(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Movd_rm32_xmm, reg_to_iced32(d), xmm_to_iced(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn fcmp(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(a), Some(b)) = (arg_reg(&a.concrete_mem_kind()), arg_reg(&b.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Ucomisd_xmm_xmmm64, xmm_to_iced(a), xmm_to_iced(b)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn fcmp_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, a: &(dyn crate::out::arg::MemArg + '_), b: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(a), Some(b)) = (arg_reg(&a.concrete_mem_kind()), arg_reg(&b.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Ucomiss_xmm_xmmm32, xmm_to_iced(a), xmm_to_iced(b)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn scvtf_d_x(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Cvtsi2sd_xmm_rm64, xmm_to_iced(d), reg_to_iced(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn scvtf_d_w(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Cvtsi2sd_xmm_rm32, xmm_to_iced(d), reg_to_iced32(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn scvtf_s_x(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Cvtsi2ss_xmm_rm64, xmm_to_iced(d), reg_to_iced(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn scvtf_s_w(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Cvtsi2ss_xmm_rm32, xmm_to_iced(d), reg_to_iced32(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn fcvtzs_x_d(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Cvttsd2si_r64_xmmm64, reg_to_iced(d), xmm_to_iced(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn fcvtzs_w_d(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Cvttsd2si_r32_xmmm64, reg_to_iced32(d), xmm_to_iced(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn fcvtzs_x_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Cvttss2si_r64_xmmm32, reg_to_iced(d), xmm_to_iced(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn fcvtzs_w_s(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, dest: &(dyn crate::out::arg::MemArg + '_), src: &(dyn crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
        let (Some(d), Some(s)) = (arg_reg(&dest.concrete_mem_kind()), arg_reg(&src.concrete_mem_kind())) else { return Ok(()); };
        let instr = iced_x86::Instruction::with2(iced_x86::Code::Cvttss2si_r32_xmmm32, reg_to_iced32(d), xmm_to_iced(s)).unwrap_or_else(|e| panic!("iced: {e}"));
        self.encode_instr(instr)
    }

    fn db(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch, bytes: &[u8]) -> Result<(), Self::Error> {
        self.buf.extend_from_slice(bytes);
        self.ip += bytes.len() as u64;
        Ok(())
    }

    fn get_ip(&mut self, _ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        // CALL 0; POP rax pattern — caller must handle
        Ok(())
    }
}

#[cfg(feature = "iced")]
impl<L: Clone + Ord, Context> crate::out::Writer<L, Context> for IcedWriter<L> {
    fn set_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X64Arch,
        s: L,
    ) -> Result<(), Self::Error> {
        let target = self.buf.len();
        // Apply all pending fixups that reference this label.
        let mut to_apply = alloc::vec::Vec::new();
        self.pending_fixups.retain(|fix| {
            if fix.label == s {
                to_apply.push(fix.clone());
                false
            } else {
                true
            }
        });
        for fixup in to_apply {
            let delta = target as i64 - fixup.instr_end as i64;
            assert!(
                (-(1 << 31)..(1 << 31)).contains(&delta),
                "x86 rel32 fixup out of range: delta {delta} does not fit signed 32-bit"
            );
            let rel = delta as i32;
            self.buf[fixup.patch_offset..fixup.patch_offset + 4].copy_from_slice(&rel.to_le_bytes());
            self.resolved_fixups.push(fixup);
        }
        self.labels.insert(s, target);
        Ok(())
    }

    fn lea_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X64Arch,
        dest: &(dyn crate::out::arg::MemArg + '_),
        label: L,
    ) -> Result<(), Self::Error> {
        // If label is already defined, emit immediately with correct displacement.
        if let Some(&target) = self.labels.get(&label) {
            let d = mem_kind_to_iced(&dest.concrete_mem_kind());
            let reg = Self::op_to_reg(&d);
            let instr_start = self.buf.len();
            let placeholder = iced_x86::MemoryOperand::with_base_displ(iced_x86::Register::RIP, 0);
            self.encode_instr(iced_x86::Instruction::with2(iced_x86::Code::Lea_r64_m, reg, placeholder).unwrap_or_else(|e| panic!("iced: {e}")))?;
            // LEA r64, [RIP+disp32] is always 7 bytes; disp32 at bytes [3..7].
            let instr_end = instr_start + 7;
            let rel = (target as i64 - instr_end as i64) as i32;
            self.buf[instr_start + 3..instr_end].copy_from_slice(&rel.to_le_bytes());
            self.resolved_fixups.push(IcedFixup {
                patch_offset: instr_start + 3,
                instr_end,
                label,
                kind: AsmRelocKind::X86Pcrel32,
            });
            return Ok(());
        }
        // Forward reference — emit placeholder and record fixup.
        let d = mem_kind_to_iced(&dest.concrete_mem_kind());
        let reg = Self::op_to_reg(&d);
        let instr_start = self.buf.len();
        let placeholder = iced_x86::MemoryOperand::with_base_displ(iced_x86::Register::RIP, 0);
        self.encode_instr(iced_x86::Instruction::with2(iced_x86::Code::Lea_r64_m, reg, placeholder).unwrap_or_else(|e| panic!("iced: {e}")))?;
        let instr_end = instr_start + 7;
        self.pending_fixups.push(IcedFixup { patch_offset: instr_start + 3, instr_end, label, kind: AsmRelocKind::X86Pcrel32 });
        Ok(())
    }

    fn call_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X64Arch,
        label: L,
    ) -> Result<(), Self::Error> {
        // CALL rel32: E8 XX XX XX XX (5 bytes); rel32 at bytes [1..5].
        let instr_start = self.buf.len();
        self.buf.extend_from_slice(&[0xE8, 0x00, 0x00, 0x00, 0x00]);
        self.ip += 5;
        let instr_end = instr_start + 5;
        if let Some(&target) = self.labels.get(&label) {
            let delta = target as i64 - instr_end as i64;
            assert!(
                (-(1 << 27)..(1 << 27)).contains(&delta),
                "x86 rel32 fixup out of range: delta {delta} does not fit signed 32-bit"
            );
            let rel = delta as i32;
            self.buf[instr_start + 1..instr_end].copy_from_slice(&rel.to_le_bytes());
            self.resolved_fixups.push(IcedFixup {
                patch_offset: instr_start + 1,
                instr_end,
                label,
                kind: AsmRelocKind::X86Branch32,
            });
        } else {
            self.pending_fixups.push(IcedFixup { patch_offset: instr_start + 1, instr_end, label, kind: AsmRelocKind::X86Branch32 });
        }
        Ok(())
    }

    fn jmp_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X64Arch,
        label: L,
    ) -> Result<(), Self::Error> {
        // JMP rel32: E9 XX XX XX XX (5 bytes); rel32 at bytes [1..5].
        let instr_start = self.buf.len();
        self.buf.extend_from_slice(&[0xE9, 0x00, 0x00, 0x00, 0x00]);
        self.ip += 5;
        let instr_end = instr_start + 5;
        if let Some(&target) = self.labels.get(&label) {
            let delta = target as i64 - instr_end as i64;
            assert!(
                (-(1 << 27)..(1 << 27)).contains(&delta),
                "x86 rel32 fixup out of range: delta {delta} does not fit signed 32-bit"
            );
            let rel = delta as i32;
            self.buf[instr_start + 1..instr_end].copy_from_slice(&rel.to_le_bytes());
            self.resolved_fixups.push(IcedFixup {
                patch_offset: instr_start + 1,
                instr_end,
                label,
                kind: AsmRelocKind::X86Branch32,
            });
        } else {
            self.pending_fixups.push(IcedFixup { patch_offset: instr_start + 1, instr_end, label, kind: AsmRelocKind::X86Branch32 });
        }
        Ok(())
    }

    fn jcc_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X64Arch,
        cc: crate::ConditionCode,
        label: L,
    ) -> Result<(), Self::Error> {
        use crate::ConditionCode::*;
        // Near Jcc: 0F 8X XX XX XX XX (6 bytes); rel32 at bytes [2..6].
        let opcode2: u8 = match cc {
            O  => 0x80, NO => 0x81, B  => 0x82, NB => 0x83,
            E  => 0x84, NE => 0x85, NA => 0x86, A  => 0x87,
            S  => 0x88, NS => 0x89, P  => 0x8A, NP => 0x8B,
            L  => 0x8C, NL => 0x8D, NG => 0x8E, G  => 0x8F,
        };
        let instr_start = self.buf.len();
        self.buf.extend_from_slice(&[0x0F, opcode2, 0x00, 0x00, 0x00, 0x00]);
        self.ip += 6;
        let instr_end = instr_start + 6;
        if let Some(&target) = self.labels.get(&label) {
            let delta = target as i64 - instr_end as i64;
            assert!(
                (-(1 << 27)..(1 << 27)).contains(&delta),
                "x86 rel32 fixup out of range: delta {delta} does not fit signed 32-bit"
            );
            let rel = delta as i32;
            self.buf[instr_start + 2..instr_end].copy_from_slice(&rel.to_le_bytes());
            self.resolved_fixups.push(IcedFixup {
                patch_offset: instr_start + 2,
                instr_end,
                label,
                kind: AsmRelocKind::X86Branch32,
            });
        } else {
            self.pending_fixups.push(IcedFixup { patch_offset: instr_start + 2, instr_end, label, kind: AsmRelocKind::X86Branch32 });
        }
        Ok(())
    }
}

#[cfg(feature = "rewindable-writer")]
impl<L: Clone + Ord + PartialEq> portal_solutions_asm_writer::RewindableCodeWriter<L>
    for IcedWriter<L>
{
    type Blob = IcedBlob<L>;
    type Error = core::fmt::Error;

    fn drain_after(&mut self, anchor: &L) -> Result<Self::Blob, Self::Error> {
        let anchor_offset = *self.labels.get(anchor).ok_or(core::fmt::Error)?;
        if anchor_offset > self.buf.len() {
            return Err(core::fmt::Error);
        }
        let mut blob_labels = BTreeMap::new();
        for (label, &offset) in &self.labels {
            if offset > anchor_offset {
                blob_labels.insert(label.clone(), offset - anchor_offset);
            }
        }
        let mut blob_fixups = Vec::new();
        for fixup in &self.pending_fixups {
            if fixup.instr_end > anchor_offset {
                if fixup.patch_offset < anchor_offset {
                    return Err(core::fmt::Error);
                }
                blob_fixups.push(IcedFixup {
                    patch_offset: fixup.patch_offset - anchor_offset,
                    instr_end: fixup.instr_end - anchor_offset,
                    label: fixup.label.clone(),
                    kind: fixup.kind,
                });
            }
        }
        let mut blob_resolved_fixups = Vec::new();
        for fixup in &self.resolved_fixups {
            if fixup.instr_end > anchor_offset {
                if fixup.patch_offset < anchor_offset {
                    return Err(core::fmt::Error);
                }
                blob_resolved_fixups.push(IcedFixup {
                    patch_offset: fixup.patch_offset - anchor_offset,
                    instr_end: fixup.instr_end - anchor_offset,
                    label: fixup.label.clone(),
                    kind: fixup.kind,
                });
            }
        }

        let bytes = self.buf[anchor_offset..].to_vec();
        let ip = self.ip.checked_sub(bytes.len() as u64).ok_or(core::fmt::Error)?;
        let hash = Self::hash_blob(&bytes);
        self.buf.truncate(anchor_offset);
        self.ip = ip;
        self.labels.retain(|_, offset| *offset <= anchor_offset);
        self.pending_fixups.retain(|fixup| fixup.instr_end <= anchor_offset);
        self.resolved_fixups.retain(|fixup| fixup.instr_end <= anchor_offset);
        Ok(IcedBlob {
            bytes,
            labels: blob_labels,
            pending_fixups: blob_fixups,
            resolved_fixups: blob_resolved_fixups,
            hash,
        })
    }

    fn rewind_after(&mut self, anchor: &L) -> Result<(), Self::Error> {
        drop(self.drain_after(anchor)?);
        Ok(())
    }

    fn append_blob(&mut self, blob: Self::Blob) -> Result<(), Self::Error> {
        let base = self.buf.len();
        for label in blob.labels.keys() {
            if self.labels.contains_key(label) {
                return Err(core::fmt::Error);
            }
        }
        for fixup in blob.pending_fixups.iter().chain(blob.resolved_fixups.iter()) {
            if fixup.patch_offset + 4 > blob.bytes.len() || fixup.instr_end > blob.bytes.len() {
                return Err(core::fmt::Error);
            }
        }
        for fixup in &blob.resolved_fixups {
            if !self.labels.contains_key(&fixup.label) && !blob.labels.contains_key(&fixup.label) {
                return Err(core::fmt::Error);
            }
        }
        let ip = self.ip.checked_add(blob.bytes.len() as u64).ok_or(core::fmt::Error)?;
        self.buf.extend_from_slice(&blob.bytes);
        for (label, offset) in blob.labels {
            self.labels.insert(label, base + offset);
        }
        for fixup in blob.pending_fixups {
            self.pending_fixups.push(IcedFixup {
                patch_offset: base + fixup.patch_offset,
                instr_end: base + fixup.instr_end,
                label: fixup.label,
                kind: fixup.kind,
            });
        }
        for fixup in blob.resolved_fixups {
            let target = *self.labels.get(&fixup.label).ok_or(core::fmt::Error)?;
            let patch_offset = base + fixup.patch_offset;
            let instr_end = base + fixup.instr_end;
            let rel = (target as i64 - instr_end as i64) as i32;
            self.buf[patch_offset..patch_offset + 4].copy_from_slice(&rel.to_le_bytes());
            self.resolved_fixups.push(IcedFixup {
                patch_offset,
                instr_end,
                label: fixup.label,
                kind: fixup.kind,
            });
        }
        self.ip = ip;
        Ok(())
    }

    fn blob_hash(&self, blob: &Self::Blob) -> portal_solutions_asm_writer::CodeHash {
        blob.hash
    }

    fn blob_len(&self, blob: &Self::Blob) -> usize {
        blob.bytes.len()
    }

    fn blob_eq(&self, left: &Self::Blob, right: &Self::Blob) -> bool {
        left.bytes == right.bytes
            && left.labels == right.labels
            && left.pending_fixups == right.pending_fixups
            && left.resolved_fixups == right.resolved_fixups
    }
}

#[cfg(feature = "iced")]
/// Minimal, flexible frontend for one‑the‑fly decoding using iced-x86.
///
/// This type wraps a `Writer` and provides a streaming decoder loop. It
/// does not attempt to translate every iced instruction itself — instead it
/// invokes a user-provided handler for each decoded `iced_x86::Instruction`.
/// The handler can then dispatch to the `Writer` trait methods (there is a
/// convenience `handler` example in docs). An optional `inline_data_hook`
/// can claim ranges of bytes to be emitted via `Writer::db` instead of
/// decoding them as instructions.
#[cfg(feature = "iced")]
pub struct IcedFrontend<'a, W, L, H, D, Context>
where
    W: crate::out::Writer<L, Context> + 'a,
{
    /// Underlying writer to dispatch translated instructions to.
    pub writer: &'a mut W,
    /// Architecture configuration passed to writer when needed.
    pub arch: crate::X64Arch,
    /// Map of IP addresses to labels for RIP-relative jumps.
    pub labels: alloc::collections::BTreeMap<u64, L>,
    /// Instruction handler called for each decoded instruction.
    pub handler: H,
    /// Optional hook to detect inline data. Given a slice at current
    /// position and the virtual IP, return `Some(n)` to claim `n` bytes
    /// as data (these bytes will be emitted via `Writer::db`) or `None` to
    /// let the decoder try to decode an instruction.
    pub inline_data_hook: Option<D>,
    phantom: core::marker::PhantomData<Context>,
}

#[cfg(feature = "iced")]
impl<'a, Context, W, L: Ord + Clone + Display + From<u64>, H, D>
    IcedFrontend<'a, W, L, H, D, Context>
where
    W: crate::out::Writer<L, Context> + 'a,
    H: FnMut(
        &mut W,
        &mut Context,
        &crate::X64Arch,
        &mut alloc::collections::BTreeMap<u64, L>,
        &iced_x86::Instruction,
        u64,
        &[u8],
    ) -> Result<(), W::Error>,
    D: FnMut(&[u8], &mut Context, u64) -> Option<usize>,
{
    /// Create a new frontend.
    pub fn new(writer: &'a mut W, arch: crate::X64Arch, handler: H) -> Self {
        Self {
            writer,
            arch,
            labels: alloc::collections::BTreeMap::new(),
            handler,
            inline_data_hook: None,
            phantom: core::marker::PhantomData,
        }
    }

    /// Set or replace the inline-data detection hook.
    pub fn set_inline_hook(&mut self, hook: D) {
        self.inline_data_hook = Some(hook);
    }

    /// Create a new frontend with the default instruction handler.
    ///
    /// The default handler translates as many iced instructions as feasible
    /// to Writer calls, falling back to emitting raw bytes for unsupported instructions.
    pub fn with_default_handler(
        writer: &'a mut W,
        arch: crate::X64Arch,
    ) -> IcedFrontend<
        'a,
        W,
        L,
        impl FnMut(
            &mut W,
            &mut Context,
            &crate::X64Arch,
            &mut alloc::collections::BTreeMap<u64, L>,
            &iced_x86::Instruction,
            u64,
            &[u8],
        ) -> Result<(), W::Error>,
        D,
        Context,
    >
    where
        L: From<u64> + Clone + core::fmt::Display,
    {
        let handler = move |w: &mut W,
                            ctx: &mut Context,
                            a: &crate::X64Arch,
                            labels: &mut alloc::collections::BTreeMap<u64, L>,
                            i: &iced_x86::Instruction,
                            ip: u64,
                            rb: &[u8]| {
            default_instruction_handler(w, ctx, a, labels, i, ip, rb)
        };
        IcedFrontend {
            writer,
            arch,
            labels: alloc::collections::BTreeMap::new(),
            handler,
            inline_data_hook: None,
            phantom: core::marker::PhantomData,
        }
    }

    /// Process the provided bytes starting at the given virtual `base_ip`.
    ///
    /// This decodes instructions sequentially and calls the handler for each
    /// instruction. If an `inline_data_hook` is installed and claims a range
    /// of bytes, those bytes are emitted via `Writer::db` and decoding
    /// resumes after them.
    pub fn process_bytes(
        &mut self,
        ctx: &mut Context,
        base_ip: u64,
        bytes: &[u8],
    ) -> Result<(), W::Error> {
        let mut pos: usize = 0;
        let len = bytes.len();
        while pos < len {
            let current_ip = base_ip + pos as u64;
            // Set label if this IP is a jump target
            if let Some(label) = self.labels.get(&current_ip) {
                self.writer.set_label(ctx, self.arch, label.clone())?;
            }

            // Inline-data hook takes precedence
            if let Some(hook) = &mut self.inline_data_hook {
                if let Some(n) = hook(&bytes[pos..], ctx, current_ip) {
                    let take = core::cmp::min(n, len - pos);
                    // Emit as raw data bytes
                    self.writer.db(ctx, self.arch, &bytes[pos..pos + take])?;
                    pos += take;
                    continue;
                }
            }

            // Decode one instruction starting at bytes[pos..]
            let slice = &bytes[pos..];
            let mut decoder =
                iced_x86::Decoder::with_ip(64, slice, current_ip, iced_x86::DecoderOptions::NONE);
            // Decode one instruction
            let instr = decoder.decode();
            let consumed = decoder.position();
            if consumed == 0 {
                // Defensive: if decoder consumed nothing, treat remaining bytes
                // as data to avoid infinite loop.
                self.writer.db(ctx, self.arch, slice)?;
                break;
            }
            // Conservatively create and set label for this instruction start if not already present
            if !self.labels.contains_key(&current_ip) {
                let label = L::from(current_ip);
                self.labels.insert(current_ip, label.clone());
                self.writer.set_label(ctx, self.arch, label)?;
            }
            // Call handler to translate the iced instruction into Writer calls.
            (self.handler)(
                self.writer,
                ctx,
                &self.arch,
                &mut self.labels,
                &instr,
                current_ip,
                &slice[..consumed],
            )?;
            pos += consumed;
        }
        Ok(())
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(all(test, feature = "iced"))]
mod tests {
    use super::*;
    use alloc::vec;
    use crate::out::Writer as _;
    #[cfg(feature = "rewindable-writer")]
    use portal_solutions_asm_writer::RewindableCodeWriter as _;

    #[test]
    fn set_label_records_byte_offset() {
        let arch = crate::X64Arch::default();
        let mut ctx = ();
        let mut w: IcedWriter<u32> = IcedWriter::new(0);

        // HLT is 1 byte (0xF4); emit two of them
        w.hlt(&mut ctx, arch).unwrap();
        w.hlt(&mut ctx, arch).unwrap();
        assert_eq!(w.offset(), 2);

        // Record label 99 at offset 2
        w.set_label(&mut ctx, arch, 99u32).unwrap();

        // Emit one more HLT
        w.hlt(&mut ctx, arch).unwrap();

        let (bytes, labels) = w.into_parts();
        assert_eq!(bytes.len(), 3);
        assert_eq!(labels[&99u32], 2);
    }

    #[test]
    fn fp_emitters_match_clang_encodings() {
        // Ground truth: each instruction assembled with `clang -arch x86_64`.
        // reg0 -> XMM0/RAX/EAX, reg1 -> XMM1; the opcode/method picks the file.
        use crate::out::WriterCore as _;
        let arch = crate::X64Arch::default();
        let reg = |n: u8| {
            MemArgKind::NoMem(ArgKind::Reg { reg: Reg(n), size: MemorySize::_64 })
        };
        let r0 = reg(0);
        let r1 = reg(1);
        macro_rules! one {
            ($m:ident ( $($a:expr),* ) => $bytes:expr) => {{
                let mut w: IcedWriter<u32> = IcedWriter::new(0);
                let mut ctx = ();
                w.$m(&mut ctx, arch $(, $a)*).unwrap();
                let (bytes, _labels) = w.into_parts();
                assert_eq!(&bytes[..], &$bytes[..], concat!(stringify!($m), " encoding mismatch"));
            }};
        }
        one!(fadd(&r0, &r1) => [0xf2, 0x0f, 0x58, 0xc1]);
        one!(fadd_s(&r0, &r1) => [0xf3, 0x0f, 0x58, 0xc1]);
        one!(fmov_gp_to_d(&r0, &r0) => [0x66, 0x48, 0x0f, 0x6e, 0xc0]);
        one!(fmov_d_to_gp(&r0, &r0) => [0x66, 0x48, 0x0f, 0x7e, 0xc0]);
        one!(fmov_gp_to_s(&r0, &r0) => [0x66, 0x0f, 0x6e, 0xc0]);
        one!(fmov_s_to_gp(&r0, &r0) => [0x66, 0x0f, 0x7e, 0xc0]);
        one!(fsqrt(&r0, &r1) => [0xf2, 0x0f, 0x51, 0xc1]);
        one!(fmin(&r0, &r1) => [0xf2, 0x0f, 0x5d, 0xc1]);
        one!(fmax(&r0, &r1) => [0xf2, 0x0f, 0x5f, 0xc1]);
        one!(fcmp(&r0, &r1) => [0x66, 0x0f, 0x2e, 0xc1]);
        one!(scvtf_d_x(&r0, &r0) => [0xf2, 0x48, 0x0f, 0x2a, 0xc0]);
        one!(scvtf_d_w(&r0, &r0) => [0xf2, 0x0f, 0x2a, 0xc0]);
        one!(fcvtzs_x_d(&r0, &r0) => [0xf2, 0x48, 0x0f, 0x2c, 0xc0]);
        one!(fcvtzs_w_d(&r0, &r0) => [0xf2, 0x0f, 0x2c, 0xc0]);
        one!(fcvt_d_s(&r0, &r1) => [0xf3, 0x0f, 0x5a, 0xc1]); // cvtss2sd
        one!(fcvt_s_d(&r0, &r1) => [0xf2, 0x0f, 0x5a, 0xc1]); // cvtsd2ss
    }

    #[cfg(feature = "rewindable-writer")]
    #[test]
    fn drain_append_restores_bytes_ip_and_forward_fixups() {
        let arch = crate::X64Arch::default();
        let mut ctx = ();
        let mut w: IcedWriter<u32> = IcedWriter::new(0x1000);
        w.set_label(&mut ctx, arch, 1).unwrap();
        w.call_label(&mut ctx, arch, 2).unwrap();
        w.hlt(&mut ctx, arch).unwrap();

        let blob = w.drain_after(&1).unwrap();
        assert_eq!(w.offset(), 0);
        assert_eq!(w.ip, 0x1000);
        assert_eq!(w.blob_len(&blob), 6);
        w.append_blob(blob).unwrap();
        assert_eq!(w.offset(), 6);
        w.set_label(&mut ctx, arch, 2).unwrap();
        assert_eq!(w.into_bytes(), vec![0xE8, 1, 0, 0, 0, 0xF4]);
    }

    #[cfg(feature = "rewindable-writer")]
    #[test]
    fn drained_backward_branch_is_rebased_when_appended() {
        let arch = crate::X64Arch::default();
        let mut ctx = ();
        let mut w: IcedWriter<u32> = IcedWriter::new(0);
        w.set_label(&mut ctx, arch, 1).unwrap();
        w.hlt(&mut ctx, arch).unwrap();
        w.set_label(&mut ctx, arch, 2).unwrap();
        w.jmp_label(&mut ctx, arch, 1).unwrap();
        let blob = w.drain_after(&2).unwrap();
        w.hlt(&mut ctx, arch).unwrap();
        w.append_blob(blob).unwrap();
        assert_eq!(w.into_bytes(), vec![0xF4, 0xF4, 0xE9, 0xF9, 0xFF, 0xFF, 0xFF]);
    }

    #[cfg(feature = "rewindable-writer")]
    #[test]
    fn rewind_discards_suffix_and_keeps_anchor() {
        let arch = crate::X64Arch::default();
        let mut ctx = ();
        let mut w: IcedWriter<u32> = IcedWriter::new(0);
        w.hlt(&mut ctx, arch).unwrap();
        w.set_label(&mut ctx, arch, 1).unwrap();
        w.call_label(&mut ctx, arch, 2).unwrap();
        w.rewind_after(&1).unwrap();
        assert_eq!(w.offset(), 1);
        assert_eq!(w.labels[&1], 1);
        assert!(w.pending_fixups.is_empty());
        assert_eq!(w.into_bytes(), vec![0xF4]);
    }

    #[test]
    fn unresolved_external_call_becomes_reloc() {
        let arch = crate::X64Arch::default();
        let mut ctx = ();
        let mut w: IcedWriter<u32> = IcedWriter::new(0);

        // One internal target (label 1, defined) and one external (label 7, never set).
        w.hlt(&mut ctx, arch).unwrap();            // offset 0
        w.call_label(&mut ctx, arch, 7u32).unwrap(); // external: E8 at offset 1, rel32 at [2..6]
        w.set_label(&mut ctx, arch, 1u32).unwrap();  // defines label 1 at offset 6
        w.jmp_label(&mut ctx, arch, 1u32).unwrap();  // internal: resolves immediately

        let (bytes, labels, relocs) = w.into_parts_with_relocs();
        assert_eq!(labels[&1u32], 6);
        // Exactly one unresolved reloc, for the external call to label 7.
        assert_eq!(relocs.len(), 1);
        let r = &relocs[0];
        assert_eq!(r.label, 7u32);
        assert_eq!(r.kind, AsmRelocKind::X86Branch32);
        assert_eq!(r.byte_offset, 2); // rel32 field of the CALL at offset 1
        assert_eq!(r.addend, -4);     // patch_offset(2) - instr_end(6)
        // The external rel32 field is left zeroed for the linker to fill.
        assert_eq!(&bytes[2..6], &[0, 0, 0, 0]);
    }
}
