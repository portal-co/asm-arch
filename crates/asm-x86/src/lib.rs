//! x86 (i686) assembly types and output generation.
//!
//! Focused Phase 1 surface for 32-bit x86 emit: eight GPRs, text + iced backends,
//! and a small WriterCore instruction set.
//!
//! # Features
//!
//! - `alloc`: Enables heap allocation support
//! - `iced`: Binary encoding via `iced-x86` in 32-bit mode (`Encoder::new(32)`)

#![no_std]
#[cfg(feature = "alloc")]
extern crate alloc;
#[doc(hidden)]
pub mod __ {
    pub use core;
}

use core::fmt::Display;
use portal_pc_asm_common::types::mem::MemorySize;

/// 32-bit register names (eax, ecx, edx, ebx, esp, ebp, esi, edi).
static REG_NAMES: &'static [&'static str; 8] =
    &["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"];
/// 16-bit register names (ax, cx, dx, bx, sp, bp, si, di).
static REG_NAMES_16: &'static [&'static str; 8] = &["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"];
/// 8-bit register names (al, cl, dl, bl, ah, ch, dh, bh).
static REG_NAMES_8: &'static [&'static str; 8] = &["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"];

/// Register class for display formatting.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[non_exhaustive]
pub enum RegisterClass {
    /// General-purpose register (eax, ebx, …).
    #[default]
    Gpr,
}

/// Display options for formatting assembly operands.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[non_exhaustive]
pub struct DisplayOpts {
    /// The target architecture configuration.
    pub arch: X86Arch,
    /// The register class for display.
    pub reg_class: RegisterClass,
}

impl DisplayOpts {
    /// Creates display options with the given architecture and default register class.
    pub fn new(arch: X86Arch) -> Self {
        Self {
            arch,
            reg_class: Default::default(),
        }
    }
}

impl Default for DisplayOpts {
    fn default() -> Self {
        Self::new(Default::default())
    }
}

impl From<X86Arch> for DisplayOpts {
    fn from(arch: X86Arch) -> Self {
        Self::new(arch)
    }
}

/// x86 (i686) architecture configuration.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct X86Arch {
    /// Placeholder for future architecture-specific options.
    _reserved: (),
}

/// Options for formatting register names.
#[derive(Clone)]
#[non_exhaustive]
pub struct RegFormatOpts {
    /// The target architecture configuration.
    pub arch: X86Arch,
    /// The operand size for register formatting.
    pub size: MemorySize,
    /// The register class for display.
    pub reg_class: RegisterClass,
}

impl RegFormatOpts {
    /// Creates formatting options with the given architecture and default (32-bit) size.
    pub fn default_with_arch(arch: X86Arch) -> Self {
        Self::default_with_arch_and_size(arch, MemorySize::_32)
    }
    /// Creates formatting options with the given architecture and size.
    pub fn default_with_arch_and_size(arch: X86Arch, size: MemorySize) -> Self {
        Self {
            arch,
            size,
            reg_class: Default::default(),
        }
    }
    /// Creates formatting options with the given architecture, size, and register class.
    pub fn with_reg_class(arch: X86Arch, size: MemorySize, reg_class: RegisterClass) -> Self {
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

/// x86 condition codes for conditional instructions.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
#[non_exhaustive]
pub enum ConditionCode {
    /// Overflow (OF=1).
    O,
    /// No overflow (OF=0).
    NO,
    /// Below / Carry (CF=1).
    B,
    /// Not below / No carry (CF=0).
    NB,
    /// Equal / Zero (ZF=1).
    E,
    /// Not equal / Not zero (ZF=0).
    NE,
    /// Not above (CF=1 or ZF=1).
    NA,
    /// Above (CF=0 and ZF=0).
    A,
    /// Sign (SF=1).
    S,
    /// No sign (SF=0).
    NS,
    /// Parity (PF=1).
    P,
    /// No parity (PF=0).
    NP,
    /// Less (SF≠OF).
    L,
    /// Not less (SF=OF).
    NL,
    /// Not greater (ZF=1 or SF≠OF).
    NG,
    /// Greater (ZF=0 and SF=OF).
    G,
}

impl Display for ConditionCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ConditionCode::O => write!(f, "o"),
            ConditionCode::NO => write!(f, "no"),
            ConditionCode::B => write!(f, "b"),
            ConditionCode::NB => write!(f, "nb"),
            ConditionCode::E => write!(f, "e"),
            ConditionCode::NE => write!(f, "ne"),
            ConditionCode::NA => write!(f, "na"),
            ConditionCode::A => write!(f, "a"),
            ConditionCode::S => write!(f, "s"),
            ConditionCode::NS => write!(f, "ns"),
            ConditionCode::P => write!(f, "p"),
            ConditionCode::NP => write!(f, "np"),
            ConditionCode::L => write!(f, "l"),
            ConditionCode::NL => write!(f, "nl"),
            ConditionCode::NG => write!(f, "ng"),
            ConditionCode::G => write!(f, "g"),
        }
    }
}

