//! Instruction output generation.
//!
//! This module provides traits and implementations for generating AArch64 assembly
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

/// Argument types for instruction operands.
pub mod arg;
/// Assembly text output implementations.
pub mod asm;
/// Binary assembler backend using manual AArch64 encoding.
#[cfg(feature = "bin-backend")]
pub mod bin;

/// Core trait for writing AArch64 instructions.
///
/// Implementors of this trait can emit individual AArch64 instructions.
/// The trait is designed to be object-safe where possible.
pub trait WriterCore<Context> {
    /// The error type returned by instruction emission methods.
    type Error: Error;

    /// Emits a BRK (breakpoint) instruction.
    #[track_caller]
    fn brk(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _imm: u16,
    ) -> Result<(), Self::Error> {
        todo!("brk instruction not implemented")
    }

    /// Emits a MOV (move) instruction.
    ///
    /// Copies the value from `src` to `dest`.
    #[track_caller]
    fn mov(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("mov instruction not implemented")
    }

    /// Emits a SUB (subtract) instruction.
    ///
    /// Subtracts `b` from `a` and stores the result in `dest`.
    #[track_caller]
    fn sub(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("sub instruction not implemented")
    }

    /// Emits an ADD (add) instruction.
    ///
    /// Adds `a` and `b`, stores the result in `dest`.
    #[track_caller]
    fn add(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("add instruction not implemented")
    }

    /// Emits `ADD Xd, Xn, Wm, UXTW` — extended-register ADD used by LFI.
    ///
    /// Zero-extends the 32-bit register `b` (treated as `Wm`) to 64 bits and adds it
    /// to `a` (`Xn`), storing the result in `dest` (`Xd`). Required by LFI for
    /// sandboxed address computation (`add x28, x27, wN, uxtw`).
    #[track_caller]
    fn add_uxtw(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("add_uxtw instruction not implemented")
    }

    /// Emits a SXTB/SXTH/SXTW (sign-extend) instruction.
    #[track_caller]
    fn sxt(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("sxt instruction not implemented")
    }

    /// Emits a UXTB/UXTH (zero-extend) instruction.
    #[track_caller]
    fn uxt(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("uxt instruction not implemented")
    }

