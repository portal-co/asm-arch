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

                fn brk(&mut self, _ctx: &mut Context, _cfg: $crate::AArch64Arch, imm: u16) -> $crate::__::core::result::Result<(),Self::Error>{
                    $crate::__::core::write!(self,"brk #{imm}\n")
                }

                fn mov(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"mov {dest}, {src}\n")
                }

                fn str(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, src: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let src = src.mem_display(cfg.into());
                    let mem = mem.mem_display(cfg.into());
                    $crate::__::core::write!(self,"str {src}, {mem}\n")
                }

                fn ldr(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let mem = mem.mem_display(cfg.into());
                    $crate::__::core::write!(self,"ldr {dest}, {mem}\n")
                }

                fn stp(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, src1: &(dyn $crate::out::arg::MemArg + '_), src2: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let src1 = src1.mem_display(cfg.into());
                    let src2 = src2.mem_display(cfg.into());
                    let mem = mem.mem_display(cfg.into());
                    $crate::__::core::write!(self,"stp {src1}, {src2}, {mem}\n")
                }

                fn ldp(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest1: &(dyn $crate::out::arg::MemArg + '_), dest2: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest1 = dest1.mem_display(cfg.into());
                    let dest2 = dest2.mem_display(cfg.into());
                    let mem = mem.mem_display(cfg.into());
                    $crate::__::core::write!(self,"ldp {dest1}, {dest2}, {mem}\n")
                }

                fn bl(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, target: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let target = target.mem_display(cfg.into());
                    // `bl` only accepts an immediate label.  When the target
                    // is a register we must emit `blr` (branch-with-link to
                    // register).  Callers that already have a label should
                    // use `bl_label` instead.
                    $crate::__::core::write!(self,"blr {target}\n")
                }

                fn br(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, target: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let target = target.mem_display(cfg.into());
                    $crate::__::core::write!(self,"br {target}\n")
                }

                fn b(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, target: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let target = target.mem_display(cfg.into());
                    $crate::__::core::write!(self,"b {target}\n")
                }

                fn cmp(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"cmp {a}, {b}\n")
                }

                fn csel(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, cond: $crate::ConditionCode, dest: &(dyn $crate::out::arg::MemArg + '_), true_val: &(dyn $crate::out::arg::MemArg + '_), false_val: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let true_val = true_val.mem_display(cfg.into());
                    let false_val = false_val.mem_display(cfg.into());
                    $crate::__::core::write!(self,"csel {dest}, {true_val}, {false_val}, {cond}\n")
                }

                fn bcond(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, cond: $crate::ConditionCode, target: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let target = target.mem_display(cfg.into());
                    $crate::__::core::write!(self,"b.{cond} {target}\n")
                }

                fn adr(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(),Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"adr {dest}, {src}\n")
                }

                fn ret(&mut self, _ctx: &mut Context, _cfg: $crate::AArch64Arch) -> $crate::__::core::result::Result<(), Self::Error>{
                    $crate::__::core::write!(self,"ret\n")
                }

                fn mrs_nzcv(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    $crate::__::core::write!(self,"mrs {dest}, nzcv\n")
                }

                fn msr_nzcv(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"msr nzcv, {src}\n")
                }

                fn mov_imm(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), val: u64) -> $crate::__::core::result::Result<(),Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    // Use movz/movk sequence for 64-bit immediates
                    $crate::__::core::write!(self,"movz {dest}, #{}, lsl #0\n", val & 0xFFFF)?;
                    if (val >> 16) != 0 {
                        $crate::__::core::write!(self,"movk {dest}, #{}, lsl #16\n", (val >> 16) & 0xFFFF)?;
                    }
                    if (val >> 32) != 0 {
                        $crate::__::core::write!(self,"movk {dest}, #{}, lsl #32\n", (val >> 32) & 0xFFFF)?;
                    }
                    if (val >> 48) != 0 {
                        $crate::__::core::write!(self,"movk {dest}, #{}, lsl #48\n", (val >> 48) & 0xFFFF)?;
                    }
                    Ok(())
                }

                fn mul(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"mul {dest}, {a}, {b}\n")
                }

                fn udiv(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"udiv {dest}, {a}, {b}\n")
                }

                fn sdiv(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"sdiv {dest}, {a}, {b}\n")
                }

                fn and(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"and {dest}, {a}, {b}\n")
                }

                fn orr(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"orr {dest}, {a}, {b}\n")
                }

                fn eor(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"eor {dest}, {a}, {b}\n")
                }

                fn lsl(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"lsl {dest}, {a}, {b}\n")
                }

                fn lsr(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"lsr {dest}, {a}, {b}\n")
                }

                fn sub(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"sub {dest}, {a}, {b}\n")
                }

                fn add(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"add {dest}, {a}, {b}\n")
                }

                fn add_uxtw(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    // b is a 32-bit register (wN); the MemorySize::_32 in the ArgKind drives display
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self,"add {dest}, {a}, {b}, uxtw\n")
                }

                fn sxt(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"sxtw {dest}, {src}\n")
                }

                fn uxt(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"uxtw {dest}, {src}\n")
                }

                fn mvn(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"mvn {dest}, {src}\n")
                }

                fn clz(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"clz {dest}, {src}\n")
                }

                fn rbit(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"rbit {dest}, {src}\n")
                }

                fn fadd(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let dest = dest.mem_display(opts);
                    let a = a.mem_display(opts);
                    let b = b.mem_display(opts);
                    $crate::__::core::write!(self,"fadd {dest}, {a}, {b}\n")
                }

                fn fsub(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let dest = dest.mem_display(opts);
                    let a = a.mem_display(opts);
                    let b = b.mem_display(opts);
                    $crate::__::core::write!(self,"fsub {dest}, {a}, {b}\n")
                }

                fn fmul(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let dest = dest.mem_display(opts);
                    let a = a.mem_display(opts);
                    let b = b.mem_display(opts);
                    $crate::__::core::write!(self,"fmul {dest}, {a}, {b}\n")
                }

                fn fdiv(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let dest = dest.mem_display(opts);
                    let a = a.mem_display(opts);
                    let b = b.mem_display(opts);
                    $crate::__::core::write!(self,"fdiv {dest}, {a}, {b}\n")
                }

                fn fmov(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let dest = dest.mem_display(opts);
                    let src = src.mem_display(opts);
                    $crate::__::core::write!(self,"fmov {dest}, {src}\n")
                }

                fn fadd_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, a, b) = (dest.mem_display(opts), a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fadd {dest}, {a}, {b}\n")
                }

                fn fsub_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, a, b) = (dest.mem_display(opts), a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fsub {dest}, {a}, {b}\n")
                }

                fn fmul_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, a, b) = (dest.mem_display(opts), a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fmul {dest}, {a}, {b}\n")
                }

                fn fdiv_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, a, b) = (dest.mem_display(opts), a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fdiv {dest}, {a}, {b}\n")
                }

                fn fmax(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, a, b) = (dest.mem_display(opts), a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fmax {dest}, {a}, {b}\n")
                }

                fn fmin(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, a, b) = (dest.mem_display(opts), a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fmin {dest}, {a}, {b}\n")
                }

                fn fmax_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, a, b) = (dest.mem_display(opts), a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fmax {dest}, {a}, {b}\n")
                }

                fn fmin_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, a, b) = (dest.mem_display(opts), a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fmin {dest}, {a}, {b}\n")
                }

                fn fmov_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, src) = (dest.mem_display(opts), src.mem_display(opts));
                    $crate::__::core::write!(self,"fmov {dest}, {src}\n")
                }

                fn fmov_gp_to_d(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"fmov {dest}, {src}\n")
                }

                fn fmov_d_to_gp(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fmov {dest}, {src}\n")
                }

                fn fmov_gp_to_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"fmov {dest}, {src}\n")
                }

                fn fmov_s_to_gp(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fmov {dest}, {src}\n")
                }

                fn fsqrt(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, src) = (dest.mem_display(opts), src.mem_display(opts));
                    $crate::__::core::write!(self,"fsqrt {dest}, {src}\n")
                }

                fn fabs(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, src) = (dest.mem_display(opts), src.mem_display(opts));
                    $crate::__::core::write!(self,"fabs {dest}, {src}\n")
                }

                fn fneg(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, src) = (dest.mem_display(opts), src.mem_display(opts));
                    $crate::__::core::write!(self,"fneg {dest}, {src}\n")
                }

                fn fsqrt_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, src) = (dest.mem_display(opts), src.mem_display(opts));
                    $crate::__::core::write!(self,"fsqrt {dest}, {src}\n")
                }

                fn fabs_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, src) = (dest.mem_display(opts), src.mem_display(opts));
                    $crate::__::core::write!(self,"fabs {dest}, {src}\n")
                }

                fn fneg_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, src) = (dest.mem_display(opts), src.mem_display(opts));
                    $crate::__::core::write!(self,"fneg {dest}, {src}\n")
                }

                fn scvtf_d_x(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"scvtf {dest}, {src}\n")
                }

                fn scvtf_d_w(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"scvtf {dest}, {src}\n")
                }

                fn scvtf_s_x(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"scvtf {dest}, {src}\n")
                }

                fn scvtf_s_w(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"scvtf {dest}, {src}\n")
                }

                fn ucvtf_d_x(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"ucvtf {dest}, {src}\n")
                }

                fn ucvtf_d_w(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"ucvtf {dest}, {src}\n")
                }

                fn ucvtf_s_x(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"ucvtf {dest}, {src}\n")
                }

                fn ucvtf_s_w(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(fp), src.mem_display(gp));
                    $crate::__::core::write!(self,"ucvtf {dest}, {src}\n")
                }

                fn fcvtzs_x_d(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fcvtzs {dest}, {src}\n")
                }

                fn fcvtzs_w_d(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fcvtzs {dest}, {src}\n")
                }

                fn fcvtzs_x_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fcvtzs {dest}, {src}\n")
                }

                fn fcvtzs_w_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fcvtzs {dest}, {src}\n")
                }

                fn fcvtzu_x_d(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fcvtzu {dest}, {src}\n")
                }

                fn fcvtzu_w_d(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fcvtzu {dest}, {src}\n")
                }

                fn fcvtzu_x_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fcvtzu {dest}, {src}\n")
                }

                fn fcvtzu_w_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let fp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let gp = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Gpr);
                    let (dest, src) = (dest.mem_display(gp), src.mem_display(fp));
                    $crate::__::core::write!(self,"fcvtzu {dest}, {src}\n")
                }

                fn fcvt_s_d(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, src) = (dest.mem_display(opts), src.mem_display(opts));
                    $crate::__::core::write!(self,"fcvt {dest}, {src}\n")
                }

                fn fcvt_d_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (dest, src) = (dest.mem_display(opts), src.mem_display(opts));
                    $crate::__::core::write!(self,"fcvt {dest}, {src}\n")
                }

                fn fcmp(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (a, b) = (a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fcmp {a}, {b}\n")
                }

                fn fcmp_s(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error>{
                    let opts = $crate::DisplayOpts::with_reg_class(cfg, $crate::RegisterClass::Simd);
                    let (a, b) = (a.mem_display(opts), b.mem_display(opts));
                    $crate::__::core::write!(self,"fcmp {a}, {b}\n")
                }
            }

            impl<L: Display, Context> $crate::out::Writer<L, Context> for $ty {
                fn set_label(&mut self, _ctx: &mut Context, _cfg: $crate::AArch64Arch, s: L) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "{s}:\n")
                }

                fn adr_label(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), label: L) -> $crate::__::core::result::Result<(),Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    $crate::__::core::write!(self,"adr {dest}, {label}\n")
                }

                fn adrp_label(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), label: L) -> $crate::__::core::result::Result<(),Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    // The text backend is assembled by the ELF cross-target
                    // toolchains used by blitz's tests; Mach-O's `@PAGE`
                    // spelling is rejected there, while ELF accepts the plain
                    // page expression. (Mach-O object output uses the binary
                    // writer in `bin.rs`, which emits ARM64_RELOC_PAGE21
                    // relocations directly — it does not go through this text
                    // path.)
                    $crate::__::core::write!(self,"adrp {dest}, {label}\n")
                }

                fn add_lo12_label(&mut self, _ctx: &mut Context, cfg: $crate::AArch64Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_), label: L) -> $crate::__::core::result::Result<(),Self::Error>{
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self,"add {dest}, {src}, :lo12:{label}\n")
                }

                fn b_label(&mut self, _ctx: &mut Context, _cfg: $crate::AArch64Arch, label: L) -> $crate::__::core::result::Result<(),Self::Error>{
                    $crate::__::core::write!(self,"b {label}\n")
                }

                fn bl_label(&mut self, _ctx: &mut Context, _cfg: $crate::AArch64Arch, label: L) -> $crate::__::core::result::Result<(),Self::Error>{
                    $crate::__::core::write!(self,"bl {label}\n")
                }

                fn bcond_label(&mut self, _ctx: &mut Context, _cfg: $crate::AArch64Arch, cond: $crate::ConditionCode, label: L) -> $crate::__::core::result::Result<(),Self::Error>{
                    $crate::__::core::write!(self,"b.{cond} {label}\n")
                }
            })*
        };
    };
}

writers!(Formatter<'_>, dyn Write + '_);
