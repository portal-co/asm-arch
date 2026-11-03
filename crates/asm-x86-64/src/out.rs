//! Instruction output generation.
//!
//! This module provides traits and implementations for generating x86-64 assembly
//! instructions. The core abstractions are:
//!
//! - [`WriterCore`]: Core trait for emitting individual instructions
//! - [`Writer`]: Extended trait that adds label support
//!
//! # Modules
//!
//! - [`arg`]: Argument and memory operand types
//! - [`asm`]: Assembly text output implementations

use core::error::Error;

use crate::{
    out::arg::{Arg, MemArg},
    *,
};
// use alloc::boxed::Box;

/// Argument types for instruction operands.
pub mod arg;
/// Assembly text output implementations.
pub mod asm;

#[cfg(feature = "iced")]
pub mod iced;

/// Core trait for writing x86-64 instructions.
///
/// Implementors of this trait can emit individual x86-64 instructions.
/// The trait is designed to be object-safe where possible.
pub trait WriterCore<Context> {
    /// The error type returned by instruction emission methods.
    type Error: Error;

    /// Emits a HLT (halt) instruction.
    #[track_caller]
    fn hlt(&mut self, ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        todo!("hlt instruction not implemented")
    }

    /// Emits an XCHG (exchange) instruction.
    ///
    /// Exchanges the values in `dest` and `src`.
    #[track_caller]
    fn xchg(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("xchg instruction not implemented")
    }

    /// Emits a MOV (move) instruction.
    ///
    /// Copies the value from `src` to `dest`.
    #[track_caller]
    fn mov(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("mov instruction not implemented")
    }

    /// Emits a SUB (subtract) instruction.
    ///
    /// Subtracts `b` from `a` and stores the result in `a`.
    #[track_caller]
    fn sub(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("sub instruction not implemented")
    }

    /// Emits an ADD (add) instruction.
    ///
    /// Adds `b` to `a` and stores the result in `a`.
    #[track_caller]
    fn add(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("add instruction not implemented")
    }

    /// Emits a MOVSX (move with sign-extend) instruction.
    ///
    /// Copies the value from `src` to `dest` with sign extension.
    #[track_caller]
    fn movsx(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("movsx instruction not implemented")
    }

    /// Emits a MOVZX (move with zero-extend) instruction.
    ///
    /// Copies the value from `src` to `dest` with zero extension.
    #[track_caller]
    fn movzx(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("movzx instruction not implemented")
    }

    /// Emits a PUSH instruction.
    #[track_caller]
    fn push(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("push instruction not implemented")
    }

    /// Emits a POP instruction.
    #[track_caller]
    fn pop(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("pop instruction not implemented")
    }

    /// Emits a PUSHF (push flags) instruction.
    #[track_caller]
    fn pushf(&mut self, ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        todo!("pushf instruction not implemented")
    }

    /// Emits a POPF (pop flags) instruction.
    #[track_caller]
    fn popf(&mut self, ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        todo!("popf instruction not implemented")
    }

    /// Emits a CALL instruction.
    #[track_caller]
    fn call(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("call instruction not implemented")
    }

    /// Emits a JMP (unconditional jump) instruction.
    #[track_caller]
    fn jmp(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("jmp instruction not implemented")
    }

    /// Emits a CMP (compare) instruction.
    ///
    /// Compares `a` with `b` by computing `a - b` and setting flags.
    #[track_caller]
    fn cmp(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("cmp instruction not implemented")
    }

    /// Emits a CMP (compare with zero) instruction.
    #[track_caller]
    fn cmp0(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("cmp0 instruction not implemented")
    }

