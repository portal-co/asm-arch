extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
#[cfg(feature = "rewindable-writer")]
use sha3::{Digest, Sha3_256};
use portal_pc_asm_common::types::mem::MemorySize;

use crate::out::arg::{AddressingMode, ArgKind, MemArgKind};
use crate::out::MemArg;

/// Placeholder label type for [`AArch64Writer`] when no label tracking is needed.
///
/// This is an uninhabited type — it can never be constructed — so a
/// `BTreeMap<NoLabel, usize>` is always empty and zero-cost.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum NoLabel {}

// ── register extraction ──────────────────────────────────────────────────────

fn to_reg(arg: &dyn MemArg) -> u32 {
    match arg.concrete_mem_kind() {
        MemArgKind::NoMem(ArgKind::Reg { reg, .. }) => reg.0 as u32,
        _ => 0,
    }
}

fn to_reg_size(arg: &dyn MemArg) -> (u32, MemorySize) {
    match arg.concrete_mem_kind() {
        MemArgKind::NoMem(ArgKind::Reg { reg, size }) => (reg.0 as u32, size),
        _ => (0, MemorySize::_64),
    }
}

fn mem_base_disp(mem: &dyn MemArg) -> (u32, i32, AddressingMode) {
    match mem.concrete_mem_kind() {
        MemArgKind::Mem { base: ArgKind::Reg { reg, .. }, disp, mode, .. } => (reg.0 as u32, disp, mode),
        MemArgKind::NoMem(ArgKind::Reg { reg, .. }) => (reg.0 as u32, 0, AddressingMode::Offset),
        _ => (0, 0, AddressingMode::Offset),
    }
}

fn lit_value(arg: &dyn MemArg) -> Option<u64> {
    match arg.concrete_mem_kind() {
        MemArgKind::NoMem(ArgKind::Lit(v)) => Some(v),
        _ => None,
    }
}

/// AAPCS64 intra-procedure scratches (IP0/IP1). Safe to clobber between calls.
const IP0: u32 = 16;
const IP1: u32 = 17;

fn addr_scratch(avoid: &[u32]) -> u32 {
    if !avoid.contains(&IP0) {
        IP0
    } else {
        IP1
    }
}

// ── binary assembler ─────────────────────────────────────────────────────────

/// Binary assembler backend for AArch64 using manual 32-bit instruction encoding.
///
/// All AArch64 instructions are fixed-width 32-bit little-endian. Suitable for
/// AOT compilation and WASM targets (no JIT allocator or FFI dependency).
///
/// The type parameter `L` is the label type used with [`Writer<L, Context>`].
/// It defaults to [`NoLabel`], which means label tracking is compiled away at
/// zero cost. Specify a concrete `L` (e.g. `u32` or a custom enum) to record
/// label→byte-offset mappings via [`set_label`](crate::out::Writer::set_label).
/// Kind-specific data for a pending label fixup.
#[derive(Clone, PartialEq, Eq, Debug)]
enum AArch64FixupKind {
    /// ADR Xd, #imm21 — need `rd` to re-encode.
    Adr { rd: u32 },
    /// ADRP Xd, label@PAGE — external only (resolved by the linker).
    AdrpPage,
    /// ADD Xd, Xn, #label@PAGEOFF — external only (resolved by the linker).
    AddLo12,
    /// B #imm26 — unconditional branch.
    B,
    /// BL #imm26 — branch-with-link.
    Bl,
    /// B.cond #imm19 — conditional branch; need condition code.
    BCond { cond: crate::ConditionCode },
}

/// Relocation kind for an unresolved (external) label, surfaced by
/// [`AArch64Writer::into_parts_with_relocs`]. Maps directly to the AArch64 ELF
/// relocation types that re-encode the immediate of a single instruction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AsmRelocKind {
    /// `BL` branch-with-link → `R_AARCH64_CALL26`.
    A64Call26,
    /// `B` unconditional branch → `R_AARCH64_JUMP26`.
    A64Jump26,
    /// `ADR` PC-relative address → `R_AARCH64_ADR_PREL_LO21`.
    A64AdrPrel21,
    /// `ADRP` page address → `R_AARCH64_ADR_PREL_PG_HI21` / `ARM64_RELOC_PAGE21`.
    A64AdrpPage21,
    /// `ADD` low-12-bits → `R_AARCH64_ADD_ABS_LO12_NC` / `ARM64_RELOC_PAGEOFF12`.
    A64AddAbsLo12,
    /// `B.cond` conditional branch → `R_AARCH64_CONDBR19`.
    A64CondBr19,
}

/// An unresolved external relocation: a label fixup whose label was never
/// defined via [`set_label`](crate::out::Writer::set_label) within this buffer,
/// so it must become an undefined-symbol relocation in the output object file.
/// The patched instruction at `byte_offset` is left with a zero immediate (the
/// linker re-encodes it); the AArch64 relocations carry no addend.
#[derive(Clone, Debug)]
pub struct UnresolvedReloc<L> {
    /// Byte offset of the 4-byte instruction to relocate.
    pub byte_offset: usize,
    /// The label (symbol) the relocation targets.
    pub label: L,
    /// The relocation kind / encoding.
    pub kind: AsmRelocKind,
    /// Relocation addend (always 0 for these AArch64 instruction relocations).
    pub addend: i64,
}

/// A pending fixup: once `set_label(label)` is called the instruction at
/// `instr_offset` is rewritten with the correct PC-relative offset.
#[derive(Clone, PartialEq, Eq, Debug)]
struct AArch64Fixup<L> {
    instr_offset: usize,
    label: L,
    kind: AArch64FixupKind,
}

/// A self-contained region drained from an [`AArch64Writer`].
///
/// Its fields remain private; callers can operate on it only through
/// `RewindableCodeWriter`.
#[cfg(feature = "rewindable-writer")]
pub struct AArch64Blob<L> {
    bytes: Vec<u8>,
    labels: BTreeMap<L, usize>,
    pending_fixups: Vec<AArch64Fixup<L>>,
    resolved_fixups: Vec<AArch64Fixup<L>>,
    hash: portal_solutions_asm_writer::CodeHash,
}

impl AArch64FixupKind {
    fn reloc_kind(&self) -> AsmRelocKind {
        match self {
            AArch64FixupKind::Adr { .. } => AsmRelocKind::A64AdrPrel21,
            AArch64FixupKind::AdrpPage => AsmRelocKind::A64AdrpPage21,
            AArch64FixupKind::AddLo12 => AsmRelocKind::A64AddAbsLo12,
            AArch64FixupKind::B => AsmRelocKind::A64Jump26,
            AArch64FixupKind::Bl => AsmRelocKind::A64Call26,
            AArch64FixupKind::BCond { .. } => AsmRelocKind::A64CondBr19,
        }
    }
}