    /// Emits a STR (store register) instruction.
    #[track_caller]
    fn str(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _src: &(dyn MemArg + '_),
        _mem: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("str instruction not implemented")
    }

    /// Emits a LDR (load register) instruction.
    #[track_caller]
    fn ldr(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _mem: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("ldr instruction not implemented")
    }

    /// Emits a STP (store pair) instruction.
    #[track_caller]
    fn stp(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _src1: &(dyn MemArg + '_),
        _src2: &(dyn MemArg + '_),
        _mem: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("stp instruction not implemented")
    }

    /// Emits a LDP (load pair) instruction.
    #[track_caller]
    fn ldp(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest1: &(dyn MemArg + '_),
        _dest2: &(dyn MemArg + '_),
        _mem: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("ldp instruction not implemented")
    }

    /// Emits a BL (branch with link) instruction.
    #[track_caller]
    fn bl(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("bl instruction not implemented")
    }

    /// Emits a BR (branch to register) instruction.
    #[track_caller]
    fn br(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("br instruction not implemented")
    }

    /// Emits a B (unconditional branch) instruction.
    #[track_caller]
    fn b(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("b instruction not implemented")
    }

    /// Emits a CMP (compare) instruction.
    ///
    /// Compares `a` with `b` by computing `a - b` and setting flags.
    #[track_caller]
    fn cmp(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("cmp instruction not implemented")
    }

    /// Emits a CSEL (conditional select) instruction.
    #[track_caller]
    fn csel(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _cond: ConditionCode,
        _dest: &(dyn MemArg + '_),
        _true_val: &(dyn MemArg + '_),
        _false_val: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("csel instruction not implemented")
    }

    /// Emits a B.cond (conditional branch) instruction.
    #[track_caller]
    fn bcond(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _cond: ConditionCode,
        _target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("bcond instruction not implemented")
    }

    /// Emits an AND (bitwise AND) instruction.
    #[track_caller]
    fn and(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("and instruction not implemented")
    }

    /// Emits an ORR (bitwise OR) instruction.
    #[track_caller]
    fn orr(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("orr instruction not implemented")
    }

    /// Emits an EOR (bitwise exclusive OR) instruction.
    #[track_caller]
    fn eor(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("eor instruction not implemented")
    }

    /// Emits a LSL (logical shift left) instruction.
    #[track_caller]
    fn lsl(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("lsl instruction not implemented")
    }

    /// Emits a LSR (logical shift right) instruction.
    #[track_caller]
    fn lsr(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("lsr instruction not implemented")
    }

    /// Emits an ASR (arithmetic shift right) instruction.
    #[track_caller]
    fn asr(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("asr instruction not implemented")
    }

    /// Emits an MVN (bitwise NOT) instruction.
    #[track_caller]
    fn mvn(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("mvn instruction not implemented")
    }

    /// Emits a CLZ (count leading zeros) instruction.
    #[track_caller]
    fn clz(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("clz instruction not implemented")
    }

    /// Emits an RBIT (reverse bits) instruction.
    #[track_caller]
    fn rbit(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("rbit instruction not implemented")
    }

    /// Emits an ADR (address of label) instruction.
    #[track_caller]
    fn adr(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("adr instruction not implemented")
    }

    /// Emits a RET (return) instruction.
    #[track_caller]
    fn ret(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch) -> Result<(), Self::Error> {
        todo!("ret instruction not implemented")
    }

    /// Emits an MRS NZCV (move from NZCV flags to register) instruction.
    #[track_caller]
    fn mrs_nzcv(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("mrs_nzcv instruction not implemented")
    }

    /// Emits an MSR NZCV (move to NZCV flags from register) instruction.
    #[track_caller]
    fn msr_nzcv(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("msr_nzcv instruction not implemented")
    }

    /// Emits a MOVZ/MOVK sequence to load a 64-bit immediate.
    #[track_caller]
    fn mov_imm(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _val: u64,
    ) -> Result<(), Self::Error> {
        todo!("mov_imm instruction not implemented")
    }

    /// Emits a MUL (multiply) instruction.
    #[track_caller]
    fn mul(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("mul instruction not implemented")
    }

    /// Emits a UDIV (unsigned divide) instruction.
    #[track_caller]
    fn udiv(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("udiv instruction not implemented")
    }

    /// Emits a SDIV (signed divide) instruction.
    #[track_caller]
    fn sdiv(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("sdiv instruction not implemented")
    }

    /// Emits a FADD (floating-point add) instruction.
    #[track_caller]
    fn fadd(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fadd instruction not implemented")
    }

    /// Emits a FSUB (floating-point subtract) instruction.
    #[track_caller]
    fn fsub(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fsub instruction not implemented")
    }

    /// Emits a FMUL (floating-point multiply) instruction.
    #[track_caller]
    fn fmul(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fmul instruction not implemented")
    }

    /// Emits a FDIV (floating-point divide) instruction.
    #[track_caller]
    fn fdiv(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fdiv instruction not implemented")
    }

    /// Emits a FMOV (floating-point move) instruction.
    #[track_caller]
    fn fmov(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("fmov instruction not implemented")
    }

    /// Emits a FADD (single-precision) instruction.
    #[track_caller]
    fn fadd_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fadd_s instruction not implemented")
    }

    /// Emits a FSUB (single-precision) instruction.
    #[track_caller]
    fn fsub_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fsub_s instruction not implemented")
    }

    /// Emits a FMUL (single-precision) instruction.
    #[track_caller]
    fn fmul_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmul_s instruction not implemented")
    }

    /// Emits a FDIV (single-precision) instruction.
    #[track_caller]
    fn fdiv_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fdiv_s instruction not implemented")
    }

    /// Emits a FMAX (double-precision) instruction.
    #[track_caller]
    fn fmax(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmax instruction not implemented")
    }

    /// Emits a FMIN (double-precision) instruction.
    #[track_caller]
    fn fmin(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmin instruction not implemented")
    }

    /// Emits a FMAX (single-precision) instruction.
    #[track_caller]
    fn fmax_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmax_s instruction not implemented")
    }

    /// Emits a FMIN (single-precision) instruction.
    #[track_caller]
    fn fmin_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmin_s instruction not implemented")
    }

    /// Emits a FMOV (single-precision register move) instruction.
    #[track_caller]
    fn fmov_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_s instruction not implemented")
    }

    /// Emits a FMOV (general-purpose to double) instruction.
    #[track_caller]
    fn fmov_gp_to_d(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_gp_to_d instruction not implemented")
    }

    /// Emits a FMOV (double to general-purpose) instruction.
    #[track_caller]
    fn fmov_d_to_gp(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_d_to_gp instruction not implemented")
    }

