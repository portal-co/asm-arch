//! Register allocation integration for AArch64.
//!
//! This module provides types and functions for integrating with the register
//! allocator, including register kind definitions, Cmd processing, and state
//! initialization.

use crate::{AArch64Arch, out::WriterCore};
use portal_solutions_asm_regalloc::{Cmd, RegAlloc, RegAllocFrame, Target};

/// Register kind for AArch64.
///
/// Distinguishes between integer/general-purpose registers and floating-point/SIMD registers.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum RegKind {
    /// Integer/general-purpose register.
    Int = 0,
    /// Floating-point/SIMD register.
    Float = 1,
}

impl TryFrom<usize> for RegKind {
    type Error = ();

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(RegKind::Int),
            1 => Ok(RegKind::Float),
            _ => Err(()),
        }
    }
}

/// Process a single register allocation command, emitting assembly instructions.
///
/// # Arguments
/// * `writer` - The instruction writer to emit to
/// * `arch` - The AArch64 architecture configuration
/// * `cmd` - The register allocation command to process
///
/// # Returns
/// Result indicating success or a writer error
pub fn process_cmd<Context, E: core::error::Error>(
    writer: &mut (dyn WriterCore<Context, Error = E> + '_),
    ctx: &mut Context,
    arch: AArch64Arch,
    cmd: &Cmd<RegKind>,
) -> Result<(), E> {
    use portal_pc_asm_common::types::reg::Reg;

    match cmd {
        Cmd::Push(target) => {
            let reg = Reg(target.reg);
            // AArch64 doesn't have a push instruction, use str with pre-indexed
            // addressing. The stride is 16 bytes, not 8: AAPCS64 requires SP to
            // stay 16-byte aligned at all times (e.g. across any call or trap),
            // so every slot on this stack must be 16 bytes even though the
            // value stored is 8 — matching the convention callers building on
            // this regalloc already use for their own (non-regalloc) push/pop
            // of the same stack (see e.g. portal-solutions-blitz-aarch64's
            // `naive::WASM_SLOT`). A caller mixing 8-byte regalloc pushes with
            // 16-byte pushes of its own on the same SP would silently
            // desynchronize the two, corrupting every stack-relative access
            // downstream.
            // [sp, #-16]! means: sp = sp - 16, then str to [sp]
            let sp = Reg(31); // sp register
            match target.kind {
                RegKind::Int => {
                    let mem = crate::out::arg::MemArgKind::Mem {
                        base: sp,
                        offset: None,
                        disp: -16,
                        size: portal_pc_asm_common::types::mem::MemorySize::_64,
                        reg_class: crate::RegisterClass::Gpr,
                        mode: crate::out::arg::AddressingMode::PreIndex,
                    };
                    writer.str(ctx, arch, &reg, &mem)
                }
                RegKind::Float => {
                    let mem = crate::out::arg::MemArgKind::Mem {
                        base: sp,
                        offset: None,
                        disp: -16,
                        size: portal_pc_asm_common::types::mem::MemorySize::_64,
                        reg_class: crate::RegisterClass::Simd,
                        mode: crate::out::arg::AddressingMode::PreIndex,
                    };
                    writer.str(ctx, arch, &reg, &mem)
                }
            }
        }
        Cmd::Pop(target) => {
            let reg = Reg(target.reg);
            // AArch64 doesn't have a pop instruction, use ldr with post-indexed
            // addressing. 16-byte stride — see the matching note on Cmd::Push.
            // [sp], #16 means: ldr from [sp], then sp = sp + 16
            let sp = Reg(31); // sp register
            match target.kind {
                RegKind::Int => {
                    let mem = crate::out::arg::MemArgKind::Mem {
                        base: sp,
                        offset: None,
                        disp: 16,
                        size: portal_pc_asm_common::types::mem::MemorySize::_64,
                        reg_class: crate::RegisterClass::Gpr,
                        mode: crate::out::arg::AddressingMode::PostIndex,
                    };
                    writer.ldr(ctx, arch, &reg, &mem)
                }
                RegKind::Float => {
                    let mem = crate::out::arg::MemArgKind::Mem {
                        base: sp,
                        offset: None,
                        disp: 16,
                        size: portal_pc_asm_common::types::mem::MemorySize::_64,
                        reg_class: crate::RegisterClass::Simd,
                        mode: crate::out::arg::AddressingMode::PostIndex,
                    };
                    writer.ldr(ctx, arch, &reg, &mem)
                }
            }
        }
        Cmd::GetLocal { dest, local } => {
            let reg = Reg(dest.reg);
            let fp = Reg(29); // x29 is frame pointer
            let mem = crate::out::arg::MemArgKind::Mem {
                base: fp,
                offset: None,
                disp: -((*local as i32 + 1) * 8), // locals are negative offsets from fp
                size: portal_pc_asm_common::types::mem::MemorySize::_64,
                reg_class: match dest.kind {
                    RegKind::Int => crate::RegisterClass::Gpr,
                    RegKind::Float => crate::RegisterClass::Simd,
                },
                mode: crate::out::arg::AddressingMode::Offset,
            };
            writer.ldr(ctx, arch, &reg, &mem)
        }
        Cmd::SetLocal { src, local } => {
            let reg = Reg(src.reg);
            let fp = Reg(29); // x29 is frame pointer
            let mem = crate::out::arg::MemArgKind::Mem {
                base: fp,
                offset: None,
                disp: -((*local as i32 + 1) * 8), // locals are negative offsets from fp
                size: portal_pc_asm_common::types::mem::MemorySize::_64,
                reg_class: match src.kind {
                    RegKind::Int => crate::RegisterClass::Gpr,
                    RegKind::Float => crate::RegisterClass::Simd,
                },
                mode: crate::out::arg::AddressingMode::Offset,
            };
            writer.str(ctx, arch, &reg, &mem)
        }
    }
}

/// Maps a register index to a physical register kind.
///
/// # Arguments
/// * `idx` - The logical register index
/// * `is_float` - Whether this is a float/SIMD register
///
/// # Returns
/// The register kind (Int or Float)
pub fn map_index_to_kind(idx: usize, is_float: bool) -> RegKind {
    if is_float {
        RegKind::Float
    } else {
        RegKind::Int
    }
}

/// Initialize register allocation state for AArch64.
///
/// Creates a RegAlloc instance with the specified number of registers per kind,
/// reserving specific registers according to the calling convention.
///
/// # Type Parameters
/// * `N` - Number of registers per kind (typically 32 for AArch64)
///
/// # Arguments
/// * `_arch` - The AArch64 architecture configuration (currently unused)
///
/// # Returns
/// A newly initialized RegAlloc instance with appropriate registers reserved
pub fn init_regalloc<const N: usize>(
    _arch: AArch64Arch,
) -> RegAlloc<RegKind, N, [[RegAllocFrame<RegKind>; N]; 2]> {
    // Initialize integer register frame
    let mut int_frame: [RegAllocFrame<RegKind>; N] = core::array::from_fn(|_| RegAllocFrame::Empty);

    // Reserve x18: the AAPCS64 "platform register". On Apple/Darwin AArch64 the
    // kernel ZEROES x18 across exception/syscall entry — including the page
    // faults triggered when generated code first touches a fresh native-stack
    // page mid-marshalling — so any value a consumer keeps in x18 is silently
    // destroyed on real hardware (this caused a megabinary-scale register-file
    // corruption in wasm-blitz's native lane; emulators such as Unicorn
    // preserve x18, so it only faults on bare metal). Reserve it by default so
    // every consumer is safe; a consumer targeting a platform where x18 is a
    // free scratch register (e.g. Linux) may clear this back to
    // `RegAllocFrame::Empty`.
    if N > 18 {
        int_frame[18] = RegAllocFrame::Reserved;
    }

    // Reserve x29 (frame pointer), x30 (link register), and x31 (stack pointer)
    if N > 29 {
        int_frame[29] = RegAllocFrame::Reserved;
    }
    if N > 30 {
        int_frame[30] = RegAllocFrame::Reserved;
    }
    if N > 31 {
        int_frame[31] = RegAllocFrame::Reserved;
    }

    // Initialize float register frame
    let float_frame: [RegAllocFrame<RegKind>; N] = core::array::from_fn(|_| RegAllocFrame::Empty);

    // Create frames array directly without MaybeUninit
    let frames = [int_frame, float_frame];

    RegAlloc { frames, tos: None }
}
