//! Assembly text output implementations for AArch32.
//!
//! Macro-based [`WriterCore`] / [`Writer`] for types that implement [`core::fmt::Write`].

use core::fmt::{Display, Formatter, Write};

/// Implements [`WriterCore`] and [`Writer`] for the specified types.
#[macro_export]
macro_rules! writers {
    ($($ty:ty),*) => {
        const _: () = {
            $(
            impl<Context> $crate::out::WriterCore<Context> for $ty {
                type Error = $crate::__::core::fmt::Error;

                fn mov(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    let src = src.mem_display(cfg.into());
                    $crate::__::core::write!(self, "mov {dest}, {src}\n")
                }

                fn add(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "add {dest}, {a}, {b}\n")
                }

                fn sub(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "sub {dest}, {a}, {b}\n")
                }

                fn and(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "and {dest}, {a}, {b}\n")
                }

                fn orr(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "orr {dest}, {a}, {b}\n")
                }

                fn eor(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "eor {dest}, {a}, {b}\n")
                }

                fn cmp(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let a = a.mem_display(cfg.into());
                    let b = b.mem_display(cfg.into());
                    $crate::__::core::write!(self, "cmp {a}, {b}\n")
                }

                fn ldr(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    let mem = mem.mem_display(cfg.into());
                    $crate::__::core::write!(self, "ldr {dest}, {mem}\n")
                }

                fn str(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, src: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let src = src.mem_display(cfg.into());
                    let mem = mem.mem_display(cfg.into());
                    $crate::__::core::write!(self, "str {src}, {mem}\n")
                }

                fn bl(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, target: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let target = target.mem_display(cfg.into());
                    $crate::__::core::write!(self, "bl {target}\n")
                }

                fn b(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, target: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let target = target.mem_display(cfg.into());
                    $crate::__::core::write!(self, "b {target}\n")
                }

                fn bx(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, target: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                    let target = target.mem_display(cfg.into());
                    $crate::__::core::write!(self, "bx {target}\n")
                }

                fn ret(&mut self, _ctx: &mut Context, _cfg: $crate::ArmArch) -> Result<(), Self::Error> {
                    // A32 has no dedicated ret mnemonic in GAS/UASM; emit bx lr.
                    $crate::__::core::write!(self, "bx lr\n")
                }

                fn mov_imm(&mut self, _ctx: &mut Context, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), imm: u64) -> Result<(), Self::Error> {
                    let dest = dest.mem_display(cfg.into());
                    // GAS `ldr Rd, =imm` pseudo — works for any 32-bit immediate.
                    $crate::__::core::write!(self, "ldr {dest}, ={imm}\n")
                }
            }

            impl<L: Display, Context> $crate::out::Writer<L, Context> for $ty {
                fn set_label(&mut self, _ctx: &mut Context, _cfg: $crate::ArmArch, s: L) -> Result<(), Self::Error> {
                    $crate::__::core::write!(self, "{s}:\n")
                }

                fn bl_label(&mut self, _ctx: &mut Context, _cfg: $crate::ArmArch, label: L) -> Result<(), Self::Error> {
                    $crate::__::core::write!(self, "bl {label}\n")
                }

                fn b_label(&mut self, _ctx: &mut Context, _cfg: $crate::ArmArch, label: L) -> Result<(), Self::Error> {
                    $crate::__::core::write!(self, "b {label}\n")
                }
            })*
        };
    };
}

writers!(Formatter<'_>, dyn Write + '_);
#[cfg(feature = "alloc")]
writers!(alloc::string::String);