    /// Emits a CMOVcc (conditional move) instruction for 64-bit operands.
    #[track_caller]
    fn cmovcc(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _cond: ConditionCode,
        _op: &(dyn MemArg + '_),
        _val: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("cmovcc instruction not implemented")
    }

    /// Emits a ROL (rotate left). The count operand is an immediate or CL
    /// (the hardware masks it to the operand width).
    #[track_caller]
    fn rol(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("rol instruction not implemented")
    }

    /// Emits a ROR (rotate right). Same count rules as [`rol`].
    #[track_caller]
    fn ror(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("ror instruction not implemented")
    }

    /// Emits a TZCNT (count trailing zeros; BMI1). `TZCNT r64, rm64` is the
    /// `REP BSF` encoding: on pre-BMI CPUs it decodes as plain BSF, which
    /// differs only for a zero input (BSF leaves the destination
    /// unmodified; TZCNT yields the operand size — the behavior WASM's
    /// `ctz` requires). The naive backend targets machines with BMI1.
    #[track_caller]
    fn tzcnt(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dst: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("tzcnt instruction not implemented")
    }

    /// Emits a LZCNT (count leading zeros; ABM/BMI1-era). Same zero-input
    /// note as [`tzcnt`] relative to BSR.
    #[track_caller]
    fn lzcnt(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dst: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("lzcnt instruction not implemented")
    }

    /// Emits a POPCNT (population count; SSE4.2-era POPCNT feature flag).
    #[track_caller]
    fn popcnt(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dst: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("popcnt instruction not implemented")
    }

    /// Emits a NOT (bitwise complement) instruction.
    #[track_caller]
    fn not(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("not instruction not implemented")
    }

    /// Emits a LEA (load effective address) instruction.
    #[track_caller]
    fn lea(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("lea instruction not implemented")
    }

    /// Emits instructions to get the current instruction pointer.
    #[track_caller]
    fn get_ip(&mut self, ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        todo!("get_ip instruction not implemented")
    }

    /// Emits a RET (return) instruction.
    #[track_caller]
    fn ret(&mut self, ctx: &mut Context, _cfg: crate::X64Arch) -> Result<(), Self::Error> {
        todo!("ret instruction not implemented")
    }

    /// Emits a MOV instruction with a 64-bit immediate value.
    #[track_caller]
    fn mov64(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _r: &(dyn MemArg + '_),
        _val: u64,
    ) -> Result<(), Self::Error> {
        todo!("mov64 instruction not implemented")
    }

    /// Emits a MUL (unsigned multiply) instruction.
    #[track_caller]
    fn mul(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("mul instruction not implemented")
    }

    /// Emits a DIV (unsigned divide) instruction.
    #[track_caller]
    fn div(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("div instruction not implemented")
    }

    /// Emits an IDIV (signed divide) instruction.
    #[track_caller]
    fn idiv(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("idiv instruction not implemented")
    }

    /// Emits an AND (bitwise AND) instruction.
    #[track_caller]
    fn and(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("and instruction not implemented")
    }

    /// Emits an OR (bitwise OR) instruction.
    #[track_caller]
    fn or(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("or instruction not implemented")
    }

    /// Emits an XOR (bitwise exclusive OR) instruction.
    #[track_caller]
    fn eor(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("eor instruction not implemented")
    }

    /// Emits a SHL (shift left) instruction.
    #[track_caller]
    fn shl(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("shl instruction not implemented")
    }

    /// Emits a SHR (shift right) instruction.
    #[track_caller]
    fn shr(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("shr instruction not implemented")
    }

    /// Emits a SAR (arithmetic shift right) instruction.
    ///
    /// Shifts `a` right by `b` bits, preserving the sign bit.
    #[track_caller]
    fn sar(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("sar instruction not implemented")
    }

    /// Emits an ADD instruction for floating point values.
    #[track_caller]
    fn fadd(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fadd instruction not implemented")
    }

    /// Emits a SUB instruction for floating point values.
    #[track_caller]
    fn fsub(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fsub instruction not implemented")
    }

    /// Emits a MUL instruction for floating point values.
    #[track_caller]
    fn fmul(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fmul instruction not implemented")
    }

    /// Emits a DIV instruction for floating point values.
    #[track_caller]
    fn fdiv(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fdiv instruction not implemented")
    }

    /// Emits a MOV instruction for floating point values.
    #[track_caller]
    fn fmov(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fmov instruction not implemented")
    }

    /// Emits an ADDSS instruction (single-precision FP add).
    #[track_caller]
    fn fadd_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fadd_s instruction not implemented")
    }

    /// Emits a SUBSS instruction (single-precision FP sub).
    #[track_caller]
    fn fsub_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fsub_s instruction not implemented")
    }