impl<L> AArch64Fixup<L> {
    fn apply(&self, buf: &mut Vec<u8>, target: usize) {
        let delta = target as i64 - self.instr_offset as i64;
        let word: u32 = match &self.kind {
            AArch64FixupKind::Adr { rd } => {
                // ADR: byte offset stored as 21-bit signed, split immlo/immhi.
                assert!(
                    (-(1 << 20)..(1 << 20)).contains(&delta),
                    "ADR fixup out of range: delta {delta} does not fit signed 21-bit"
                );
                let imm21 = delta as u32;
                let immlo = imm21 & 0x3;
                let immhi = (imm21 >> 2) & 0x7_FFFF;
                0x1000_0000 | (immlo << 29) | (immhi << 5) | rd
            }
            AArch64FixupKind::B => {
                // B: instruction-aligned (÷4), 26-bit signed.
                assert!(
                    delta % 4 == 0 && (-(1 << 27)..(1 << 27)).contains(&delta),
                    "B fixup out of range: delta {delta} does not fit signed 26-bit word offset"
                );
                let imm26 = ((delta / 4) as u32) & 0x3FF_FFFF;
                0x1400_0000 | imm26
            }
            AArch64FixupKind::Bl => {
                assert!(
                    delta % 4 == 0 && (-(1 << 27)..(1 << 27)).contains(&delta),
                    "BL fixup out of range: delta {delta} does not fit signed 26-bit word offset"
                );
                let imm26 = ((delta / 4) as u32) & 0x3FF_FFFF;
                0x9400_0000 | imm26
            }
            AArch64FixupKind::BCond { cond } => {
                // B.cond: 19-bit signed offset in bits [23:5], cond in bits [3:0].
                assert!(
                    delta % 4 == 0 && (-(1 << 20)..(1 << 20)).contains(&delta),
                    "B.cond fixup out of range: delta {delta} does not fit signed 19-bit word offset"
                );
                let imm19 = ((delta / 4) as u32) & 0x7_FFFF;
                0x5400_0000 | (imm19 << 5) | (*cond as u32)
            }
            // ADRP/ADD page-relative addressing is resolvable in-buffer for
            // *internal* labels: both the instruction and the target live in
            // this buffer, so the page delta is a pure function of their byte
            // offsets (assuming the buffer is loaded at a page-aligned base,
            // which the JIT/mmap path always satisfies). External symbols stay
            // pending forever and surface as relocations instead, so they never
            // reach `apply`.
            AArch64FixupKind::AdrpPage => {
                // ADRP: signed page delta (target_page - instr_page), 21-bit,
                // split immlo/immhi. Patch the immediate of the already-emitted
                // instruction, preserving the destination register.
                let page_delta = (target as i64 >> 12) - (self.instr_offset as i64 >> 12);
                assert!(
                    (-(1 << 20)..(1 << 20)).contains(&page_delta),
                    "ADRP fixup out of range: page delta {page_delta} does not fit signed 21-bit"
                );
                let old =
                    u32::from_le_bytes(buf[self.instr_offset..self.instr_offset + 4].try_into().unwrap());
                let immlo = (page_delta as u32) & 0x3;
                let immhi = ((page_delta as u32) >> 2) & 0x7_FFFF;
                (old & 0x9F00_001F) | (immlo << 29) | (immhi << 5)
            }
            AArch64FixupKind::AddLo12 => {
                // ADD (immediate): low 12 bits of the target offset.
                let old =
                    u32::from_le_bytes(buf[self.instr_offset..self.instr_offset + 4].try_into().unwrap());
                let imm12 = (target as u32) & 0xFFF;
                (old & !(0xFFF << 10)) | (imm12 << 10)
            }
        };
        buf[self.instr_offset..self.instr_offset + 4].copy_from_slice(&word.to_le_bytes());
    }
}

pub struct AArch64Writer<L = NoLabel> {
    buf: Vec<u8>,
    labels: BTreeMap<L, usize>,
    /// Pending fixups indexed by label: `set_label` pops the list for its
    /// label in O(log n + k) instead of scanning every pending fixup. With
    /// object mode keeping far page fixups pending across a whole binary,
    /// a linear scan is O(n^2) total (~1hr megabinary compiles).
    pending_fixups: BTreeMap<L, Vec<AArch64Fixup<L>>>,
    resolved_fixups: Vec<AArch64Fixup<L>>,
    /// When true, `AdrpPage`/`AddLo12` label references are never resolved
    /// in-buffer — they stay pending and surface from
    /// [`into_parts_with_relocs`](Self::into_parts_with_relocs) as object-file
    /// relocations. This is required when the output will be linked: the
    /// in-buffer resolution bakes page deltas computed from base-0 buffer
    /// offsets, but a linked section may start at a non-page-aligned vaddr,
    /// which skews every ADRP page and ADD lo12 by the misalignment. A pure
    /// byte-delta fixup (ADR/B/BL/B.cond) is base-independent and always
    /// resolves in-buffer. Default false (JIT/mmap path: buffer base is
    /// page-aligned, so in-buffer resolution is exact).
    object_mode: bool,
}

impl<L> AArch64Writer<L> {
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            labels: BTreeMap::new(),
            pending_fixups: BTreeMap::new(),
            resolved_fixups: Vec::new(),
            object_mode: false,
        }
    }

    /// Enable or disable object-file mode. In object-file mode, ADRP/ADD
    /// label references (internal labels included) are surfaced as
    /// relocations so the linker resolves them against the final linked
    /// vaddr; see the `object_mode` field docs. Call before emitting any
    /// label reference.
    pub fn set_object_mode(&mut self, on: bool) {
        self.object_mode = on;
    }

    /// Return the assembled bytes, discarding any recorded label offsets.
    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    /// Return the assembled bytes and the recorded label→offset map.
    pub fn into_parts(self) -> (Vec<u8>, BTreeMap<L, usize>) {
        (self.buf, self.labels)
    }

    /// Like [`into_parts`](Self::into_parts), but additionally returns the
    /// fixups that were never resolved internally (their label was never passed
    /// to [`set_label`](crate::out::Writer::set_label)). These are external
    /// references that must become undefined-symbol relocations in the output
    /// object file. Their instructions are left with a zero immediate.
    pub fn into_parts_with_relocs(
        self,
    ) -> (Vec<u8>, BTreeMap<L, usize>, Vec<UnresolvedReloc<L>>) {
        let relocs = self
            .pending_fixups
            .into_iter()
            .flat_map(|(_, fixes)| fixes)
            .map(|f| UnresolvedReloc {
                byte_offset: f.instr_offset,
                kind: f.kind.reloc_kind(),
                label: f.label,
                addend: 0,
            })
            .collect();
        (self.buf, self.labels, relocs)
    }

    /// Current byte offset (number of bytes assembled so far).
    pub fn offset(&self) -> usize {
        self.buf.len()
    }

    #[cfg(feature = "rewindable-writer")]
    fn hash_blob(bytes: &[u8]) -> portal_solutions_asm_writer::CodeHash {
        let mut hasher = Sha3_256::new();
        hasher.update(b"portal-solutions-asm-writer/aarch64/v1");
        hasher.update(bytes);
        portal_solutions_asm_writer::CodeHash(hasher.finalize().into())
    }

    #[inline(always)]
    fn emit(&mut self, word: u32) {
        self.buf.extend_from_slice(&word.to_le_bytes());
    }

    /// Emit `scratch := rn + disp` for a signed displacement that fits in an
    /// ADD/SUB `#imm12` (0..4095 absolute). Used when LDUR/STUR's ±256 range
    /// cannot encode a frame-local slot.
    fn emit_base_plus_disp(&mut self, scratch: u32, rn: u32, disp: i32) {
        let abs = disp.unsigned_abs();
        debug_assert!(abs <= 4095, "frame disp {disp} exceeds imm12; widen materialization");
        if disp >= 0 {
            // ADD scratch, rn, #abs
            self.emit(0x9100_0000 | ((abs & 0xFFF) << 10) | (rn << 5) | scratch);
        } else {
            // SUB scratch, rn, #abs
            self.emit(0xD100_0000 | ((abs & 0xFFF) << 10) | (rn << 5) | scratch);
        }
    }
}

impl<L> Default for AArch64Writer<L> {
    fn default() -> Self {
        Self::new()
    }
}

// ── WriterCore implementation ────────────────────────────────────────────────

impl<L, Context> crate::out::WriterCore<Context> for AArch64Writer<L> {
    type Error = core::convert::Infallible;

    fn brk(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, imm: u16) -> Result<(), Self::Error> {
        // BRK #imm16 = 0xD4200000 | (imm16 << 5)
        self.emit(0xD420_0000 | ((imm as u32) << 5));
        Ok(())
    }

    fn ret(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch) -> Result<(), Self::Error> {
        // RET X30 = 0xD65F03C0
        self.emit(0xD65F_03C0);
        Ok(())
    }