    /// Emits a FMOV (general-purpose to single) instruction.
    #[track_caller]
    fn fmov_gp_to_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_gp_to_s instruction not implemented")
    }

    /// Emits a FMOV (single to general-purpose) instruction.
    #[track_caller]
    fn fmov_s_to_gp(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fmov_s_to_gp instruction not implemented")
    }

    /// Emits a FSQRT (double-precision) instruction.
    #[track_caller]
    fn fsqrt(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fsqrt instruction not implemented")
    }

    /// Emits a FABS (double-precision) instruction.
    #[track_caller]
    fn fabs(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fabs instruction not implemented")
    }

    /// Emits a FNEG (double-precision) instruction.
    #[track_caller]
    fn fneg(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fneg instruction not implemented")
    }

    /// Emits a FSQRT (single-precision) instruction.
    #[track_caller]
    fn fsqrt_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fsqrt_s instruction not implemented")
    }

    /// Emits a FABS (single-precision) instruction.
    #[track_caller]
    fn fabs_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fabs_s instruction not implemented")
    }

    /// Emits a FNEG (single-precision) instruction.
    #[track_caller]
    fn fneg_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fneg_s instruction not implemented")
    }

    /// Emits a SCVTF (signed int to double, from X) instruction.
    #[track_caller]
    fn scvtf_d_x(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("scvtf_d_x instruction not implemented")
    }

    /// Emits a SCVTF (signed int to double, from W) instruction.
    #[track_caller]
    fn scvtf_d_w(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("scvtf_d_w instruction not implemented")
    }

    /// Emits a SCVTF (signed int to single, from X) instruction.
    #[track_caller]
    fn scvtf_s_x(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("scvtf_s_x instruction not implemented")
    }

    /// Emits a SCVTF (signed int to single, from W) instruction.
    #[track_caller]
    fn scvtf_s_w(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("scvtf_s_w instruction not implemented")
    }

    /// Emits a UCVTF (unsigned int to double, from X) instruction.
    #[track_caller]
    fn ucvtf_d_x(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("ucvtf_d_x instruction not implemented")
    }

    /// Emits a UCVTF (unsigned int to double, from W) instruction.
    #[track_caller]
    fn ucvtf_d_w(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("ucvtf_d_w instruction not implemented")
    }

    /// Emits a UCVTF (unsigned int to single, from X) instruction.
    #[track_caller]
    fn ucvtf_s_x(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("ucvtf_s_x instruction not implemented")
    }

    /// Emits a UCVTF (unsigned int to single, from W) instruction.
    #[track_caller]
    fn ucvtf_s_w(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("ucvtf_s_w instruction not implemented")
    }

    /// Emits a FCVTZS (double to signed int, to X) instruction.
    #[track_caller]
    fn fcvtzs_x_d(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzs_x_d instruction not implemented")
    }

    /// Emits a FCVTZS (double to signed int, to W) instruction.
    #[track_caller]
    fn fcvtzs_w_d(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzs_w_d instruction not implemented")
    }

    /// Emits a FCVTZS (single to signed int, to X) instruction.
    #[track_caller]
    fn fcvtzs_x_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzs_x_s instruction not implemented")
    }

    /// Emits a FCVTZS (single to signed int, to W) instruction.
    #[track_caller]
    fn fcvtzs_w_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzs_w_s instruction not implemented")
    }

    /// Emits a FCVTZU (double to unsigned int, to X) instruction.
    #[track_caller]
    fn fcvtzu_x_d(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzu_x_d instruction not implemented")
    }

    /// Emits a FCVTZU (double to unsigned int, to W) instruction.
    #[track_caller]
    fn fcvtzu_w_d(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzu_w_d instruction not implemented")
    }

    /// Emits a FCVTZU (single to unsigned int, to X) instruction.
    #[track_caller]
    fn fcvtzu_x_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzu_x_s instruction not implemented")
    }

    /// Emits a FCVTZU (single to unsigned int, to W) instruction.
    #[track_caller]
    fn fcvtzu_w_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvtzu_w_s instruction not implemented")
    }

    /// Emits a FCVT (double to single) instruction.
    #[track_caller]
    fn fcvt_s_d(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvt_s_d instruction not implemented")
    }

    /// Emits a FCVT (single to double) instruction.
    #[track_caller]
    fn fcvt_d_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _dest: &(dyn MemArg + '_), _src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcvt_d_s instruction not implemented")
    }

    /// Emits a FCMP (double-precision) instruction.
    #[track_caller]
    fn fcmp(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcmp instruction not implemented")
    }

    /// Emits a FCMP (single-precision) instruction.
    #[track_caller]
    fn fcmp_s(&mut self, ctx: &mut Context, _cfg: crate::AArch64Arch, _a: &(dyn MemArg + '_), _b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        todo!("fcmp_s instruction not implemented")
    }

    /// Returns the current byte offset into the output stream, if tracked.
    ///
    /// Binary writers return `Some(n)`; text writers return `None`.
    fn current_offset(&self) -> Option<usize> {
        None
    }

    /// Emits alignment padding to the next `alignment`-byte boundary.
    ///
    /// Binary writers emit NOP words; text writers emit `.balign`.
    #[track_caller]
    fn align_to(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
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
        _cfg: crate::AArch64Arch,
        _s: L,
    ) -> Result<(), Self::Error> {
        todo!("set_label not implemented")
    }

    /// Emits an ADR instruction that loads the address of a label.
    #[track_caller]
    fn adr_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("adr_label not implemented")
    }

    /// Emits an ADRP instruction loading the 4KB-page address of a label
    /// (`adrp Xd, label@PAGE`). Pairs with [`add_lo12_label`](Self::add_lo12_label)
    /// to form a full ±4GB external-symbol address; used where a single ADR
    /// (±1MB, and unrepresentable as a Mach-O relocation) is insufficient.
    #[track_caller]
    fn adrp_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("adrp_label not implemented")
    }

    /// Emits `add Xd, Xn, #label@PAGEOFF` — the low-12-bits companion to
    /// [`adrp_label`](Self::adrp_label).
    #[track_caller]
    fn add_lo12_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("add_lo12_label not implemented")
    }

    /// Emits a B (branch) instruction to a label.
    #[track_caller]
    fn b_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("b_label not implemented")
    }

    /// Emits a B.cond (conditional branch) instruction to a label.
    #[track_caller]
    fn bcond_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _cond: crate::ConditionCode,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("bcond_label not implemented")
    }

    /// Emits a BL (branch with link) instruction to a label.
    #[track_caller]
    fn bl_label(
        &mut self,
        ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("bl_label not implemented")
    }
}