    /// Emits a MULSS instruction (single-precision FP mul).
    #[track_caller]
    fn fmul_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmul_s instruction not implemented")
    }

    /// Emits a DIVSS instruction (single-precision FP div).
    #[track_caller]
    fn fdiv_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fdiv_s instruction not implemented")
    }

    /// Emits a MOVSS instruction (single-precision FP move).
    #[track_caller]
    fn fmov_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_s instruction not implemented")
    }

    /// Emits a MINSD instruction (double-precision FP min).
    #[track_caller]
    fn fmin(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmin instruction not implemented")
    }

    /// Emits a MAXSD instruction (double-precision FP max).
    #[track_caller]
    fn fmax(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmax instruction not implemented")
    }

    /// Emits a MINSS instruction (single-precision FP min).
    #[track_caller]
    fn fmin_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmin_s instruction not implemented")
    }

    /// Emits a MAXSS instruction (single-precision FP max).
    #[track_caller]
    fn fmax_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmax_s instruction not implemented")
    }

    /// Emits a SQRTSD instruction (double-precision FP sqrt).
    #[track_caller]
    fn fsqrt(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fsqrt instruction not implemented")
    }

    /// Emits a SQRTSS instruction (single-precision FP sqrt).
    #[track_caller]
    fn fsqrt_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fsqrt_s instruction not implemented")
    }

    /// Emits a CVTSD2SS instruction (double -> single).
    #[track_caller]
    fn fcvt_s_d(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvt_s_d instruction not implemented")
    }

    /// Emits a CVTSS2SD instruction (single -> double).
    #[track_caller]
    fn fcvt_d_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvt_d_s instruction not implemented")
    }

    /// Emits a MOVQ xmm, r64 instruction (GP -> double XMM).
    #[track_caller]
    fn fmov_gp_to_d(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_gp_to_d instruction not implemented")
    }

    /// Emits a MOVQ r64, xmm instruction (double XMM -> GP).
    #[track_caller]
    fn fmov_d_to_gp(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_d_to_gp instruction not implemented")
    }

    /// Emits a MOVD xmm, r32 instruction (GP -> single XMM).
    #[track_caller]
    fn fmov_gp_to_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_gp_to_s instruction not implemented")
    }

    /// Emits a MOVD r32, xmm instruction (single XMM -> GP).
    #[track_caller]
    fn fmov_s_to_gp(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_s_to_gp instruction not implemented")
    }

    /// Emits a UCOMISD instruction (double-precision FP compare `a`, `b`).
    #[track_caller]
    fn fcmp(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcmp instruction not implemented")
    }

    /// Emits a UCOMISS instruction (single-precision FP compare `a`, `b`).
    #[track_caller]
    fn fcmp_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcmp_s instruction not implemented")
    }

    /// Emits CVTSI2SD xmm, r64 (signed i64 -> double).
    #[track_caller]
    fn scvtf_d_x(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("scvtf_d_x instruction not implemented")
    }

    /// Emits CVTSI2SD xmm, r32 (signed i32 -> double).
    #[track_caller]
    fn scvtf_d_w(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("scvtf_d_w instruction not implemented")
    }

    /// Emits CVTSI2SS xmm, r64 (signed i64 -> single).
    #[track_caller]
    fn scvtf_s_x(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("scvtf_s_x instruction not implemented")
    }

    /// Emits CVTSI2SS xmm, r32 (signed i32 -> single).
    #[track_caller]
    fn scvtf_s_w(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("scvtf_s_w instruction not implemented")
    }

    /// Emits CVTTSD2SI r64, xmm (double -> signed i64, truncating).
    #[track_caller]
    fn fcvtzs_x_d(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzs_x_d instruction not implemented")
    }

    /// Emits CVTTSD2SI r32, xmm (double -> signed i32, truncating).
    #[track_caller]
    fn fcvtzs_w_d(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzs_w_d instruction not implemented")
    }

    /// Emits CVTTSS2SI r64, xmm (single -> signed i64, truncating).
    #[track_caller]
    fn fcvtzs_x_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzs_x_s instruction not implemented")
    }

    /// Emits CVTTSS2SI r32, xmm (single -> signed i32, truncating).
    #[track_caller]
    fn fcvtzs_w_s(&mut self, ctx: &mut Context, _cfg: crate::X64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzs_w_s instruction not implemented")
    }

    /// Emits raw bytes as data.
    ///
    /// Generates a `.byte` directive (or equivalent) for the given bytes.
    #[track_caller]
    fn db(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _bytes: &[u8],
    ) -> Result<(), Self::Error> {
        todo!("db directive not implemented")
    }

    /// Returns the current byte offset into the output stream, if tracked.
    ///
    /// Text-mode writers return `None`. Binary writers (e.g. iced) return
    /// `Some(n)` where `n` is the number of bytes emitted so far.
    fn current_offset(&self) -> Option<usize> {
        None
    }

    /// Emits alignment padding to the next `alignment`-byte boundary.
    ///
    /// For text writers this emits a `.balign` assembler directive and the
    /// assembler fills the gap with NOPs. For binary writers, NOP instructions
    /// are emitted directly until the offset is aligned.
    #[track_caller]
    fn align_to(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _alignment: usize,
    ) -> Result<(), Self::Error> {
        todo!("align_to not implemented")
    }
}

