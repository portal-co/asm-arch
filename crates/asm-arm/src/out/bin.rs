//! Hand-rolled AArch32 (A32) little-endian binary encoder.
//!
//! All A32 instructions are fixed-width 32-bit words. Encodings use AL (always)
//! condition `0xE` unless noted.

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::out::arg::{ArgKind, MemArgKind};
use crate::out::MemArg;

/// Placeholder label type when no label tracking is needed.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum NoLabel {}

/// Binary assembler backend for AArch32.
pub struct ArmWriter<L = NoLabel> {
    buf: Vec<u8>,
    labels: BTreeMap<L, usize>,
}

impl<L> ArmWriter<L> {
    /// Creates an empty writer.
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            labels: BTreeMap::new(),
        }
    }

    /// Returns the assembled little-endian instruction bytes.
    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    /// Returns the assembled bytes and the recorded label→offset map.
    pub fn into_parts(self) -> (Vec<u8>, BTreeMap<L, usize>) {
        (self.buf, self.labels)
    }

    /// Returns a view of the assembled bytes so far.
    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }

    /// Current byte offset (number of bytes assembled so far).
    pub fn offset(&self) -> usize {
        self.buf.len()
    }

    fn emit_u32(&mut self, word: u32) {
        self.buf.extend_from_slice(&word.to_le_bytes());
    }
}

impl<L> Default for ArmWriter<L> {
    fn default() -> Self {
        Self::new()
    }
}

fn to_reg(arg: &dyn MemArg) -> u32 {
    match arg.concrete_mem_kind() {
        MemArgKind::NoMem(ArgKind::Reg { reg, .. }) => (reg.0 as u32) & 0xF,
        _ => 0,
    }
}

fn as_lit(arg: &dyn MemArg) -> Option<u64> {
    match arg.concrete_mem_kind() {
        MemArgKind::NoMem(ArgKind::Lit(v)) => Some(v),
        _ => None,
    }
}

fn lit_i32(arg: &dyn MemArg) -> i32 {
    as_lit(arg).unwrap_or(0) as i32
}

fn mem_base_disp(mem: &dyn MemArg) -> (u32, i32) {
    match mem.concrete_mem_kind() {
        MemArgKind::Mem {
            base: ArgKind::Reg { reg, .. },
            disp,
            ..
        } => ((reg.0 as u32) & 0xF, disp),
        MemArgKind::NoMem(ArgKind::Reg { reg, .. }) => ((reg.0 as u32) & 0xF, 0),
        _ => (0, 0),
    }
}

/// Encode an unsigned immediate into the A32 rotated-imm12 form, if possible.
fn encode_imm12(imm: u32) -> Option<u32> {
    if imm <= 0xff {
        return Some(imm);
    }
    // Try even rotates 2..=30 (encoded as rotate/2 in bits 11:8).
    for rot in (2u32..=30).step_by(2) {
        let rotated = imm.rotate_left(rot);
        if rotated <= 0xff {
            return Some(((rot / 2) << 8) | rotated);
        }
    }
    None
}

/// Data-processing register form: `cond | 000 | opcode | S | Rn | Rd | 00000000 | Rm`
fn dp_reg(opcode: u32, s: bool, rd: u32, rn: u32, rm: u32) -> u32 {
    0xE000_0000
        | ((opcode & 0xF) << 21)
        | (u32::from(s) << 20)
        | ((rn & 0xF) << 16)
        | ((rd & 0xF) << 12)
        | (rm & 0xF)
}

/// Data-processing immediate form: `cond | 001 | opcode | S | Rn | Rd | imm12`
fn dp_imm(opcode: u32, s: bool, rd: u32, rn: u32, imm12: u32) -> u32 {
    0xE200_0000
        | ((opcode & 0xF) << 21)
        | (u32::from(s) << 20)
        | ((rn & 0xF) << 16)
        | ((rd & 0xF) << 12)
        | (imm12 & 0xFFF)
}

/// LDR/STR immediate offset: `cond | 01 | I=0 | P=1 | U | B=0 | W=0 | L | Rn | Rt | imm12`
fn ldr_str_imm(load: bool, rt: u32, rn: u32, disp: i32) -> u32 {
    let (u, imm12) = if disp >= 0 {
        (1u32, (disp as u32) & 0xFFF)
    } else {
        (0u32, ((-disp) as u32) & 0xFFF)
    };
    0xE500_0000
        | (1 << 24) // P
        | (u << 23)
        | (u32::from(load) << 20)
        | ((rn & 0xF) << 16)
        | ((rt & 0xF) << 12)
        | imm12
}

/// Branch / branch-with-link: `cond | 101 | L | imm24` (imm24 = byte_offset / 4).
fn branch(link: bool, byte_offset: i32) -> u32 {
    let imm24 = ((byte_offset / 4) as u32) & 0x00FF_FFFF;
    0xEA00_0000 | (u32::from(link) << 24) | imm24
}

/// BX Rm: `cond | 0001 0010 1111 1111 1111 0001 | Rm`
fn bx_reg(rm: u32) -> u32 {
    0xE12F_FF10 | (rm & 0xF)
}

