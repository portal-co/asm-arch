//! AArch32 (ARMv7-A / A32) assembly types and output generation.
//!
//! Phase 1 crate: register naming (`r0`–`r15`), a [`WriterCore`](out::WriterCore)
//! surface with default `todo!` stubs, plus text (`fmt::Write`) and optional
//! hand-rolled little-endian A32 binary backends for a core instruction set.
//!
//! Distinct from [`portal-solutions-asm-aarch64`](../asm-aarch64) (AArch64 / A64).

#![no_std]
#[cfg(feature = "alloc")]
extern crate alloc;
#[doc(hidden)]
pub mod __ {
    pub use core;
}

use core::fmt::Display;
use portal_pc_asm_common::types::mem::MemorySize;

/// AArch32 GPR names: `r0`–`r12`, `sp` (r13), `lr` (r14), `pc` (r15).
static REG_NAMES: &'static [&'static str; 16] = &[
    "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "r11", "r12", "sp", "lr",
    "pc",
];

/// Register class for display formatting.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[non_exhaustive]
pub enum RegisterClass {
    /// General-purpose register (`r0`–`r15`).
    #[default]
    Gpr,
}

/// Display options for formatting assembly operands.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[non_exhaustive]
pub struct DisplayOpts {
    /// The target architecture configuration.
    pub arch: ArmArch,
    /// The register class for display.
    pub reg_class: RegisterClass,
}

impl DisplayOpts {
    /// Creates display options with the given architecture and default register class.
    pub fn new(arch: ArmArch) -> Self {
        Self {
            arch,
            reg_class: Default::default(),
        }
    }

    /// Creates display options with the given architecture and register class.
    pub fn with_reg_class(arch: ArmArch, reg_class: RegisterClass) -> Self {
        Self { arch, reg_class }
    }
}

impl Default for DisplayOpts {
    fn default() -> Self {
        Self::new(Default::default())
    }
}

impl From<ArmArch> for DisplayOpts {
    fn from(arch: ArmArch) -> Self {
        Self::new(arch)
    }
}

/// AArch32 / ARMv7-A architecture configuration.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct ArmArch {
    /// Placeholder for future architecture-specific options (Thumb, VFP, etc.).
    _reserved: (),
}

/// Options for formatting register names.
#[derive(Clone)]
#[non_exhaustive]
pub struct RegFormatOpts {
    /// The target architecture configuration.
    pub arch: ArmArch,
    /// The operand size for register formatting.
    pub size: MemorySize,
    /// The register class for display.
    pub reg_class: RegisterClass,
}

impl RegFormatOpts {
    /// Creates formatting options with the given architecture and default size.
    pub fn default_with_arch(arch: ArmArch) -> Self {
        Self::default_with_arch_and_size(arch, MemorySize::_32)
    }

    /// Creates formatting options with the given architecture and size.
    pub fn default_with_arch_and_size(arch: ArmArch, size: MemorySize) -> Self {
        Self {
            arch,
            size,
            reg_class: Default::default(),
        }
    }

    /// Creates formatting options with the given architecture, size, and register class.
    pub fn with_reg_class(arch: ArmArch, size: MemorySize, reg_class: RegisterClass) -> Self {
        Self {
            arch,
            size,
            reg_class,
        }
    }
}

impl Default for RegFormatOpts {
    fn default() -> Self {
        Self::default_with_arch(Default::default())
    }
}

/// Instruction output generation module.
pub mod out;
/// Register handling and formatting module.
pub mod reg;

/// AArch32 condition codes for conditional instructions.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
#[non_exhaustive]
pub enum ConditionCode {
    /// Equal (Z == 1).
    EQ = 0b0000,
    /// Not equal (Z == 0).
    NE = 0b0001,
    /// Carry set / Unsigned higher or same (C == 1).
    CS = 0b0010,
    /// Carry clear / Unsigned lower (C == 0).
    CC = 0b0011,
    /// Minus / Negative (N == 1).
    MI = 0b0100,
    /// Plus / Positive or zero (N == 0).
    PL = 0b0101,
    /// Overflow set (V == 1).
    VS = 0b0110,
    /// Overflow clear (V == 0).
    VC = 0b0111,
    /// Unsigned higher (C == 1 && Z == 0).
    HI = 0b1000,
    /// Unsigned lower or same (C == 0 || Z == 1).
    LS = 0b1001,
    /// Signed greater than or equal (N == V).
    GE = 0b1010,
    /// Signed less than (N != V).
    LT = 0b1011,
    /// Signed greater than (Z == 0 && N == V).
    GT = 0b1100,
    /// Signed less than or equal (Z == 1 || N != V).
    LE = 0b1101,
    /// Always (unconditional).
    AL = 0b1110,
}

impl Display for ConditionCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ConditionCode::EQ => write!(f, "eq"),
            ConditionCode::NE => write!(f, "ne"),
            ConditionCode::CS => write!(f, "cs"),
            ConditionCode::CC => write!(f, "cc"),
            ConditionCode::MI => write!(f, "mi"),
            ConditionCode::PL => write!(f, "pl"),
            ConditionCode::VS => write!(f, "vs"),
            ConditionCode::VC => write!(f, "vc"),
            ConditionCode::HI => write!(f, "hi"),
            ConditionCode::LS => write!(f, "ls"),
            ConditionCode::GE => write!(f, "ge"),
            ConditionCode::LT => write!(f, "lt"),
            ConditionCode::GT => write!(f, "gt"),
            ConditionCode::LE => write!(f, "le"),
            ConditionCode::AL => write!(f, "al"),
        }
    }
}