/// Extended writer trait with label support.
///
/// This trait extends [`WriterCore`] with methods for working with labels,
/// enabling structured control flow in generated code.
pub trait Writer<L, Context>: WriterCore<Context> {
    /// Sets a label at the current position.
    #[track_caller]
    fn set_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _s: L,
    ) -> Result<(), Self::Error> {
        todo!("set_label not implemented")
    }

    /// Emits a LEA instruction that loads the address of a label.
    #[track_caller]
    fn lea_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _dest: &(dyn MemArg + '_),
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("lea_label not implemented")
    }

    /// Emits a CALL instruction to a label.
    #[track_caller]
    fn call_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("call_label not implemented")
    }

    /// Emits an unconditional jump to a label.
    #[track_caller]
    fn jmp_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("jmp_label not implemented")
    }

    /// Emits a conditional jump to a label.
    #[track_caller]
    fn jcc_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::X64Arch,
        _cc: crate::ConditionCode,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("jcc_label not implemented")
    }
}
#[macro_export]
macro_rules! writer_dispatch {
    ($( [ $($t:tt)* ] [$($u:tt)*] $ty:ty => $e:ty [$l:ty] [$ctx:ty] [$wrapped:ty]),*) => {
        const _: () = {
            $(
                impl<$($t)*> $crate::out::WriterCore<$ctx> for $ty{
                    type Error = $e;
                    fn hlt(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(),Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::hlt(&mut **self, ctx, cfg)
                    }
                    fn xchg(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::xchg(&mut **self, ctx, cfg, dest, src)
                    }
                    fn push(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::push(&mut **self, ctx, cfg, op)
                    }
                    fn pop(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::pop(&mut **self, ctx, cfg, op)
                    }
                    fn pushf(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::pushf(&mut **self, ctx, cfg)
                    }
                    fn popf(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::popf(&mut **self, ctx, cfg)
                    }
                    fn call(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::call(&mut **self, ctx, cfg,op)
                    }
                    fn jmp(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::jmp(&mut **self, ctx, cfg,op)
                    }
                    fn cmp(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::cmp(&mut **self, ctx, cfg,a,b)
                    }
                    fn cmp0(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::cmp0(&mut **self, ctx, cfg,op)
                    }
                    fn cmovcc(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch,cc: $crate::ConditionCode, op: &(dyn $crate::out::arg::MemArg + '_),val: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::cmovcc(&mut **self, ctx, cfg,cc,op,val)
                    }
                    fn lea(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch,
                        dest: &(dyn $crate::out::arg::MemArg + '_),
                        src: &(dyn $crate::out::arg::MemArg + '_),

                    ) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::lea(&mut **self, ctx, cfg, dest, src)
                    }

                    fn get_ip(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::get_ip(&mut **self, ctx, cfg)
                    }
                    fn ret(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ret(&mut **self, ctx, cfg)
                    }
                    fn mov64(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, r: &(dyn $crate::out::arg::MemArg + '_), val: u64) -> $crate::__::core::result::Result<(),Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mov64(&mut **self, ctx, cfg,r,val)
                    }
                    fn mov(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mov(&mut **self, ctx, cfg,dest,src)
                    }
                    fn rol(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::rol(&mut **self, ctx, cfg, a, b)
                    }
                    fn ror(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ror(&mut **self, ctx, cfg, a, b)
                    }
                    fn tzcnt(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dst: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::tzcnt(&mut **self, ctx, cfg, dst, src)
                    }
                    fn lzcnt(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dst: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::lzcnt(&mut **self, ctx, cfg, dst, src)
                    }
                    fn popcnt(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dst: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::popcnt(&mut **self, ctx, cfg, dst, src)
                    }
                    fn not(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::not(&mut **self, ctx, cfg,op)
                    }
                    fn mul(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mul(&mut **self, ctx, cfg,a,b)
                    }
                    fn div(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::div(&mut **self, ctx, cfg,a,b)
                    }
                    fn idiv(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::idiv(&mut **self, ctx, cfg,a,b)
                    }
                    fn and(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::and(&mut **self, ctx, cfg,a,b)
                    }
                    fn or(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::or(&mut **self, ctx, cfg,a,b)
                    }
                    fn eor(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::eor(&mut **self, ctx, cfg,a,b)
                    }
                    fn shl(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::shl(&mut **self, ctx, cfg,a,b)
                    }
                    fn shr(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::shr(&mut **self, ctx, cfg,a,b)
                    }
                    fn sar(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::sar(&mut **self, ctx, cfg,a,b)
                    }
                    fn sub(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::sub(&mut **self, ctx, cfg,a,b)
                    }
                    fn add(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::add(&mut **self, ctx, cfg,a,b)
                    }
                    fn movsx(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::movsx(&mut **self, ctx, cfg,dest,src)
                    }
                    fn movzx(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::movzx(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fadd(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fadd(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fsub(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fsub(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmul(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmul(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fdiv(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fdiv(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmov(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fadd_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fadd_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fsub_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fsub_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmul_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmul_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fdiv_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fdiv_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmov_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmin(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmin(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmax(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmax(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmin_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmin_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmax_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmax_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fsqrt(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fsqrt(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fsqrt_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fsqrt_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fcvt_s_d(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvt_s_d(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fcvt_d_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvt_d_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmov_gp_to_d(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_gp_to_d(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmov_d_to_gp(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_d_to_gp(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmov_gp_to_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_gp_to_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fmov_s_to_gp(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_s_to_gp(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fcmp(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcmp(&mut **self, ctx, cfg,a,b)
                    }
                    fn fcmp_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcmp_s(&mut **self, ctx, cfg,a,b)
                    }
                    fn scvtf_d_x(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::scvtf_d_x(&mut **self, ctx, cfg,dest,src)
                    }
                    fn scvtf_d_w(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::scvtf_d_w(&mut **self, ctx, cfg,dest,src)
                    }
                    fn scvtf_s_x(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::scvtf_s_x(&mut **self, ctx, cfg,dest,src)
                    }
                    fn scvtf_s_w(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::scvtf_s_w(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fcvtzs_x_d(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzs_x_d(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fcvtzs_w_d(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzs_w_d(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fcvtzs_x_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzs_x_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn fcvtzs_w_s(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzs_w_s(&mut **self, ctx, cfg,dest,src)
                    }
                    fn db(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, bytes: &[u8]) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::db(&mut **self, ctx, cfg,bytes)
                    }
                    fn current_offset(&self) -> ::core::option::Option<usize> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::current_offset(&**self)
                    }
                    fn align_to(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, alignment: usize) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::align_to(&mut **self, ctx, cfg, alignment)
                    }
                }
                impl<$($u)*>$crate::out::Writer<$l, $ctx> for $ty{

                    fn set_label(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, s: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::set_label(&mut **self, ctx, cfg, s)
                    }
                    fn lea_label(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                       <$wrapped as $crate::out::Writer<$l, $ctx>>::lea_label(&mut **self, ctx, cfg, dest, label)
                    }
                    fn call_label(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::call_label(&mut **self, ctx, cfg, label)
                    }
                    fn jmp_label(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::jmp_label(&mut **self, ctx, cfg, label)
                    }
                    fn jcc_label(&mut self, ctx: &mut $ctx, cfg: $crate::X64Arch, cc: $crate::ConditionCode, label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::jcc_label(&mut **self, ctx, cfg, cc, label)
                    }

                }
            )*
        };
    };
}
writer_dispatch!(
    [ T: WriterCore<Context> + ?Sized, Context ] [ T: Writer<L, Context> + ?Sized, L, Context ] &'_ mut T => T::Error [L] [Context] [ T]
);
#[cfg(feature = "alloc")]
writer_dispatch!(
    [ T: WriterCore<Context> + ?Sized, Context ] [ T: Writer<L, Context> + ?Sized, L, Context ] ::alloc::boxed::Box<T> => T::Error [L] [Context] [ T]
);
