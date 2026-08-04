//! Instruction output generation for x86 (i686).
//!
//! - [`WriterCore`]: Core trait for emitting individual instructions
//! - [`Writer`]: Extended trait that adds label support
//!
//! # Modules
//!
//! - [`arg`]: Argument and memory operand types
//! - [`asm`]: Assembly text output implementations
//! - [`iced`]: Binary encoding via iced-x86 (feature `iced`)

use core::error::Error;

use crate::{out::arg::MemArg, *};

/// Argument types for instruction operands.
pub mod arg;
/// Assembly text output implementations.
pub mod asm;

#[cfg(feature = "iced")]
pub mod iced;

/// Core trait for writing x86 (i686) instructions.
pub trait WriterCore<Context> {
    /// The error type returned by instruction emission methods.
    type Error: Error;

    /// Emits a MOV (move) instruction.
    #[track_caller]
    fn mov(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("mov instruction not implemented")
    }

    /// Emits an ADD instruction.
    #[track_caller]
    fn add(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("add instruction not implemented")
    }

    /// Emits a SUB instruction.
    #[track_caller]
    fn sub(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("sub instruction not implemented")
    }

    /// Emits an AND instruction.
    #[track_caller]
    fn and(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("and instruction not implemented")
    }

    /// Emits an OR instruction.
    #[track_caller]
    fn or(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("or instruction not implemented")
    }

    /// Emits an XOR instruction.
    #[track_caller]
    fn xor(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("xor instruction not implemented")
    }

    /// Emits a PUSH instruction.
    #[track_caller]
    fn push(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("push instruction not implemented")
    }

    /// Emits a POP instruction.
    #[track_caller]
    fn pop(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("pop instruction not implemented")
    }

    /// Emits a CALL instruction.
    #[track_caller]
    fn call(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("call instruction not implemented")
    }

    /// Emits a JMP (unconditional jump) instruction.
    #[track_caller]
    fn jmp(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _op: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("jmp instruction not implemented")
    }

    /// Emits a RET instruction.
    #[track_caller]
    fn ret(&mut self, _ctx: &mut Context, _cfg: crate::X86Arch) -> Result<(), Self::Error> {
        todo!("ret instruction not implemented")
    }

    /// Emits a LEAVE instruction (`mov esp, ebp; pop ebp`).
    #[track_caller]
    fn leave(&mut self, _ctx: &mut Context, _cfg: crate::X86Arch) -> Result<(), Self::Error> {
        todo!("leave instruction not implemented")
    }

    /// Emits a LEA (load effective address) instruction.
    #[track_caller]
    fn lea(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _dest: &(dyn MemArg + '_),
        _src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("lea instruction not implemented")
    }

    /// Emits a CMP (compare) instruction.
    #[track_caller]
    fn cmp(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _a: &(dyn MemArg + '_),
        _b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        todo!("cmp instruction not implemented")
    }

    /// Returns the current byte offset into the output stream, if tracked.
    fn current_offset(&self) -> Option<usize> {
        None
    }
}

/// Extended writer trait with label support.
pub trait Writer<L, Context>: WriterCore<Context> {
    /// Sets a label at the current position.
    #[track_caller]
    fn set_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _s: L,
    ) -> Result<(), Self::Error> {
        todo!("set_label not implemented")
    }

    /// Emits a CALL instruction to a label.
    #[track_caller]
    fn call_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("call_label not implemented")
    }

    /// Emits an unconditional jump to a label.
    #[track_caller]
    fn jmp_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::X86Arch,
        _label: L,
    ) -> Result<(), Self::Error> {
        todo!("jmp_label not implemented")
    }
}

#[macro_export]
macro_rules! writer_dispatch {
    ($( [ $($t:tt)* ] [$($u:tt)*] $ty:ty => $e:ty [$l:ty] [$ctx:ty] [$wrapped:ty]),*) => {
        const _: () = {
            $(
                impl<$($t)*> $crate::out::WriterCore<$ctx> for $ty {
                    type Error = $e;
                    fn mov(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::mov(&mut **self, ctx, cfg, dest, src)
                    }
                    fn add(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::add(&mut **self, ctx, cfg, a, b)
                    }
                    fn sub(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::sub(&mut **self, ctx, cfg, a, b)
                    }
                    fn and(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::and(&mut **self, ctx, cfg, a, b)
                    }
                    fn or(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::or(&mut **self, ctx, cfg, a, b)
                    }
                    fn xor(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::xor(&mut **self, ctx, cfg, a, b)
                    }
                    fn push(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::push(&mut **self, ctx, cfg, op)
                    }
                    fn pop(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::pop(&mut **self, ctx, cfg, op)
                    }
                    fn call(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::call(&mut **self, ctx, cfg, op)
                    }
                    fn jmp(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, op: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::jmp(&mut **self, ctx, cfg, op)
                    }
                    fn ret(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::ret(&mut **self, ctx, cfg)
                    }
                    fn leave(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::leave(&mut **self, ctx, cfg)
                    }
                    fn lea(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, dest: &(dyn $crate::out::arg::MemArg + '_), src: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::lea(&mut **self, ctx, cfg, dest, src)
                    }
                    fn cmp(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, a: &(dyn $crate::out::arg::MemArg + '_), b: &(dyn $crate::out::arg::MemArg + '_)) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::cmp(&mut **self, ctx, cfg, a, b)
                    }
                    fn current_offset(&self) -> ::core::option::Option<usize> {
                        <$wrapped as $crate::out::WriterCore<$ctx>>::current_offset(&**self)
                    }
                }
                impl<$($u)*> $crate::out::Writer<$l, $ctx> for $ty {
                    fn set_label(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, s: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::set_label(&mut **self, ctx, cfg, s)
                    }
                    fn call_label(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::call_label(&mut **self, ctx, cfg, label)
                    }
                    fn jmp_label(&mut self, ctx: &mut $ctx, cfg: $crate::X86Arch, label: $l) -> $crate::__::core::result::Result<(), Self::Error> {
                        <$wrapped as $crate::out::Writer<$l, $ctx>>::jmp_label(&mut **self, ctx, cfg, label)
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
