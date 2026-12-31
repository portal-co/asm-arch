# asm-arch

Assembly target types and data structures for code generation and manipulation.

## Overview

This workspace provides a collection of crates for working with assembly-level representations and code generation, primarily focused on x86-64 architecture support with extensible semantics and register allocation utilities.

## Crates

Note: The RISC-V crate `portal-solutions-asm-riscv64` includes a robust desugaring wrapper to
handle complex memory addressing and operand materialization. See `crates/asm-riscv64/src/desugar.rs` for details.

Changelog (desugaring improvements):

- Hardened temp selection with optional stack-spill behavior when temps conflict.
- Preserves memory access `MemorySize` and `RegisterClass` across materializations.
- Properly folds large displacements into base registers and avoids mem→mem clobbers.
- Added comprehensive unit tests covering scale factors, large displacements, temp conflicts, and mem→mem cases.



### portal-solutions-asm-x86-64

Core x86-64 assembly types and output generation.

- **Architecture configuration** (`X64Arch`): Configure x86-64 features like APX (Advanced Performance Extensions)
- **Register handling** (`reg`): Register formatting and display with support for different sizes (8/16/32/64-bit)
- **Condition codes** (`ConditionCode`): x86-64 condition codes for conditional instructions
- **Instruction output** (`out`): Traits and implementations for generating assembly output
  - `WriterCore`: Core trait for emitting individual instructions
  - `Writer`: Extended trait with label support
  - Argument types (`arg`): Memory and register operand representations

### portal-solutions-asm-aarch64

AArch64 (ARM64) assembly types and output generation, with x86-64 translation support.

- **Architecture configuration** (`AArch64Arch`): AArch64-specific configuration
- **Register handling** (`reg`): Support for 31 GPRs (X0-X30) plus SP, and 32 SIMD registers (V0-V31)
- **Condition codes** (`ConditionCode`): Complete AArch64 condition code set
- **Instruction output** (`out`): Full instruction generation similar to x86-64
- **x64_shim** (optional): Translation guide for mapping x86-64 instructions to AArch64
  - Condition code translation
  - Instruction mapping documentation
  - Performance notes for complex translations

### portal-solutions-asm-riscv32

RISC-V 32-bit (RV32 / ILP32) assembly types and output generation *(planned)*.

- Writer surface for `blitz-riscv32` and other ILP32 emitters
- Parallel to `portal-solutions-asm-riscv64`, sized for 32-bit GPRs and addresses

### portal-solutions-asm-arm

AArch32 / ARMv7-A (A32) assembly types and output generation *(planned)*.

- A32 emit for `blitz-arm` and related ILP32 hosts
- Distinct from `portal-solutions-asm-aarch64` (AArch64 / AAPCS64)

### portal-solutions-asm-x86

x86-32 (i686) assembly types and output generation *(planned)*.

- 32-bit x86 emit for `blitz-i686` and related ILP32 hosts
- Distinct from `portal-solutions-asm-x86-64`

### portal-solutions-asm-semantics

Semantic representation of assembly operations.

- **Argument kinds** (`ArgKind`, `MemArgKind`): Represent fixed registers, slots, previous values, and literals
- **Semantic trees** (`Semantic`, `PredicateTree`): Represent conditional and computed values
- **Value operations** (`Val`): Binary operations, jumps, dereferences, and control flow

### portal-solutions-asm-regalloc

Register allocation utilities for stack-based virtual machines.

- **Register allocation** (`RegAlloc`): Manage register assignments with stack spilling
- **Frame tracking** (`RegAllocFrame`): Track register states (reserved, empty, stack, local)
- **Commands** (`Cmd`): Push, pop, and local variable operations

## Features

All crates support `no_std` environments. Enable the `alloc` feature for heap allocation support:

```toml
[dependencies]
portal-solutions-asm-x86-64 = { version = "0.1.0", features = ["alloc"] }
portal-solutions-asm-aarch64 = { version = "0.1.0", features = ["alloc", "x64_shim"] }
```

### Feature Flags

- **`alloc`**: Enable heap allocation support (available in all crates)
- **`x64_shim`** (aarch64 only): Enable x86-64 to AArch64 translation utilities

## Verification

See [Safe-assembly verification with `asm-proofs` and Aeneas](docs/safe-assembly-verification.md) for the proof architecture, required refactors, and acceptance gates. Formal verification has not started. Immediate temporary-exhaustion guards and their regression tests are complete; Aeneas and Charon proofs remain pending.

## License

MPL-2.0

## Goals
- [ ] Maintain and expand architecture support (x86-64, AArch64, RISC-V, JVM)
- [ ] Optimize register allocation algorithms
- [ ] Ensure semantic consistency across architectures

## Progress
- [ ] Implemented core support for x86-64 and AArch64
- [ ] Added register allocation and semantic modeling crates
- [ ] RISC-V desugaring improvements (hardened temp selection, large displacement folding)

---
*AI assisted*
