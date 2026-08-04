//! Register handling and formatting for AArch32.

use core::fmt::{Display, Formatter};

use portal_pc_asm_common::types::reg::Reg;

use crate::*;

/// Trait for AArch32 register operations.
pub trait ArmReg: crate::out::arg::Arg + Sized {
    /// Formats the register to the given formatter with the specified options.
    fn format(&self, f: &mut Formatter<'_>, opts: &RegFormatOpts) -> core::fmt::Result;

    /// Creates a displayable representation of the register with the given options.
    fn display<'a>(&'a self, opts: RegFormatOpts) -> RegDisplay;
}

impl ArmReg for Reg {
    fn format(&self, f: &mut Formatter<'_>, _opts: &RegFormatOpts) -> core::fmt::Result {
        let idx = (self.0 as usize) % 16;
        write!(f, "{}", REG_NAMES[idx])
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
        ArmReg::format(&self.reg, f, &self.opts)
    }
}
