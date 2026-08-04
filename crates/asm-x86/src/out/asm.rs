//! Assembly text output implementations for i686.

use super::*;
use core::fmt::Write;

/// Implements [`WriterCore`] and [`Writer`] for the specified types.
#[macro_export]
macro_rules! writers {
    ($($ty:ty),*) => {
        const _: () = {
            $(
            impl<Context> $crate::out::WriterCore<Context> for $ty {
                type Error = $crate::__::core::fmt::Error;

                fn mov(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self, "mov {dest}, {src}\n")
                }
                fn add(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "add {a}, {b}\n")
                }
                fn sub(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "sub {a}, {b}\n")
                }
                fn and(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "and {a}, {b}\n")
                }
                fn or(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "or {a}, {b}\n")
                }
                fn xor(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "xor {a}, {b}\n")
                }
                fn push(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self, "push {op}\n")
                }
                fn pop(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self, "pop {op}\n")
                }
                fn call(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self, "call {op}\n")
                }
                fn jmp(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let op = op.mem_display(cfg.into());
                    $crate::__::core::write!(self, "jmp {op}\n")
                }
                fn ret(&mut self, _ctx: &mut Context, _cfg: $crate::X86Arch) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "ret\n")
                }
                fn leave(&mut self, _ctx: &mut Context, _cfg: $crate::X86Arch) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "leave\n")
                }
                fn lea(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self, "lea {dest}, {src}\n")
                }
                fn cmp(&mut self, _ctx: &mut Context, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "cmp {a}, {b}\n")
                }
            }
            impl<L: $crate::__::core::fmt::Display, Context> $crate::out::Writer<L, Context> for $ty {
                fn set_label(&mut self, _ctx: &mut Context, _cfg: $crate::X86Arch, s: L) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "{s}:\n")
                }
                fn call_label(&mut self, _ctx: &mut Context, _cfg: $crate::X86Arch, label: L) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "call {label}\n")
                }
                fn jmp_label(&mut self, _ctx: &mut Context, _cfg: $crate::X86Arch, label: L) -> $crate::__::core::result::Result<(), Self::Error> {
                    $crate::__::core::write!(self, "jmp {label}\n")
                }
            }
            )*
        };
    };
}

writers!(dyn Write);
#[cfg(feature = "alloc")]
writers!(alloc::string::String);
