//! Assembly text output implementations.
//!
//! This module provides macro-based implementations of [`WriterCore`] and [`Writer`]
//! for types that implement [`core::fmt::Write`], enabling assembly code to be
//! written as text.

use super::*;
use core::fmt::{Display, Formatter, Write};

/// Implements [`WriterCore`] and [`Writer`] for the specified types.
///
/// This macro generates implementations that emit assembly instructions as text.
#[macro_export]
macro_rules! writers {
    ($($ty:ty),*) => {
        const _: () = {
            $(
            impl<Context> $crate::out::WriterCore<Context> for $ty{
                type Error = $crate::__::core::fmt::Error;
                fn hlt(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(),Self::Error>{
                    $crate::__::core::write!(self,"hlt\n")
                }
                fn xchg(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"xchg {dest}, {src}\n")
                }
                fn push(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self,"push {op}\n")
                }
                fn pop(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self,"pop {op}\n")
                }
                fn pushf(&mut self, _ctx: &mut Context, _cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(), Self::Error>{
                    $crate::__::core::write!(self,"pushfq\n")
                }
                fn popf(&mut self, _ctx: &mut Context, _cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(), Self::Error>{
                    $crate::__::core::write!(self,"popfq\n")
                }
                fn call(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self,"call {op}\n")
                }
                 fn jmp(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self,"jmp {op}\n")
                }
                fn cmp(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"cmp {a}, {b}\n")
                }
                fn cmp0(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self,"cmp {op}, 0\n")
                }
                fn cmovcc(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch,cc: $crate::ConditionCode, op: &(dyn $crate::out::arg::MemArg + '_),val:&(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                     let op = op.mem_display(cfg.into());
                     let val = val.mem_display(cfg.into());
                    $crate::__::core::write!(self,"cmov{cc} {op}, {val}\n")
                }
                fn lea(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"lea {dest}, {src}\n")
                }
                fn mov(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                     let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"mov {dest}, {src}\n")
                }

                fn get_ip(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(),Self::Error>{
                //   let dest = dest.mem_display(cfg.into());
                    $crate::__::core::write!(self,"call 1f\n1:\n")
                }
                fn ret(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch) -> $crate::__::core::result::Result<(), Self::Error>{
                    $crate::__::core::write!(self,"ret\n")
                }
                fn mov64(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, r: &(dyn $crate::out::arg::MemArg + '_), val: u64) -> $crate::__::core::result::Result<(),Self::Error>{
                    let r = r.mem_display(cfg.into());
                    $crate::__::core::write!(self,"mov {r}, {val}\n")
                }
                fn not(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self,"not {op}\n")
                }
                fn mul(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"mul {a},{b}\n")
                }
                fn div(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"div {a},{b}\n")
                }
                fn idiv(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"idiv {a},{b}\n")
                }
                fn and(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"and {a},{b}\n")
                }
                fn or(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"or {a},{b}\n")
                }
                fn eor(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"eor {a},{b}\n")
                }
                fn shl(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    // x86-64 shift count must be CL or an immediate; display as-is
                    // (caller must ensure count is in CL/RCX and pass it with 8-bit size to emit "cl")
                    $crate::__::core::write!(self,"shl {a},{b}\n")
                }
                fn shr(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"shr {a},{b}\n")
                }
                fn sar(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"sar {a},{b}\n")
                }
                fn sub(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"sub {a},{b}\n")
                }
                fn add(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"add {a},{b}\n")
                }
                fn movsx(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"movsx {dest},{src}\n")
                }
                fn movzx(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"movzx {dest},{src}\n")
                }
                fn fadd(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    let dest = dest.mem_display(opts);
                    let src = src.mem_display(opts);
                    $crate::__::core::write!(self,"addsd {dest},{src}\n")
                }
                fn fsub(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    let dest = dest.mem_display(opts);
                    let src = src.mem_display(opts);
                    $crate::__::core::write!(self,"subsd {dest},{src}\n")
                }
                fn fmul(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    let dest = dest.mem_display(opts);
                    let src = src.mem_display(opts);
                    $crate::__::core::write!(self,"mulsd {dest},{src}\n")
                }
                fn fdiv(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    let dest = dest.mem_display(opts);
                    let src = src.mem_display(opts);
                    $crate::__::core::write!(self,"divsd {dest},{src}\n")
                }
                fn fmov(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    let dest = dest.mem_display(opts);
                    let src = src.mem_display(opts);
                    $crate::__::core::write!(self,"movsd {dest},{src}\n")
                }
                fn fadd_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"addss {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fsub_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"subss {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fmul_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"mulss {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fdiv_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"divss {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fmov_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"movss {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fmin(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"minsd {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fmax(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"maxsd {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fmin_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"minss {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fmax_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"maxss {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fsqrt(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"sqrtsd {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fsqrt_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"sqrtss {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fcvt_s_d(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvtsd2ss {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fcvt_d_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvtss2sd {},{}\n", dest.mem_display(opts), src.mem_display(opts))
                }
                fn fmov_gp_to_d(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"movq {},{}\n", dest.mem_display(xopts), src.mem_display(cfg.into()))
                }
                fn fmov_d_to_gp(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"movq {},{}\n", dest.mem_display(cfg.into()), src.mem_display(xopts))
                }
                fn fmov_gp_to_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"movd {},{}\n", dest.mem_display(xopts), src.mem_display(cfg.into()))
                }
                fn fmov_s_to_gp(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"movd {},{}\n", dest.mem_display(cfg.into()), src.mem_display(xopts))
                }
                fn fcmp(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"ucomisd {},{}\n", a.mem_display(opts), b.mem_display(opts))
                }
                fn fcmp_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"ucomiss {},{}\n", a.mem_display(opts), b.mem_display(opts))
                }
                fn scvtf_d_x(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvtsi2sd {},{}\n", dest.mem_display(xopts), src.mem_display(cfg.into()))
                }
                fn scvtf_d_w(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvtsi2sd {},{}\n", dest.mem_display(xopts), src.mem_display(cfg.into()))
                }
                fn scvtf_s_x(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvtsi2ss {},{}\n", dest.mem_display(xopts), src.mem_display(cfg.into()))
                }
                fn scvtf_s_w(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvtsi2ss {},{}\n", dest.mem_display(xopts), src.mem_display(cfg.into()))
                }
                fn fcvtzs_x_d(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvttsd2si {},{}\n", dest.mem_display(cfg.into()), src.mem_display(xopts))
                }
                fn fcvtzs_w_d(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvttsd2si {},{}\n", dest.mem_display(cfg.into()), src.mem_display(xopts))
                }
                fn fcvtzs_x_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvttss2si {},{}\n", dest.mem_display(cfg.into()), src.mem_display(xopts))
                }
                fn fcvtzs_w_s(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let xopts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Xmm);
                    $crate::__::core::write!(self,"cvttss2si {},{}\n", dest.mem_display(cfg.into()), src.mem_display(xopts))
                }
                fn db(&mut self, _ctx: &mut Context, _cfg: $crate::X64Arch, bytes: &[u8]) -> $crate::__::core::result::Result<(), Self::Error>{
                    $crate::__::core::write!(self, ".byte ")?;
                    for (i, b) in bytes.iter().enumerate() {
                        if i > 0 {
                            $crate::__::core::write!(self, ", ")?;
                        }
                        $crate::__::core::write!(self, "0x{:02x}", b)?;
                    }
                    $crate::__::core::write!(self, "\n")
                }
                fn align_to(&mut self, _ctx: &mut Context, _cfg: $crate::X64Arch, alignment: usize) -> $crate::__::core::result::Result<(), Self::Error>{
                    $crate::__::core::write!(self, ".balign {alignment}\n")
                }
            }
            impl<L: Display, Context> $crate::out::Writer<L, Context> for $ty {
                 fn set_label(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, s: L) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "{s}:\n")
                }
                 fn lea_label(&mut self, _ctx: &mut Context, cfg: $crate::X64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), label: L) -> $crate::__::core::result::Result<(),Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    // `lea {dest}, {label}` in Intel syntax assembles to an
                    // absolute-addressing LEA with a relocation against the
                    // symbol; without linking, the displacement stays zero
                    // and the LEA loads address 0.  `[rip + label]` produces
                    // a PC-relative LEA whose offset the assembler resolves
                    // locally when the label lives in the same section.
                    $crate::__::core::write!(self,"lea {dest}, [rip + {label}]\n")
                }
                fn call_label(&mut self, _ctx: &mut Context, _cfg: $crate::X64Arch, label: L) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "call {label}\n")
                }
                fn jmp_label(&mut self, _ctx: &mut Context, _cfg: $crate::X64Arch, label: L) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "jmp {label}\n")
                }
                fn jcc_label(&mut self, _ctx: &mut Context, _cfg: $crate::X64Arch, cc: $crate::ConditionCode, label: L) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "j{cc} {label}\n")
                }

            })*
        };
    };
}
writers!(Formatter<'_>, dyn Write + '_);