#[macro_export]
macro_rules! writer_dispatch {
    ($( [ $($t:tt)* ] [$($u:tt)*] $ty:ty => $e:ty [$l:ty] [$ctx:ty] [$wrapped:ty]),*) => {
        const _: () = {
            $(
                impl<$($t)*> $crate::out::WriterCore<$ctx> for $ty{
                    type Error = $e;
                    fn brk(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, imm: u16) -> $crate::__::core::result::Result<(),Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::brk(&mut **self, ctx, cfg, imm)
                    }
                    fn mov(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mov(&mut **self, ctx, cfg, dest, src)
                    }
                    fn str(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, src: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::str(&mut **self, ctx, cfg, src, mem)
                    }
                    fn ldr(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ldr(&mut **self, ctx, cfg, dest, mem)
                    }
                    fn stp(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, src1: &(dyn $crate::out::arg::MemArg + '_), src2: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::stp(&mut **self, ctx, cfg, src1, src2, mem)
                    }
                    fn ldp(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest1: &(dyn $crate::out::arg::MemArg + '_), dest2: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ldp(&mut **self, ctx, cfg, dest1, dest2, mem)
                    }
                    fn bl(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, target: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::bl(&mut **self, ctx, cfg, target)
                    }
                    fn br(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, target: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::br(&mut **self, ctx, cfg, target)
                    }
                    fn b(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, target: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::b(&mut **self, ctx, cfg, target)
                    }
                    fn cmp(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::cmp(&mut **self, ctx, cfg, a, b)
                    }
                    fn csel(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, cond: $crate::ConditionCode, dest: &(dyn $crate::out::arg::MemArg + '_), true_val: &(dyn $crate::out::arg::MemArg + '_), false_val: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::csel(&mut **self, ctx, cfg, cond, dest, true_val, false_val)
                    }
                    fn bcond(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, cond: $crate::ConditionCode, target: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::bcond(&mut **self, ctx, cfg, cond, target)
                    }
                    fn adr(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::adr(&mut **self, ctx, cfg, dest, src)
                    }
                    fn ret(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ret(&mut **self, ctx, cfg)
                    }
                    fn mov_imm(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), val: u64) -> $crate::__::core::result::Result<(),Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mov_imm(&mut **self, ctx, cfg, dest, val)
                    }
                    fn mul(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mul(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn udiv(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::udiv(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn sdiv(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::sdiv(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn and(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::and(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn orr(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::orr(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn eor(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::eor(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn lsl(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::lsl(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn lsr(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::lsr(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn asr(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::asr(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn sub(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::sub(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn add(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::add(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn add_uxtw(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::add_uxtw(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn sxt(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::sxt(&mut **self, ctx, cfg, dest, src)
                    }
                    fn uxt(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::uxt(&mut **self, ctx, cfg, dest, src)
                    }
                    fn mvn(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mvn(&mut **self, ctx, cfg, dest, src)
                    }
                    fn clz(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::clz(&mut **self, ctx, cfg, dest, src)
                    }
                    fn rbit(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::rbit(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fadd(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fadd(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fsub(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fsub(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fmul(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmul(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fdiv(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fdiv(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fmov(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fadd_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fadd_s(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fsub_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fsub_s(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fmul_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmul_s(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fdiv_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fdiv_s(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fmax(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmax(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fmin(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmin(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fmax_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmax_s(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fmin_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmin_s(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn fmov_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fmov_gp_to_d(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_gp_to_d(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fmov_d_to_gp(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_d_to_gp(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fmov_gp_to_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_gp_to_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fmov_s_to_gp(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fmov_s_to_gp(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fsqrt(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fsqrt(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fabs(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fabs(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fneg(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fneg(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fsqrt_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fsqrt_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fabs_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fabs_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fneg_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fneg_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn scvtf_d_x(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::scvtf_d_x(&mut **self, ctx, cfg, dest, src)
                    }
                    fn scvtf_d_w(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::scvtf_d_w(&mut **self, ctx, cfg, dest, src)
                    }
                    fn scvtf_s_x(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::scvtf_s_x(&mut **self, ctx, cfg, dest, src)
                    }
                    fn scvtf_s_w(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::scvtf_s_w(&mut **self, ctx, cfg, dest, src)
                    }
                    fn ucvtf_d_x(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ucvtf_d_x(&mut **self, ctx, cfg, dest, src)
                    }
                    fn ucvtf_d_w(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ucvtf_d_w(&mut **self, ctx, cfg, dest, src)
                    }
                    fn ucvtf_s_x(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ucvtf_s_x(&mut **self, ctx, cfg, dest, src)
                    }
                    fn ucvtf_s_w(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ucvtf_s_w(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvtzs_x_d(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzs_x_d(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvtzs_w_d(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzs_w_d(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvtzs_x_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzs_x_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvtzs_w_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzs_w_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvtzu_x_d(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzu_x_d(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvtzu_w_d(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzu_w_d(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvtzu_x_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzu_x_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvtzu_w_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvtzu_w_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvt_s_d(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvt_s_d(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcvt_d_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcvt_d_s(&mut **self, ctx, cfg, dest, src)
                    }
                    fn fcmp(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcmp(&mut **self, ctx, cfg, a, b)
                    }
                    fn fcmp_s(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::fcmp_s(&mut **self, ctx, cfg, a, b)
                    }
                    fn current_offset(&self) -> ::core::option::Option<usize> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::current_offset(&**self)
                    }
                    fn align_to(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, alignment: usize) -> $crate::__::core::result::Result<(), Self::Error>{
                        <$wrapped as $crate::out::WriterCore<$ctx>>::align_to(&mut **self, ctx, cfg, alignment)
                    }
                }
                impl<$($u)*>$crate::out::Writer<$l, $ctx> for $ty{
                    fn set_label(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, s: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::set_label(&mut **self, ctx, cfg, s)
                    }
                    fn adr_label(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                       <$wrapped as $crate::out::Writer<$l, $ctx>>::adr_label(&mut **self, ctx, cfg, dest, label)
                    }
                    fn adrp_label(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                       <$wrapped as $crate::out::Writer<$l, $ctx>>::adrp_label(&mut **self, ctx, cfg, dest, label)
                    }
                    fn add_lo12_label(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_), label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                       <$wrapped as $crate::out::Writer<$l, $ctx>>::add_lo12_label(&mut **self, ctx, cfg, dest, src, label)
                    }
                    fn b_label(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::b_label(&mut **self, ctx, cfg, label)
                    }
                    fn bcond_label(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, cond: $crate::ConditionCode, label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::bcond_label(&mut **self, ctx, cfg, cond, label)
                    }
                    fn bl_label(&mut self, ctx: &mut $ctx, cfg: $crate::AArch64Arch, label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::bl_label(&mut **self, ctx, cfg, label)
                    }
                }
            )*
        };
    };
}

writer_dispatch!(
    [ T: WriterCore<Context> + ?Sized, Context ] [ T: Writer<L, Context> + ?Sized, L, Context ] &'_ mut T => T::Error [L] [ Context ] [T]
);

#[cfg(feature = "alloc")]
writer_dispatch!(
    [ T: WriterCore<Context> + ?Sized, Context ] [ T: Writer<L, Context> + ?Sized, L, Context ] ::alloc::boxed::Box<T> => T::Error [L] [ Context ] [T]
);