    fn mov(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let (rd, size) = to_reg_size(dest);
        if size == MemorySize::_64 || size == MemorySize::_32 {
            if let Some(v) = lit_value(src) {
                // MOVZ Xd/Wd, #imm16 (zero the rest)
                let sf = if size == MemorySize::_64 { 0x8000_0000u32 } else { 0 };
                self.emit(sf | 0x5280_0000 | (((v & 0xFFFF) as u32) << 5) | rd);
            } else {
                let rm = to_reg(src);
                if size == MemorySize::_64 {
                    if rd == 31 || rm == 31 {
                        // MOV SP, Xn (or Xn, SP) = ADD Xd, Xn, #0 (ORR can't address SP)
                        self.emit(0x9100_0000 | (rm << 5) | rd);
                    } else {
                        // MOV Xd, Xn = ORR Xd, XZR, Xn
                        self.emit(0xAA00_03E0 | (rm << 16) | rd);
                    }
                } else {
                    // MOV Wd, Wn = ORR Wd, WZR, Wn
                    self.emit(0x2A00_03E0 | (rm << 16) | rd);
                }
            }
        } else {
            // Fallback: 64-bit move
            let rm = to_reg(src);
            self.emit(0xAA00_03E0 | (rm << 16) | rd);
        }
        Ok(())
    }