#[cfg(all(test, feature = "alloc"))]
mod tests {
    use super::*;
    use crate::out::WriterCore;
    use crate::out::arg::MemArgKind;
    use crate::reg::ArmReg;
    use alloc::string::String;
    use alloc::format;
    use core::fmt::Write;
    use portal_pc_asm_common::types::reg::Reg;

    #[test]
    fn test_register_display() {
        let cfg = ArmArch::default();
        let opts = RegFormatOpts::default_with_arch(cfg);

        assert_eq!(format!("{}", ArmReg::display(&Reg(0), opts.clone())), "r0");
        assert_eq!(format!("{}", ArmReg::display(&Reg(1), opts.clone())), "r1");
        assert_eq!(format!("{}", ArmReg::display(&Reg(12), opts.clone())), "r12");
        assert_eq!(format!("{}", ArmReg::display(&Reg(13), opts.clone())), "sp");
        assert_eq!(format!("{}", ArmReg::display(&Reg(14), opts.clone())), "lr");
        assert_eq!(format!("{}", ArmReg::display(&Reg(15), opts)), "pc");
    }

    #[test]
    fn test_text_mnemonics() {
        let cfg = ArmArch::default();
        let mut out = String::new();
        let mut ctx = ();
        {
            let w: &mut dyn Write = &mut out;
            w.mov(&mut ctx, cfg, &Reg(0), &Reg(1)).unwrap();
            w.add(&mut ctx, cfg, &Reg(0), &Reg(1), &Reg(2)).unwrap();
            w.sub(&mut ctx, cfg, &Reg(3), &Reg(4), &Reg(5)).unwrap();
            w.ldr(
                &mut ctx,
                cfg,
                &Reg(0),
                &MemArgKind::Mem {
                    base: Reg(1),
                    offset: None,
                    disp: 4,
                    size: MemorySize::_32,
                },
            )
            .unwrap();
            w.str(
                &mut ctx,
                cfg,
                &Reg(0),
                &MemArgKind::Mem {
                    base: Reg(13),
                    offset: None,
                    disp: 0,
                    size: MemorySize::_32,
                },
            )
            .unwrap();
            w.bl(&mut ctx, cfg, &0i32).unwrap();
            w.bx(&mut ctx, cfg, &Reg(14)).unwrap();
            w.ret(&mut ctx, cfg).unwrap();
            w.and(&mut ctx, cfg, &Reg(0), &Reg(1), &Reg(2)).unwrap();
            w.orr(&mut ctx, cfg, &Reg(0), &Reg(1), &Reg(2)).unwrap();
            w.eor(&mut ctx, cfg, &Reg(0), &Reg(1), &Reg(2)).unwrap();
            w.cmp(&mut ctx, cfg, &Reg(0), &Reg(1)).unwrap();
            w.b(&mut ctx, cfg, &0i32).unwrap();
        }

        assert!(out.contains("mov r0, r1"));
        assert!(out.contains("add r0, r1, r2"));
        assert!(out.contains("sub r3, r4, r5"));
        assert!(out.contains("ldr r0, [r1, #4]"));
        assert!(out.contains("str r0, [sp]"));
        assert!(out.contains("bl "));
        assert!(out.contains("bx lr"));
        assert!(out.contains("bx lr\n") || out.lines().any(|l| l == "bx lr"));
        assert!(out.contains("and r0, r1, r2"));
        assert!(out.contains("orr r0, r1, r2"));
        assert!(out.contains("eor r0, r1, r2"));
        assert!(out.contains("cmp r0, r1"));
        assert!(out.contains("b "));
        // Ensure no AArch64 naming leaked in.
        assert!(!out.contains("x0"));
        assert!(!out.contains("w0"));
    }

    #[cfg(feature = "bin-backend")]
    #[test]
    fn test_binary_encodes_core_ops() {
        use crate::out::bin::ArmWriter;

        let cfg = ArmArch::default();
        let mut ctx = ();
        let mut w: ArmWriter<()> = ArmWriter::new();

        w.mov(&mut ctx, cfg, &Reg(0), &Reg(1)).unwrap();
        w.add(&mut ctx, cfg, &Reg(0), &Reg(1), &Reg(2)).unwrap();
        w.ldr(
            &mut ctx,
            cfg,
            &Reg(0),
            &MemArgKind::Mem {
                base: Reg(1),
                offset: None,
                disp: 4,
                size: MemorySize::_32,
            },
        )
        .unwrap();
        w.str(
            &mut ctx,
            cfg,
            &Reg(0),
            &MemArgKind::Mem {
                base: Reg(13),
                offset: None,
                disp: 0,
                size: MemorySize::_32,
            },
        )
        .unwrap();
        w.bl(&mut ctx, cfg, &0i32).unwrap();

        let bytes = w.into_bytes();
        assert!(!bytes.is_empty());
        assert_eq!(bytes.len() % 4, 0);
        assert!(bytes.len() >= 20);

        // mov r0, r1 → e1a00001
        assert_eq!(&bytes[0..4], &0xE1A0_0001u32.to_le_bytes());
        // add r0, r1, r2 → e0810002
        assert_eq!(&bytes[4..8], &0xE081_0002u32.to_le_bytes());
        // ldr r0, [r1, #4] → e5910004
        assert_eq!(&bytes[8..12], &0xE591_0004u32.to_le_bytes());
        // str r0, [sp] → e58d0000
        assert_eq!(&bytes[12..16], &0xE58D_0000u32.to_le_bytes());
        // bl #0 → eb000000
        assert_eq!(&bytes[16..20], &0xEB00_0000u32.to_le_bytes());
    }
}
