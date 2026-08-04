//! Instruction output generation for AArch32 (A32).
//!
//! - [`WriterCore`]: Core trait for emitting individual instructions
//! - [`Writer`]: Extended trait that adds label support
//!
//! # Modules
//!
//! - [`arg`]: Argument and memory operand types
//! - [`asm`]: Assembly text output implementations
//! - [`bin`]: Hand-rolled A32 little-endian binary encoder (`bin-backend`)

use core::error::Error;

use crate::out::arg::MemArg;
use crate::*;

/// Argument types for instruction operands.
pub mod arg;
/// Assembly text output implementations.
pub mod asm;
/// Binary assembler backend using manual A32 encoding.
#[cfg(feature = "bin-backend")]
pub mod bin;

/// Core trait for writing AArch32 instructions.
///
/// Default methods are `todo!` stubs. Text (`fmt::Write`) and binary backends
/// override the Phase 1 subset.
pub trait WriterCore<Context> {
    /// The error type returned by instruction emission methods.
    type Error: Error;

    /// Emits a MOV (move) instruction.
    #[track_caller]
    fn mov(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("mov instruction not implemented")
    }

    /// Emits an ADD (add) instruction: `dest = a + b`.
    #[track_caller]
    fn add(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("add instruction not implemented")
    }

    /// Emits a SUB (subtract) instruction: `dest = a - b`.
    #[track_caller]
    fn sub(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("sub instruction not implemented")
    }

    /// Emits an AND (bitwise and) instruction.
    #[track_caller]
    fn and(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("and instruction not implemented")
    }

    /// Emits an ORR (bitwise or) instruction.
    #[track_caller]
    fn orr(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("orr instruction not implemented")
    }

    /// Emits an EOR (bitwise exclusive or) instruction.
    #[track_caller]
    fn eor(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _dest: &(dyn MemArg + '_),
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("eor instruction not implemented")
    }

    /// Emits a CMP (compare) instruction.
    #[track_caller]
    fn cmp(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("cmp instruction not implemented")
    }

    /// Emits an LDR (load register) instruction.
    #[track_caller]
    fn ldr(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _dest: &(dyn MemArg + '_),
        _mem: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("ldr instruction not implemented")
    }

    /// Emits an STR (store register) instruction.
    #[track_caller]
    fn str(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _src: &(dyn MemArg + '_),
        _mem: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("str instruction not implemented")
    }

    /// Emits a BL (branch with link) / call instruction.
    #[track_caller]
    fn bl(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("bl instruction not implemented")
    }

    /// Emits a B (unconditional branch) instruction.
    #[track_caller]
    fn b(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("b instruction not implemented")
    }

    /// Emits a BX (branch and exchange) instruction.
    #[track_caller]
    fn bx(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("bx instruction not implemented")
    }

    /// Emits a return: `bx lr`.
    #[track_caller]
    fn ret(&mut self, _ctx: &mut Context, _cfg: crate::ArmArch) -> Result<(), Self::Error> {
        todo!("ret instruction not implemented")
    }

    /// Materialize a 32-bit immediate into `dest`.
    ///
    /// Text backends emit the GAS `ldr Rd, =imm` pseudo (always assemblable).
    #[track_caller]
    fn mov_imm(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _dest: &(dyn MemArg + '_),
        _imm: u64,
    ) -> Result<(), Self::Error> {
        todo!("mov_imm instruction not implemented")
    }
}

/// Extended writer trait with label support.
pub trait Writer<L, Context>: WriterCore<Context> {
    /// Sets a label at the current position.
    #[track_caller]
    fn set_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _s: L,
    ) -> Result<(), Self::Error> {
        todo!("set_label not implemented")
    }

    /// Emits a BL to a label.
    #[track_caller]
    fn bl_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("bl_label not implemented")
    }

    /// Emits a B to a label.
    #[track_caller]
    fn b_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("b_label not implemented")
    }
}

/// Forwards [`WriterCore`] / [`Writer`] through `&mut T` and (with `alloc`) `Box<T>`.
#[macro_export]
macro_rules! writer_dispatch {
    ($( [ $($t:tt)* ] [$($u:tt)*] $ty:ty => $e:ty [$l:ty] [ $ctx:ty] [$wrapped:ty]),*) => {
        const _: () = {
            $(
                impl<$($t)*> $crate::out::WriterCore<$ctx> for $ty {
                    type Error = $e;
                    fn mov(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mov(&mut **self, ctx, cfg, dest, src)
                    }
                    fn add(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::add(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn sub(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::sub(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn and(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::and(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn orr(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::orr(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn eor(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::eor(&mut **self, ctx, cfg, dest, a, b)
                    }
                    fn cmp(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::cmp(&mut **self, ctx, cfg, a, b)
                    }
                    fn ldr(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ldr(&mut **self, ctx, cfg, dest, mem)
                    }
                    fn str(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, src: &(dyn $crate::out::arg::MemArg + '_), mem: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::str(&mut **self, ctx, cfg, src, mem)
                    }
                    fn bl(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, target: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::bl(&mut **self, ctx, cfg, target)
                    }
                    fn b(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, target: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::b(&mut **self, ctx, cfg, target)
                    }
                    fn bx(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, target: &(dyn $crate::out::arg::MemArg + '_)) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::bx(&mut **self, ctx, cfg, target)
                    }
                    fn ret(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ret(&mut **self, ctx, cfg)
                    }
                    fn mov_imm(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, dest: &(dyn $crate::out::arg::MemArg + '_), imm: u64) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mov_imm(&mut **self, ctx, cfg, dest, imm)
                    }
                }
                impl<$($u)*> $crate::out::Writer<$l, $ctx> for $ty {
                    fn set_label(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, s: $l) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::set_label(&mut **self, ctx, cfg, s)
                    }
                    fn bl_label(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, label: $l) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::bl_label(&mut **self, ctx, cfg, label)
                    }
                    fn b_label(&mut self, ctx: &mut $ctx, cfg: $crate::ArmArch, label: $l) -> Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::b_label(&mut **self, ctx, cfg, label)
                    }
                }
            )*
        };
    };
}

writer_dispatch!(
    [ T: WriterCore<Context> + ?Sized, Context ] [ T: Writer<L, Context> + ?Sized, L, Context ] &'_ mut T => T::Error [L] [Context] [T]
);

#[cfg(feature = "alloc")]
writer_dispatch!(
    [ T: WriterCore<Context> + ?Sized, Context ] [ T: Writer<L, Context> + ?Sized, L, Context ] ::alloc::boxed::Box<T> => T::Error [L] [Context] [T]
);