    fn mov_imm(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), val: u64) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        // MOVZ Xd, #(val[15:0])
        self.emit(0xD280_0000 | (((val & 0xFFFF) as u32) << 5) | rd);
        if val > 0xFFFF {
            // MOVK Xd, #(val[31:16]), LSL #16
            self.emit(0xF2A0_0000 | ((((val >> 16) & 0xFFFF) as u32) << 5) | rd);
        }
        if val > 0xFFFF_FFFF {
            // MOVK Xd, #(val[47:32]), LSL #32
            self.emit(0xF2C0_0000 | ((((val >> 32) & 0xFFFF) as u32) << 5) | rd);
        }
        if val > 0xFFFF_FFFF_FFFF {
            // MOVK Xd, #(val[63:48]), LSL #48
            self.emit(0xF2E0_0000 | ((((val >> 48) & 0xFFFF) as u32) << 5) | rd);
        }
        Ok(())
    }

    fn add(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        if let Some(v) = lit_value(b) {
            // ADD Xd, Xn, #imm12
            self.emit(0x9100_0000 | ((v as u32 & 0xFFF) << 10) | (rn << 5) | rd);
        } else {
            let rm = to_reg(b);
            // ADD Xd, Xn, Xm
            self.emit(0x8B00_0000 | (rm << 16) | (rn << 5) | rd);
        }
        Ok(())
    }

    fn add_uxtw(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        let rm = to_reg(b);
        // ADD Xd, Xn, Wm, UXTW  (shift=0, option=UXTW=010)
        // Encoding: sf=1 op=0 S=0 opt=01 Rm option=010 imm3=000 Rn Rd
        // = 0x8B20_0000 | (rm << 16) | (UXTW=0x4000) | (rn << 5) | rd
        self.emit(0x8B20_4000 | (rm << 16) | (rn << 5) | rd);
        Ok(())
    }

    fn sub(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        if let Some(v) = lit_value(b) {
            // SUB Xd, Xn, #imm12
            self.emit(0xD100_0000 | ((v as u32 & 0xFFF) << 10) | (rn << 5) | rd);
        } else {
            let rm = to_reg(b);
            // SUB Xd, Xn, Xm
            self.emit(0xCB00_0000 | (rm << 16) | (rn << 5) | rd);
        }
        Ok(())
    }

    fn and(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        let rm = to_reg(b);
        // AND Xd, Xn, Xm (shifted register, LSL #0)
        self.emit(0x8A00_0000 | (rm << 16) | (rn << 5) | rd);
        Ok(())
    }

    fn orr(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        let rm = to_reg(b);
        // ORR Xd, Xn, Xm
        self.emit(0xAA00_0000 | (rm << 16) | (rn << 5) | rd);
        Ok(())
    }

    fn eor(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        let rm = to_reg(b);
        // EOR Xd, Xn, Xm
        self.emit(0xCA00_0000 | (rm << 16) | (rn << 5) | rd);
        Ok(())
    }

    fn lsl(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        if let Some(v) = lit_value(b) {
            // LSL Xd, Xn, #shift = UBFM Xd, Xn, #(-shift MOD 64), #(63-shift)
            let shift = (v & 0x3F) as u32;
            let immr = (64 - shift) & 0x3F;
            let imms = 63 - shift;
            self.emit(0xD340_0000 | (immr << 16) | (imms << 10) | (rn << 5) | rd);
        } else {
            let rm = to_reg(b);
            // LSLV Xd, Xn, Xm
            self.emit(0x9AC0_2000 | (rm << 16) | (rn << 5) | rd);
        }
        Ok(())
    }

    fn lsr(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        if let Some(v) = lit_value(b) {
            // LSR Xd, Xn, #shift = UBFM Xd, Xn, #shift, #63
            let shift = (v & 0x3F) as u32;
            self.emit(0xD340_0000 | (shift << 16) | (0x3F << 10) | (rn << 5) | rd);
        } else {
            let rm = to_reg(b);
            // LSRV Xd, Xn, Xm
            self.emit(0x9AC0_2400 | (rm << 16) | (rn << 5) | rd);
        }
        Ok(())
    }

    fn asr(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        if let Some(v) = lit_value(b) {
            // ASR Xd, Xn, #shift = SBFM Xd, Xn, #shift, #63
            let shift = (v & 0x3F) as u32;
            self.emit(0x9340_0000 | (shift << 16) | (0x3F << 10) | (rn << 5) | rd);
        } else {
            let rm = to_reg(b);
            // ASRV Xd, Xn, Xm
            self.emit(0x9AC0_2800 | (rm << 16) | (rn << 5) | rd);
        }
        Ok(())
    }

    fn mvn(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rm = to_reg(src);
        // MVN Xd, Xm = ORN Xd, XZR, Xm
        self.emit(0xAA20_03E0 | (rm << 16) | rd);
        Ok(())
    }

    fn clz(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let (rn, size) = to_reg_size(src);
        // CLZ Wd, Wn (32-bit) / CLZ Xd, Xn (64-bit)
        let instr = if matches!(size, MemorySize::_32) {
            0x5AC0_1000
        } else {
            0xDAC0_1000
        };
        self.emit(instr | (rn << 5) | rd);
        Ok(())
    }

    fn rbit(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let (rn, size) = to_reg_size(src);
        // RBIT Wd, Wn (32-bit) / RBIT Xd, Xn (64-bit)
        let instr = if matches!(size, MemorySize::_32) {
            0x5AC0_0000
        } else {
            0xDAC0_0000
        };
        self.emit(instr | (rn << 5) | rd);
        Ok(())
    }

    fn mul(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        let rm = to_reg(b);
        // MUL Xd, Xn, Xm = MADD Xd, Xn, Xm, XZR
        self.emit(0x9B00_7C00 | (rm << 16) | (rn << 5) | rd);
        Ok(())
    }

    fn udiv(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        let rm = to_reg(b);
        // UDIV Xd, Xn, Xm
        self.emit(0x9AC0_0800 | (rm << 16) | (rn << 5) | rd);
        Ok(())
    }

    fn sdiv(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(a);
        let rm = to_reg(b);
        // SDIV Xd, Xn, Xm
        self.emit(0x9AC0_0C00 | (rm << 16) | (rn << 5) | rd);
        Ok(())
    }

    fn cmp(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rn = to_reg(a);
        if let Some(v) = lit_value(b) {
            // CMP Xn, #imm12 = SUBS XZR, Xn, #imm
            self.emit(0xF100_001F | ((v as u32 & 0xFFF) << 10) | (rn << 5));
        } else {
            let rm = to_reg(b);
            // CMP Xn, Xm = SUBS XZR, Xn, Xm
            self.emit(0xEB00_001F | (rm << 16) | (rn << 5));
        }
        Ok(())
    }

    fn csel(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, cond: crate::ConditionCode, dest: &(dyn MemArg + '_), true_val: &(dyn MemArg + '_), false_val: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(true_val);
        let rm = to_reg(false_val);
        // CSEL Xd, Xn, Xm, cond
        self.emit(0x9A80_0000 | (rm << 16) | ((cond as u32) << 12) | (rn << 5) | rd);
        Ok(())
    }

    fn sxt(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let (rn, size) = to_reg_size(src);
        let instr = match size {
            MemorySize::_8  => 0x9340_1C00 | (rn << 5) | rd, // SXTB Xd, Wn
            MemorySize::_16 => 0x9340_3C00 | (rn << 5) | rd, // SXTH Xd, Wn
            _               => 0x9340_7C00 | (rn << 5) | rd, // SXTW Xd, Wn
        };
        self.emit(instr);
        Ok(())
    }

    fn uxt(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let (rn, size) = to_reg_size(src);
        let instr = match size {
            MemorySize::_8  => 0x5300_1C00 | (rn << 5) | rd, // UXTB Wd, Wn
            MemorySize::_16 => 0x5300_3C00 | (rn << 5) | rd, // UXTH Wd, Wn
            _               => 0x2A00_03E0 | (rn << 16) | rd, // MOV Wd, Wn (ORR Wd, WZR, Wn) — zero-extends to Xd
        };
        self.emit(instr);
        Ok(())
    }

    fn ldr(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), mem: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let (rt, size) = to_reg_size(dest);
        let (rn, disp, mode) = mem_base_disp(mem);
        let instr = match mode {
            AddressingMode::Offset => {
                let simm9 = (disp as u32) & 0x1FF;
                if disp >= 0 {
                    // Unsigned scaled offset: LDR Xt, [Xn, #pimm]
                    match size {
                        MemorySize::_64 => 0xF940_0000 | (((disp / 8) as u32 & 0xFFF) << 10) | (rn << 5) | rt,
                        MemorySize::_32 => 0xB940_0000 | (((disp / 4) as u32 & 0xFFF) << 10) | (rn << 5) | rt,
                        MemorySize::_16 => 0x7940_0000 | (((disp / 2) as u32 & 0xFFF) << 10) | (rn << 5) | rt,
                        _               => 0x3940_0000 | ((disp as u32 & 0xFFF) << 10) | (rn << 5) | rt,
                    }
                } else if disp >= -256 {
                    // Signed unscaled offset: LDUR Xt, [Xn, #simm9] (−256..−1)
                    match size {
                        MemorySize::_64 => 0xF840_0000 | (simm9 << 12) | (rn << 5) | rt,
                        MemorySize::_32 => 0xB840_0000 | (simm9 << 12) | (rn << 5) | rt,
                        MemorySize::_16 => 0x7840_0000 | (simm9 << 12) | (rn << 5) | rt,
                        _               => 0x3840_0000 | (simm9 << 12) | (rn << 5) | rt,
                    }
                } else {
                    // disp < -256: LDUR's 9-bit signed offset cannot encode it
                    // (masking would wrap to a positive displacement — the bug that
                    // broke speet thin-runtime locals ≥ 32). Materialize `rn+disp`
                    // in an IP scratch, then LDR from [scratch, #0].
                    let scratch = addr_scratch(&[rt, rn]);
                    self.emit_base_plus_disp(scratch, rn, disp);
                    match size {
                        MemorySize::_64 => 0xF940_0000 | (scratch << 5) | rt,
                        MemorySize::_32 => 0xB940_0000 | (scratch << 5) | rt,
                        MemorySize::_16 => 0x7940_0000 | (scratch << 5) | rt,
                        _               => 0x3940_0000 | (scratch << 5) | rt,
                    }
                }
            }
            AddressingMode::PreIndex => {
                let simm9 = (disp as u32) & 0x1FF;
                match size {
                    MemorySize::_64 => 0xF840_0C00 | (simm9 << 12) | (rn << 5) | rt,
                    MemorySize::_32 => 0xB840_0C00 | (simm9 << 12) | (rn << 5) | rt,
                    MemorySize::_16 => 0x7840_0C00 | (simm9 << 12) | (rn << 5) | rt,
                    _               => 0x3840_0C00 | (simm9 << 12) | (rn << 5) | rt,
                }
            }
            AddressingMode::PostIndex => {
                let simm9 = (disp as u32) & 0x1FF;
                match size {
                    MemorySize::_64 => 0xF840_0400 | (simm9 << 12) | (rn << 5) | rt,
                    MemorySize::_32 => 0xB840_0400 | (simm9 << 12) | (rn << 5) | rt,
                    MemorySize::_16 => 0x7840_0400 | (simm9 << 12) | (rn << 5) | rt,
                    _               => 0x3840_0400 | (simm9 << 12) | (rn << 5) | rt,
                }
            }
        };
        self.emit(instr);
        Ok(())
    }

    fn str(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, src: &(dyn MemArg + '_), mem: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let (rt, size) = to_reg_size(src);
        let (rn, disp, mode) = mem_base_disp(mem);
        let instr = match mode {
            AddressingMode::Offset => {
                let simm9 = (disp as u32) & 0x1FF;
                if disp >= 0 {
                    match size {
                        MemorySize::_64 => 0xF900_0000 | (((disp / 8) as u32 & 0xFFF) << 10) | (rn << 5) | rt,
                        MemorySize::_32 => 0xB900_0000 | (((disp / 4) as u32 & 0xFFF) << 10) | (rn << 5) | rt,
                        MemorySize::_16 => 0x7900_0000 | (((disp / 2) as u32 & 0xFFF) << 10) | (rn << 5) | rt,
                        _               => 0x3900_0000 | ((disp as u32 & 0xFFF) << 10) | (rn << 5) | rt,
                    }
                } else if disp >= -256 {
                    // Signed unscaled offset: STUR Xt, [Xn, #simm9] (−256..−1)
                    match size {
                        MemorySize::_64 => 0xF800_0000 | (simm9 << 12) | (rn << 5) | rt,
                        MemorySize::_32 => 0xB800_0000 | (simm9 << 12) | (rn << 5) | rt,
                        MemorySize::_16 => 0x7800_0000 | (simm9 << 12) | (rn << 5) | rt,
                        _               => 0x3800_0000 | (simm9 << 12) | (rn << 5) | rt,
                    }
                } else {
                    // disp < -256: see matching note on `ldr` — do not mask into simm9.
                    let scratch = addr_scratch(&[rt, rn]);
                    self.emit_base_plus_disp(scratch, rn, disp);
                    match size {
                        MemorySize::_64 => 0xF900_0000 | (scratch << 5) | rt,
                        MemorySize::_32 => 0xB900_0000 | (scratch << 5) | rt,
                        MemorySize::_16 => 0x7900_0000 | (scratch << 5) | rt,
                        _               => 0x3900_0000 | (scratch << 5) | rt,
                    }
                }
            }
            AddressingMode::PreIndex => {
                let simm9 = (disp as u32) & 0x1FF;
                match size {
                    MemorySize::_64 => 0xF800_0C00 | (simm9 << 12) | (rn << 5) | rt,
                    MemorySize::_32 => 0xB800_0C00 | (simm9 << 12) | (rn << 5) | rt,
                    MemorySize::_16 => 0x7800_0C00 | (simm9 << 12) | (rn << 5) | rt,
                    _               => 0x3800_0C00 | (simm9 << 12) | (rn << 5) | rt,
                }
            }
            AddressingMode::PostIndex => {
                let simm9 = (disp as u32) & 0x1FF;
                match size {
                    MemorySize::_64 => 0xF800_0400 | (simm9 << 12) | (rn << 5) | rt,
                    MemorySize::_32 => 0xB800_0400 | (simm9 << 12) | (rn << 5) | rt,
                    MemorySize::_16 => 0x7800_0400 | (simm9 << 12) | (rn << 5) | rt,
                    _               => 0x3800_0400 | (simm9 << 12) | (rn << 5) | rt,
                }
            }
        };
        self.emit(instr);
        Ok(())
    }

    fn ldp(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest1: &(dyn MemArg + '_), dest2: &(dyn MemArg + '_), mem: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rt1 = to_reg(dest1);
        let rt2 = to_reg(dest2);
        let (rn, disp, mode) = mem_base_disp(mem);
        let simm7 = ((disp / 8) as u32) & 0x7F;
        let base_opc = match mode {
            AddressingMode::Offset    => 0xA940_0000u32,
            AddressingMode::PreIndex  => 0xA9C0_0000u32,
            AddressingMode::PostIndex => 0xA8C0_0000u32,
        };
        self.emit(base_opc | (simm7 << 15) | (rt2 << 10) | (rn << 5) | rt1);
        Ok(())
    }

    fn stp(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, src1: &(dyn MemArg + '_), src2: &(dyn MemArg + '_), mem: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rt1 = to_reg(src1);
        let rt2 = to_reg(src2);
        let (rn, disp, mode) = mem_base_disp(mem);
        let simm7 = ((disp / 8) as u32) & 0x7F;
        let base_opc = match mode {
            AddressingMode::Offset    => 0xA900_0000u32,
            AddressingMode::PreIndex  => 0xA9A0_0000u32,
            AddressingMode::PostIndex => 0xA880_0000u32,
        };
        self.emit(base_opc | (simm7 << 15) | (rt2 << 10) | (rn << 5) | rt1);
        Ok(())
    }

    fn bl(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, target: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        if let Some(v) = lit_value(target) {
            // BL #imm26 (PC-relative, in units of 4 bytes)
            self.emit(0x9400_0000 | ((v as u32 >> 2) & 0x3FF_FFFF));
        } else {
            let rn = to_reg(target);
            // BLR Xn
            self.emit(0xD63F_0000 | (rn << 5));
        }
        Ok(())
    }

    fn br(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, target: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rn = to_reg(target);
        // BR Xn
        self.emit(0xD61F_0000 | (rn << 5));
        Ok(())
    }

    fn b(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, target: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        if let Some(v) = lit_value(target) {
            // B #imm26
            self.emit(0x1400_0000 | ((v as u32 >> 2) & 0x3FF_FFFF));
        } else {
            let rn = to_reg(target);
            // BR Xn (fallback)
            self.emit(0xD61F_0000 | (rn << 5));
        }
        Ok(())
    }

    fn bcond(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, cond: crate::ConditionCode, target: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let imm19 = if let Some(v) = lit_value(target) {
            ((v as i64 >> 2) as u32) & 0x7_FFFF
        } else {
            0
        };
        // B.cond #imm19
        self.emit(0x5400_0000 | (imm19 << 5) | (cond as u32));
        Ok(())
    }

    fn adr(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let imm21 = if let Some(v) = lit_value(src) { v as u32 } else { 0 };
        // ADR Xd, #imm21 (PC-relative)
        let immlo = imm21 & 0x3;
        let immhi = (imm21 >> 2) & 0x7_FFFF;
        self.emit(0x1000_0000 | (immlo << 29) | (immhi << 5) | rd);
        Ok(())
    }

    fn mrs_nzcv(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        // MRS Xd, NZCV = 0xD53B4200 | Rd
        self.emit(0xD53B_4200 | rd);
        Ok(())
    }

    fn msr_nzcv(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let rn = to_reg(src);
        // MSR NZCV, Xn = 0xD51B4200 | Rn
        self.emit(0xD51B_4200 | rn);
        Ok(())
    }

    // ── Floating-point (D registers, double-precision) ───────────────────────

    fn fadd(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let fd = to_reg(dest);
        let fn_ = to_reg(a);
        let fm = to_reg(b);
        // FADD Dd, Dn, Dm
        self.emit(0x1E60_2800 | (fm << 16) | (fn_ << 5) | fd);
        Ok(())
    }

    fn fsub(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let fd = to_reg(dest);
        let fn_ = to_reg(a);
        let fm = to_reg(b);
        // FSUB Dd, Dn, Dm
        self.emit(0x1E60_3800 | (fm << 16) | (fn_ << 5) | fd);
        Ok(())
    }

    fn fmul(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let fd = to_reg(dest);
        let fn_ = to_reg(a);
        let fm = to_reg(b);
        // FMUL Dd, Dn, Dm
        self.emit(0x1E60_0800 | (fm << 16) | (fn_ << 5) | fd);
        Ok(())
    }

    fn fdiv(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let fd = to_reg(dest);
        let fn_ = to_reg(a);
        let fm = to_reg(b);
        // FDIV Dd, Dn, Dm
        self.emit(0x1E60_1800 | (fm << 16) | (fn_ << 5) | fd);
        Ok(())
    }

    fn fmov(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        let fd = to_reg(dest);
        let fn_ = to_reg(src);
        // FMOV Dd, Dn
        self.emit(0x1E60_4000 | (fn_ << 5) | fd);
        Ok(())
    }

    fn fadd_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E20_2800 | (to_reg(b) << 16) | (to_reg(a) << 5) | to_reg(dest));
        Ok(())
    }

    fn fsub_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E20_3800 | (to_reg(b) << 16) | (to_reg(a) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmul_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E20_0800 | (to_reg(b) << 16) | (to_reg(a) << 5) | to_reg(dest));
        Ok(())
    }

    fn fdiv_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E20_1800 | (to_reg(b) << 16) | (to_reg(a) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmax(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E60_4800 | (to_reg(b) << 16) | (to_reg(a) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmin(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E60_5800 | (to_reg(b) << 16) | (to_reg(a) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmax_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E20_4800 | (to_reg(b) << 16) | (to_reg(a) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmin_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E20_5800 | (to_reg(b) << 16) | (to_reg(a) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmov_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E20_4000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmov_gp_to_d(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E67_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmov_d_to_gp(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E66_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmov_gp_to_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E27_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fmov_s_to_gp(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E26_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fsqrt(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E61_C000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fabs(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E60_C000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fneg(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E61_4000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fsqrt_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E21_C000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fabs_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E20_C000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fneg_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E21_4000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn scvtf_d_x(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E62_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn scvtf_d_w(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E62_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn scvtf_s_x(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E22_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn scvtf_s_w(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E22_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn ucvtf_d_x(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E63_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn ucvtf_d_w(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E63_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn ucvtf_s_x(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E23_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn ucvtf_s_w(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E23_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvtzs_x_d(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E78_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvtzs_w_d(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E78_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvtzs_x_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E38_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvtzs_w_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E38_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvtzu_x_d(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E79_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvtzu_w_d(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E79_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvtzu_x_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x9E39_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvtzu_w_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E39_0000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvt_s_d(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E62_4000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcvt_d_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, dest: &(dyn MemArg + '_), src: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E22_C000 | (to_reg(src) << 5) | to_reg(dest));
        Ok(())
    }

    fn fcmp(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E60_2000 | (to_reg(b) << 16) | (to_reg(a) << 5));
        Ok(())
    }

    fn fcmp_s(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, a: &(dyn MemArg + '_), b: &(dyn MemArg + '_)) -> Result<(), Self::Error> {
        self.emit(0x1E20_2000 | (to_reg(b) << 16) | (to_reg(a) << 5));
        Ok(())
    }

    fn current_offset(&self) -> Option<usize> {
        Some(self.buf.len())
    }

    fn align_to(&mut self, _ctx: &mut Context, _cfg: crate::AArch64Arch, alignment: usize) -> Result<(), Self::Error> {
        // AArch64 instructions are fixed 4-byte; alignment must be a multiple of 4.
        // NOP = 0xD503201F
        while self.buf.len() % alignment != 0 {
            self.emit(0xD503_201F);
        }
        Ok(())
    }
}

// ── Writer implementation ────────────────────────────────────────────────────

impl<L: Clone + Ord, Context> crate::out::Writer<L, Context> for AArch64Writer<L> {
    fn set_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        s: L,
    ) -> Result<(), Self::Error> {
        let target = self.buf.len();
        if let Some(fixes) = self.pending_fixups.remove(&s) {
            // In object mode, ADRP/ADD page fixups stay pending (surfaced as
            // relocations); only pure byte-delta fixups resolve in-buffer.
            for fix in fixes {
                let defer = self.object_mode
                    && matches!(
                        fix.kind,
                        AArch64FixupKind::AdrpPage | AArch64FixupKind::AddLo12
                    );
                if defer {
                    self.pending_fixups
                        .entry(fix.label.clone())
                        .or_default()
                        .push(fix);
                } else {
                    fix.apply(&mut self.buf, target);
                    self.resolved_fixups.push(fix);
                }
            }
        }
        self.labels.insert(s, target);
        Ok(())
    }

    fn adr_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        dest: &(dyn crate::out::MemArg + '_),
        label: L,
    ) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let instr_offset = self.buf.len();
        if let Some(&target) = self.labels.get(&label) {
            let fix = AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::Adr { rd } };
            // Reserve the instruction slot before applying its PC-relative
            // displacement, then retain the recipe for blob rebasing.
            self.emit(0x1000_0000 | rd);
            fix.apply(&mut self.buf, target);
            self.resolved_fixups.push(fix);
        } else {
            // Placeholder ADR Xd, #0 — patched when label is defined.
            self.emit(0x1000_0000 | rd);
            self.pending_fixups
                .entry(label.clone())
                .or_default()
                .push(AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::Adr { rd } });
        }
        Ok(())
    }

    fn adrp_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        dest: &(dyn crate::out::MemArg + '_),
        label: L,
    ) -> Result<(), Self::Error> {
        // External symbols stay pending forever (they are never `set_label`d)
        // and surface as relocations; internal labels are resolved in-buffer
        // (page delta between two in-buffer offsets, valid under the
        // page-aligned load base the JIT path guarantees).
        let rd = to_reg(dest);
        let instr_offset = self.buf.len();
        // Object mode: leave ADRP pending even for known labels — the linker
        // must resolve it against the final (possibly non-page-aligned) vaddr.
        if !self.object_mode {
            if let Some(&target) = self.labels.get(&label) {
                let fix = AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::AdrpPage };
                self.emit(0x9000_0000 | rd); // ADRP Xd, #0 — patched below
                fix.apply(&mut self.buf, target);
                self.resolved_fixups.push(fix);
                return Ok(());
            }
        }
        self.emit(0x9000_0000 | rd); // ADRP Xd, #0
        self.pending_fixups
            .entry(label.clone())
            .or_default()
            .push(AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::AdrpPage });
        Ok(())
    }

    fn add_lo12_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        dest: &(dyn crate::out::MemArg + '_),
        src: &(dyn crate::out::MemArg + '_),
        label: L,
    ) -> Result<(), Self::Error> {
        let rd = to_reg(dest);
        let rn = to_reg(src);
        let instr_offset = self.buf.len();
        // Object mode: leave ADD pending even for known labels (see adrp_label).
        if !self.object_mode {
            if let Some(&target) = self.labels.get(&label) {
                let fix = AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::AddLo12 };
                self.emit(0x9100_0000 | (rn << 5) | rd); // ADD Xd, Xn, #0 — patched below
                fix.apply(&mut self.buf, target);
                self.resolved_fixups.push(fix);
                return Ok(());
            }
        }
        self.emit(0x9100_0000 | (rn << 5) | rd); // ADD Xd, Xn, #0
        self.pending_fixups
            .entry(label.clone())
            .or_default()
            .push(AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::AddLo12 });
        Ok(())
    }

    fn b_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        label: L,
    ) -> Result<(), Self::Error> {
        let instr_offset = self.buf.len();
        if let Some(&target) = self.labels.get(&label) {
            let fix = AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::B };
            self.emit(0x1400_0000);
            fix.apply(&mut self.buf, target);
            self.resolved_fixups.push(fix);
        } else {
            self.emit(0x1400_0000); // B #0 placeholder
            self.pending_fixups
            .entry(label.clone())
            .or_default()
            .push(AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::B });
        }
        Ok(())
    }

    fn bcond_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        cond: crate::ConditionCode,
        label: L,
    ) -> Result<(), Self::Error> {
        let instr_offset = self.buf.len();
        if let Some(&target) = self.labels.get(&label) {
            let fix = AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::BCond { cond } };
            self.emit(0x5400_0000 | (cond as u32));
            fix.apply(&mut self.buf, target);
            self.resolved_fixups.push(fix);
        } else {
            self.emit(0x5400_0000 | (cond as u32)); // B.cond #0 placeholder
            self.pending_fixups
                .entry(label.clone())
                .or_default()
                .push(AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::BCond { cond } });
        }
        Ok(())
    }

    fn bl_label(
        &mut self,
        _ctx: &mut Context,
        _cfg: crate::AArch64Arch,
        label: L,
    ) -> Result<(), Self::Error> {
        let instr_offset = self.buf.len();
        if let Some(&target) = self.labels.get(&label) {
            let fix = AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::Bl };
            self.emit(0x9400_0000);
            fix.apply(&mut self.buf, target);
            self.resolved_fixups.push(fix);
        } else {
            self.emit(0x9400_0000); // BL #0 placeholder
            self.pending_fixups
            .entry(label.clone())
            .or_default()
            .push(AArch64Fixup { instr_offset, label, kind: AArch64FixupKind::Bl });
        }
        Ok(())
    }
}

#[cfg(feature = "rewindable-writer")]
impl<L: Clone + Ord + PartialEq> portal_solutions_asm_writer::RewindableCodeWriter<L>
    for AArch64Writer<L>
{
    type Blob = AArch64Blob<L>;
    type Error = core::fmt::Error;

    fn drain_after(&mut self, anchor: &L) -> Result<Self::Blob, Self::Error> {
        let anchor_offset = *self.labels.get(anchor).ok_or(core::fmt::Error)?;
        if anchor_offset > self.buf.len() || anchor_offset % 4 != 0 {
            return Err(core::fmt::Error);
        }
        let mut labels = BTreeMap::new();
        for (label, &offset) in &self.labels {
            if offset > anchor_offset {
                labels.insert(label.clone(), offset - anchor_offset);
            }
        }
        let mut pending_fixups = Vec::new();
        for fixes in self.pending_fixups.values() {
            for fixup in fixes {
                if fixup.instr_offset >= anchor_offset {
                    pending_fixups.push(AArch64Fixup {
                        instr_offset: fixup.instr_offset - anchor_offset,
                        label: fixup.label.clone(),
                        kind: fixup.kind.clone(),
                    });
                } else if fixup.instr_offset + 4 > anchor_offset {
                    return Err(core::fmt::Error);
                }
            }
        }
        let mut resolved_fixups = Vec::new();
        for fixup in &self.resolved_fixups {
            if fixup.instr_offset >= anchor_offset {
                resolved_fixups.push(AArch64Fixup {
                    instr_offset: fixup.instr_offset - anchor_offset,
                    label: fixup.label.clone(),
                    kind: fixup.kind.clone(),
                });
            } else if fixup.instr_offset + 4 > anchor_offset {
                return Err(core::fmt::Error);
            }
        }
        let bytes = self.buf[anchor_offset..].to_vec();
        let hash = Self::hash_blob(&bytes);
        self.buf.truncate(anchor_offset);
        self.labels.retain(|_, offset| *offset <= anchor_offset);
        self.pending_fixups.retain(|_, fixes| {
            fixes.retain(|fixup| fixup.instr_offset < anchor_offset);
            !fixes.is_empty()
        });
        self.resolved_fixups.retain(|fixup| fixup.instr_offset < anchor_offset);
        Ok(AArch64Blob { bytes, labels, pending_fixups, resolved_fixups, hash })
    }

    fn rewind_after(&mut self, anchor: &L) -> Result<(), Self::Error> {
        drop(self.drain_after(anchor)?);
        Ok(())
    }

    fn append_blob(&mut self, blob: Self::Blob) -> Result<(), Self::Error> {
        let base = self.buf.len();
        if base % 4 != 0 {
            return Err(core::fmt::Error);
        }
        for label in blob.labels.keys() {
            if self.labels.contains_key(label) {
                return Err(core::fmt::Error);
            }
        }
        for fixup in blob.pending_fixups.iter().chain(blob.resolved_fixups.iter()) {
            if fixup.instr_offset + 4 > blob.bytes.len() || fixup.instr_offset % 4 != 0 {
                return Err(core::fmt::Error);
            }
        }
        for fixup in &blob.resolved_fixups {
            if !self.labels.contains_key(&fixup.label) && !blob.labels.contains_key(&fixup.label) {
                return Err(core::fmt::Error);
            }
        }
        self.buf.extend_from_slice(&blob.bytes);
        for (label, offset) in blob.labels {
            self.labels.insert(label, base + offset);
        }
        for fixup in blob.pending_fixups {
            self.pending_fixups
                .entry(fixup.label.clone())
                .or_default()
                .push(AArch64Fixup {
                    instr_offset: base + fixup.instr_offset,
                    label: fixup.label,
                    kind: fixup.kind,
                });
        }
        for fixup in blob.resolved_fixups {
            let target = *self.labels.get(&fixup.label).ok_or(core::fmt::Error)?;
            let rebased = AArch64Fixup {
                instr_offset: base + fixup.instr_offset,
                label: fixup.label,
                kind: fixup.kind,
            };
            rebased.apply(&mut self.buf, target);
            self.resolved_fixups.push(rebased);
        }
        Ok(())
    }

    fn blob_hash(&self, blob: &Self::Blob) -> portal_solutions_asm_writer::CodeHash {
        blob.hash
    }

    fn blob_len(&self, blob: &Self::Blob) -> usize {
        blob.bytes.len()
    }

    fn blob_eq(&self, left: &Self::Blob, right: &Self::Blob) -> bool {
        left.bytes == right.bytes
            && left.labels == right.labels
            && left.pending_fixups == right.pending_fixups
            && left.resolved_fixups == right.resolved_fixups
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::out::{Writer as _, WriterCore as _};
    #[cfg(feature = "rewindable-writer")]
    use portal_solutions_asm_writer::RewindableCodeWriter as _;

    #[test]
    fn set_label_records_byte_offset() {
        let arch = crate::AArch64Arch::default();
        let mut ctx = ();
        let mut w: AArch64Writer<u32> = AArch64Writer::new();

        // Emit two 4-byte instructions (RET = 0xD65F03C0)
        w.emit(0xD65F_03C0);
        w.emit(0xD65F_03C0);
        assert_eq!(w.offset(), 8);

        // Record label 42 at offset 8
        w.set_label(&mut ctx, arch, 42u32).unwrap();

        // Emit one more instruction
        w.emit(0xD420_0000);

        let (bytes, labels) = w.into_parts();
        assert_eq!(bytes.len(), 12);
        assert_eq!(labels[&42u32], 8);
    }

    #[cfg(feature = "rewindable-writer")]
    #[test]
    #[test]
    fn object_mode_surfaces_internal_adrp_add_as_relocs() {
        use portal_pc_asm_common::types::reg::Reg as TestReg;
        use crate::out::Writer as _;
        let arch = crate::AArch64Arch::default();
        let mut ctx = ();
        let x9 = TestReg(9);

        // Object mode: adrp/add referencing an internal label stay pending
        // (surface as relocs) and the instruction immediates stay zero.
        let mut w: AArch64Writer<u32> = AArch64Writer::new();
        w.set_object_mode(true);
        w.adrp_label(&mut ctx, arch, &x9, 7u32).unwrap();
        w.add_lo12_label(&mut ctx, arch, &x9, &x9, 7u32).unwrap();
        w.set_label(&mut ctx, arch, 7u32).unwrap();
        w.ret(&mut ctx, arch).unwrap();
        let (bytes, _labels, relocs) = w.into_parts_with_relocs();
        assert_eq!(relocs.len(), 2, "internal ADRP/ADD must surface as relocs");
        assert_eq!(relocs[0].kind, crate::out::bin::AsmRelocKind::A64AdrpPage21);
        assert_eq!(relocs[1].kind, crate::out::bin::AsmRelocKind::A64AddAbsLo12);
        // Immediates unpatched (linker owns them).
        assert_eq!(&bytes[0..4], &0x9000_0009u32.to_le_bytes());
        assert_eq!(&bytes[4..8], &0x9100_0129u32.to_le_bytes());

        // JIT mode (default): the same sequence resolves in-buffer.
        let mut w: AArch64Writer<u32> = AArch64Writer::new();
        w.adrp_label(&mut ctx, arch, &x9, 7u32).unwrap();
        w.add_lo12_label(&mut ctx, arch, &x9, &x9, 7u32).unwrap();
        w.set_label(&mut ctx, arch, 7u32).unwrap();
        w.ret(&mut ctx, arch).unwrap();
        let (_bytes, _labels, relocs) = w.into_parts_with_relocs();
        assert!(relocs.is_empty(), "JIT mode must resolve in-buffer");
    }

    #[test]
    fn drain_append_rebases_backward_branch() {
        let arch = crate::AArch64Arch::default();
        let mut ctx = ();
        let mut w: AArch64Writer<u32> = AArch64Writer::new();
        w.set_label(&mut ctx, arch, 1).unwrap();
        w.ret(&mut ctx, arch).unwrap();
        w.set_label(&mut ctx, arch, 2).unwrap();
        w.b_label(&mut ctx, arch, 1).unwrap();
        let blob = w.drain_after(&2).unwrap();
        w.ret(&mut ctx, arch).unwrap();
        w.append_blob(blob).unwrap();
        let bytes = w.into_bytes();
        assert_eq!(bytes.len(), 12);
        assert_eq!(&bytes[8..12], &0x17FF_FFFEu32.to_le_bytes());
    }

    #[cfg(feature = "rewindable-writer")]
    #[test]
    fn drain_append_restores_forward_call_fixup() {
        let arch = crate::AArch64Arch::default();
        let mut ctx = ();
        let mut w: AArch64Writer<u32> = AArch64Writer::new();
        w.set_label(&mut ctx, arch, 1).unwrap();
        w.bl_label(&mut ctx, arch, 2).unwrap();
        let blob = w.drain_after(&1).unwrap();
        w.append_blob(blob).unwrap();
        w.set_label(&mut ctx, arch, 2).unwrap();
        assert_eq!(w.into_bytes(), 0x9400_0001u32.to_le_bytes());
    }

    #[cfg(feature = "rewindable-writer")]
    #[test]
    fn rewind_discards_suffix_and_keeps_anchor() {
        let arch = crate::AArch64Arch::default();
        let mut ctx = ();
        let mut w: AArch64Writer<u32> = AArch64Writer::new();
        w.ret(&mut ctx, arch).unwrap();
        w.set_label(&mut ctx, arch, 1).unwrap();
        w.bl_label(&mut ctx, arch, 2).unwrap();
        w.rewind_after(&1).unwrap();
        assert_eq!(w.offset(), 4);
        assert_eq!(w.labels[&1], 4);
        assert!(w.pending_fixups.is_empty());
    }

    #[test]
    fn fp_emitters_match_clang_encodings() {
        // Ground truth: each instruction assembled with `clang -arch arm64` with
        // the operands listed, little-endian. Register N is `Reg(N)` regardless of
        // register class — the opcode selects Vn/Dn/Sn vs Xn/Wn.
        use crate::out::WriterCore as _;
        let arch = crate::AArch64Arch::default();
        let reg = |n: u8| {
            MemArgKind::NoMem(ArgKind::Reg {
                reg: portal_pc_asm_common::types::reg::Reg(n),
                size: MemorySize::_64,
            })
        };
        let r0 = reg(0);
        let r1 = reg(1);
        let r2 = reg(2);
        macro_rules! one {
            ($m:ident ( $($a:expr),* ) => $word:expr) => {{
                let mut w: AArch64Writer<u32> = AArch64Writer::new();
                let mut ctx = ();
                w.$m(&mut ctx, arch $(, $a)*).unwrap();
                let (bytes, _labels) = w.into_parts();
                assert_eq!(
                    &bytes[0..4],
                    &($word as u32).to_le_bytes(),
                    concat!(stringify!($m), " encoding mismatch")
                );
            }};
        }
        // s0,s1,s2 / d0,d1,d2
        one!(fadd_s(&r0, &r1, &r2) => 0x1e222820);
        one!(fsub_s(&r0, &r1, &r2) => 0x1e223820);
        one!(fmul_s(&r0, &r1, &r2) => 0x1e220820);
        one!(fdiv_s(&r0, &r1, &r2) => 0x1e221820);
        one!(fmax(&r0, &r1, &r2) => 0x1e624820);
        one!(fmin(&r0, &r1, &r2) => 0x1e625820);
        one!(fmax_s(&r0, &r1, &r2) => 0x1e224820);
        one!(fmin_s(&r0, &r1, &r2) => 0x1e225820);
        // moves d0/s0,x1/w1 etc.
        one!(fmov_s(&r0, &r1) => 0x1e204020);
        one!(fmov_gp_to_d(&r0, &r1) => 0x9e670020);
        one!(fmov_d_to_gp(&r0, &r1) => 0x9e660020);
        one!(fmov_gp_to_s(&r0, &r1) => 0x1e270020);
        one!(fmov_s_to_gp(&r0, &r1) => 0x1e260020);
        // unary
        one!(fsqrt(&r0, &r1) => 0x1e61c020);
        one!(fabs(&r0, &r1) => 0x1e60c020);
        one!(fneg(&r0, &r1) => 0x1e614020);
        one!(fsqrt_s(&r0, &r1) => 0x1e21c020);
        one!(fabs_s(&r0, &r1) => 0x1e20c020);
        one!(fneg_s(&r0, &r1) => 0x1e214020);
        // compare (a=d1/s1, b=d2/s2)
        one!(fcmp(&r1, &r2) => 0x1e622020);
        one!(fcmp_s(&r1, &r2) => 0x1e222020);
        // int -> fp
        one!(scvtf_d_x(&r0, &r1) => 0x9e620020);
        one!(scvtf_d_w(&r0, &r1) => 0x1e620020);
        one!(scvtf_s_x(&r0, &r1) => 0x9e220020);
        one!(scvtf_s_w(&r0, &r1) => 0x1e220020);
        one!(ucvtf_d_x(&r0, &r1) => 0x9e630020);
        one!(ucvtf_d_w(&r0, &r1) => 0x1e630020);
        one!(ucvtf_s_x(&r0, &r1) => 0x9e230020);
        one!(ucvtf_s_w(&r0, &r1) => 0x1e230020);
        // fp -> int (truncating)
        one!(fcvtzs_x_d(&r0, &r1) => 0x9e780020);
        one!(fcvtzs_w_d(&r0, &r1) => 0x1e780020);
        one!(fcvtzs_x_s(&r0, &r1) => 0x9e380020);
        one!(fcvtzs_w_s(&r0, &r1) => 0x1e380020);
        one!(fcvtzu_x_d(&r0, &r1) => 0x9e790020);
        one!(fcvtzu_w_d(&r0, &r1) => 0x1e790020);
        one!(fcvtzu_x_s(&r0, &r1) => 0x9e390020);
        one!(fcvtzu_w_s(&r0, &r1) => 0x1e390020);
        // fp <-> fp width
        one!(fcvt_s_d(&r0, &r1) => 0x1e624020);
        one!(fcvt_d_s(&r0, &r1) => 0x1e22c020);
    }

    #[test]
    fn large_negative_offset_does_not_wrap_to_positive() {
        // Local 67 lives at [FP, #-544]. Masking into LDUR's 9-bit field used
        // to encode [FP, #248] instead — corrupting speet's 68-param register
        // file. The fix materializes the address then uses LDR/STR #0.
        let arch = crate::AArch64Arch::default();
        let mut ctx = ();
        let mut w: AArch64Writer<u32> = AArch64Writer::new();
        let x0 = MemArgKind::NoMem(ArgKind::Reg {
            reg: portal_pc_asm_common::types::reg::Reg(0),
            size: MemorySize::_64,
        });
        let fp_m544 = MemArgKind::Mem {
            base: ArgKind::Reg {
                reg: portal_pc_asm_common::types::reg::Reg(29),
                size: MemorySize::_64,
            },
            offset: None,
            disp: -544,
            size: MemorySize::_64,
            reg_class: crate::RegisterClass::Gpr,
            mode: AddressingMode::Offset,
        };
        w.ldr(&mut ctx, arch, &x0, &fp_m544).unwrap();
        w.str(&mut ctx, arch, &x0, &fp_m544).unwrap();
        let bytes = w.into_bytes();
        assert_eq!(bytes.len(), 16); // sub + ldr, sub + str
        // SUB x16, x29, #544
        assert_eq!(&bytes[0..4], &0xD108_83B0u32.to_le_bytes());
        // LDR x0, [x16]
        assert_eq!(&bytes[4..8], &0xF940_0200u32.to_le_bytes());
        assert_eq!(&bytes[8..12], &0xD108_83B0u32.to_le_bytes());
        // STR x0, [x16]
        assert_eq!(&bytes[12..16], &0xF900_0200u32.to_le_bytes());
    }

    #[test]
    fn adrp_add_emit_opcodes_and_relocs() {
        let arch = crate::AArch64Arch::default();
        let mut ctx = ();
        let mut w: AArch64Writer<u32> = AArch64Writer::new();
        let x9 = MemArgKind::NoMem(ArgKind::Reg {
            reg: portal_pc_asm_common::types::reg::Reg(9),
            size: MemorySize::_64,
        });
        w.adrp_label(&mut ctx, arch, &x9, 7u32).unwrap();
        w.add_lo12_label(&mut ctx, arch, &x9, &x9, 7u32).unwrap();
        let (bytes, _labels, relocs) = w.into_parts_with_relocs();
        // ADRP x9, #0 = 0x90000009 ; ADD x9, x9, #0 = 0x91000129 (little-endian).
        assert_eq!(&bytes[0..4], &0x9000_0009u32.to_le_bytes());
        assert_eq!(&bytes[4..8], &0x9100_0129u32.to_le_bytes());
        assert_eq!(relocs.len(), 2);
        assert_eq!(relocs[0].kind, AsmRelocKind::A64AdrpPage21);
        assert_eq!(relocs[1].kind, AsmRelocKind::A64AddAbsLo12);
    }

    #[test]
    fn unresolved_external_call_becomes_reloc() {
        let arch = crate::AArch64Arch::default();
        let mut ctx = ();
        let mut w: AArch64Writer<u32> = AArch64Writer::new();

        w.emit(0xD503_201F);                          // NOP at offset 0
        w.bl_label(&mut ctx, arch, 7u32).unwrap();    // external BL at offset 4
        w.set_label(&mut ctx, arch, 1u32).unwrap();   // define label 1 at offset 8
        w.b_label(&mut ctx, arch, 1u32).unwrap();     // internal B, resolves immediately

        let (bytes, labels, relocs) = w.into_parts_with_relocs();
        assert_eq!(labels[&1u32], 8);
        assert_eq!(relocs.len(), 1);
        let r = &relocs[0];
        assert_eq!(r.label, 7u32);
        assert_eq!(r.kind, AsmRelocKind::A64Call26);
        assert_eq!(r.byte_offset, 4);
        assert_eq!(r.addend, 0);
        // BL placeholder left as #0 (imm26 == 0).
        assert_eq!(&bytes[4..8], &0x9400_0000u32.to_le_bytes());
    }
}