#[cfg(all(test, feature = "alloc"))]
mod tests {
    use super::*;
    use crate::out::WriterCore;
    use crate::out::arg::{ArgKind, MemArgKind};
    use crate::reg::X86Reg;
    use alloc::format;
    use alloc::string::String;
    use core::fmt::Write;
    use portal_pc_asm_common::types::reg::Reg;

    #[test]
    fn test_register_display() {
        let cfg = X86Arch::default();
        let opts = RegFormatOpts::default_with_arch(cfg);
        assert_eq!(format!("{}", X86Reg::display(&Reg(0), opts.clone())), "eax");
        assert_eq!(format!("{}", X86Reg::display(&Reg(1), opts.clone())), "ecx");
        assert_eq!(format!("{}", X86Reg::display(&Reg(4), opts.clone())), "esp");
        assert_eq!(format!("{}", X86Reg::display(&Reg(7), opts)), "edi");
    }

    #[test]
    fn test_text_roundtrip() {
        let cfg = X86Arch::default();
        let mut out = String::new();
        let w: &mut dyn Write = &mut out;
        let eax = Reg(0);
        let ecx = Reg(1);
        let edx = Reg(2);
        WriterCore::mov(w, &mut (), cfg, &eax, &ecx).unwrap();
        WriterCore::add(w, &mut (), cfg, &eax, &edx).unwrap();
        WriterCore::sub(w, &mut (), cfg, &eax, &ecx).unwrap();
        WriterCore::and(w, &mut (), cfg, &eax, &ecx).unwrap();
        WriterCore::or(w, &mut (), cfg, &eax, &ecx).unwrap();
        WriterCore::xor(w, &mut (), cfg, &eax, &ecx).unwrap();
        WriterCore::push(w, &mut (), cfg, &eax).unwrap();
        WriterCore::pop(w, &mut (), cfg, &eax).unwrap();
        WriterCore::call(w, &mut (), cfg, &eax).unwrap();
        WriterCore::jmp(w, &mut (), cfg, &eax).unwrap();
        WriterCore::lea(w, &mut (), cfg, &eax, &MemArgKind::Mem {
            base: ArgKind::Reg { reg: Reg(5), size: MemorySize::_32 },
            offset: None,
            disp: 8,
            size: MemorySize::_32,
            reg_class: RegisterClass::Gpr,
        }).unwrap();
        WriterCore::cmp(w, &mut (), cfg, &eax, &ecx).unwrap();
        WriterCore::ret(w, &mut (), cfg).unwrap();
        assert_eq!(
            out,
            "mov eax, ecx\n\
             add eax, edx\n\
             sub eax, ecx\n\
             and eax, ecx\n\
             or eax, ecx\n\
             xor eax, ecx\n\
             push eax\n\
             pop eax\n\
             call eax\n\
             jmp eax\n\
             lea eax, dword ptr [ebp+8]\n\
             cmp eax, ecx\n\
             ret\n"
        );
    }

    #[cfg(feature = "iced")]
    #[test]
    fn test_iced_binary_encodes() {
        use crate::out::iced::IcedWriter;
        use iced_x86::{Decoder, DecoderOptions, Instruction};

        let cfg = X86Arch::default();
        let mut w = IcedWriter::<crate::out::iced::NoLabel>::new(0);
        let eax = Reg(0);
        let ecx = Reg(1);
        let mem = MemArgKind::Mem {
            base: ArgKind::Reg {
                reg: Reg(5),
                size: MemorySize::_32,
            },
            offset: None,
            disp: 0,
            size: MemorySize::_32,
            reg_class: RegisterClass::Gpr,
        };

        WriterCore::mov(&mut w, &mut (), cfg, &eax, &ecx).unwrap();
        WriterCore::add(&mut w, &mut (), cfg, &eax, &ecx).unwrap();
        WriterCore::mov(&mut w, &mut (), cfg, &eax, &mem).unwrap(); // load
        WriterCore::mov(&mut w, &mut (), cfg, &mem, &eax).unwrap(); // store
        WriterCore::call(&mut w, &mut (), cfg, &eax).unwrap();
        WriterCore::ret(&mut w, &mut (), cfg).unwrap();

        let bytes = w.into_bytes();
        assert!(!bytes.is_empty());

        let mut decoder = Decoder::new(32, &bytes, DecoderOptions::NONE);
        let mut instr = Instruction::default();
        let mut count = 0usize;
        while decoder.can_decode() {
            decoder.decode_out(&mut instr);
            assert_ne!(instr.code(), iced_x86::Code::INVALID);
            count += 1;
        }
        assert_eq!(count, 6);
    }
}
