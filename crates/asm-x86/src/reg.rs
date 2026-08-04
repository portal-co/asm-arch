//! Register handling and formatting for x86 (i686).

use core::fmt::{Display, Formatter};

use portal_pc_asm_common::types::mem::MemorySize;
use portal_pc_asm_common::types::reg::Reg;

use crate::*;

/// Trait for x86 (i686) register operations.
pub trait X86Reg: crate::out::arg::Arg + Sized {
    /// Formats the register to the given formatter with the specified options.
    fn format(&self, f: &mut Formatter<'_>, opts: &RegFormatOpts) -> core::fmt::Result;

    /// Creates a displayable representation of the register with the given options.
    fn display<'a>(&'a self, opts: RegFormatOpts) -> RegDisplay;
}

impl X86Reg for Reg {
    fn format(&self, f: &mut Formatter<'_>, opts: &RegFormatOpts) -> core::fmt::Result {
        let idx = (self.0 as usize) % 8;
        match opts.reg_class {
            crate::RegisterClass::Gpr => write!(
                f,
                "{}",
                &(match &opts.size {
                    MemorySize::_8 => REG_NAMES_8,
                    MemorySize::_16 => REG_NAMES_16,
                    // Default native width for i686 is 32-bit.
                    MemorySize::_32 | _ => REG_NAMES,
                })[idx]
            ),
        }
    }

    fn display<'a>(&'a self, opts: RegFormatOpts) -> RegDisplay {
        RegDisplay { reg: *self, opts }
    }
}

/// A displayable wrapper for a register with formatting options.
pub struct RegDisplay {
    reg: Reg,
    opts: RegFormatOpts,
}

impl Display for RegDisplay {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        X86Reg::format(&self.reg, f, &self.opts)
    }
}