fn emit_dp3<L>(
    w: &mut ArmWriter<L>,
    opcode: u32,
    dest: &dyn MemArg,
    a: &dyn MemArg,
    b: &dyn MemArg,
) {
    let rd = to_reg(dest);
    let rn = to_reg(a);
    if let Some(imm) = as_lit(b) {
        if let Some(imm12) = encode_imm12(imm as u32) {
            w.emit_u32(dp_imm(opcode, false, rd, rn, imm12));
            return;
        }
        // Fall back: materialize into ip (r12) then register form.
        let lo = (imm as u32) & 0xFFFF;
        let hi = ((imm as u32) >> 16) & 0xFFFF;
        w.emit_u32(0xE300_0000 | ((lo >> 12) << 16) | (12 << 12) | (lo & 0xFFF));
        if hi != 0 {
            w.emit_u32(0xE340_0000 | ((hi >> 12) << 16) | (12 << 12) | (hi & 0xFFF));
        }
        w.emit_u32(dp_reg(opcode, false, rd, rn, 12));
        return;
    }
    w.emit_u32(dp_reg(opcode, false, rd, rn, to_reg(b)));
}

impl<L, Context> crate::out::WriterCore<Context> for ArmWriter<L> {
    type Error = core::convert::Infallible;

    fn mov(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        dest: &(dyn MemArg + '_),
        src: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        if let Some(imm) = as_lit(src) {
            return self.mov_imm(_ctx, _cfg, dest, imm);
        }
        // MOV Rd, Rm — opcode 0b1101, Rn ignored (0).
        let rd = to_reg(dest);
        let rm = to_reg(src);
        self.emit_u32(dp_reg(0b1101, false, rd, 0, rm));
        Ok(())
    }

    fn add(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        dest: &(dyn MemArg + '_),
        a: &(dyn MemArg + '_),
        b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        emit_dp3(self, 0b0100, dest, a, b);
        Ok(())
    }

    fn sub(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        dest: &(dyn MemArg + '_),
        a: &(dyn MemArg + '_),
        b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        emit_dp3(self, 0b0010, dest, a, b);
        Ok(())
    }

    fn and(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        dest: &(dyn MemArg + '_),
        a: &(dyn MemArg + '_),
        b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        emit_dp3(self, 0b0000, dest, a, b);
        Ok(())
    }

    fn orr(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        dest: &(dyn MemArg + '_),
        a: &(dyn MemArg + '_),
        b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        emit_dp3(self, 0b1100, dest, a, b);
        Ok(())
    }

    fn eor(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        dest: &(dyn MemArg + '_),
        a: &(dyn MemArg + '_),
        b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        emit_dp3(self, 0b0001, dest, a, b);
        Ok(())
    }

    fn cmp(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        a: &(dyn MemArg + '_),
        b: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        if let Some(imm) = as_lit(b) {
            if let Some(imm12) = encode_imm12(imm as u32) {
                self.emit_u32(dp_imm(0b1010, true, 0, to_reg(a), imm12));
                return Ok(());
            }
        }
        // CMP Rn, Rm — opcode 0b1010, S=1, Rd=0
        self.emit_u32(dp_reg(0b1010, true, 0, to_reg(a), to_reg(b)));
        Ok(())
    }

    fn ldr(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        dest: &(dyn MemArg + '_),
        mem: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        let (rn, disp) = mem_base_disp(mem);
        self.emit_u32(ldr_str_imm(true, to_reg(dest), rn, disp));
        Ok(())
    }

    fn str(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        src: &(dyn MemArg + '_),
        mem: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        let (rn, disp) = mem_base_disp(mem);
        self.emit_u32(ldr_str_imm(false, to_reg(src), rn, disp));
        Ok(())
    }

    fn bl(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        // Literal treated as signed byte offset from current PC (simplified).
        self.emit_u32(branch(true, lit_i32(target)));
        Ok(())
    }

    fn b(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        self.emit_u32(branch(false, lit_i32(target)));
        Ok(())
    }

    fn bx(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        target: &(dyn MemArg + '_),
    ) -> Result<(), Self::Error> {
        self.emit_u32(bx_reg(to_reg(target)));
        Ok(())
    }

    fn ret(&mut self, _ctx: &mut Context, _cfg: crate::ArmArch) -> Result<(), Self::Error> {
        // bx lr (r14)
        self.emit_u32(bx_reg(14));
        Ok(())
    }

    fn mov_imm(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        dest: &(dyn MemArg + '_),
        imm: u64,
    ) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let imm32 = imm as u32;
        if let Some(imm12) = encode_imm12(imm32) {
            // MOV Rd, #imm — opcode 0b1101
            self.emit_u32(dp_imm(0b1101, false, rd, 0, imm12));
            return Ok(());
        }
        // MOVW + optional MOVT for arbitrary 32-bit immediates.
        let lo = imm32 & 0xFFFF;
        let hi = (imm32 >> 16) & 0xFFFF;
        self.emit_u32(0xE300_0000 | ((lo >> 12) << 16) | (rd << 12) | (lo & 0xFFF));
        if hi != 0 {
            self.emit_u32(0xE340_0000 | ((hi >> 12) << 16) | (rd << 12) | (hi & 0xFFF));
        }
        Ok(())
    }
}

impl<L: Clone + Ord, Context> crate::out::Writer<L, Context> for ArmWriter<L> {
    fn set_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::ArmArch,
        s: L,
    ) -> Result<(), Self::Error> {
        self.labels.insert(s, self.buf.len());
        Ok(())
    }
}
