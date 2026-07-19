//! Register allocation utilities for stack-based virtual machines.
//!
//! This crate provides a register allocator that manages the mapping between
//! virtual stack values and physical registers, with support for spilling to
//! the native stack and local variables.
//!
//! # Features
//!
//! - `alloc`: Enables heap allocation support for dynamic collections
//!
//! # Overview
//!
//! The register allocator tracks which registers hold stack values, local
//! variables, or are free for use. It generates commands for pushing, popping,
//! and managing locals that can be interpreted by a code generator.

#![no_std]
#[cfg(feature = "alloc")]
#[doc(hidden)]
pub extern crate alloc;
#[doc(hidden)]
pub use core;
use core::{mem::replace, ops::IndexMut};

/// A register target with kind information.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Target<K> {
    /// The register number.
    pub reg: u8,
    /// The kind of register (e.g., integer, float).
    pub kind: K,
}

/// The register allocator.
///
/// Manages register assignments for a stack-based virtual machine.
///
/// # Type Parameters
///
/// - `K`: The register kind type
/// - `N`: The number of registers per kind
/// - `I`: The frame storage type
pub struct RegAlloc<K, const N: usize, I> {
    /// The register frames, indexed by kind.
    pub frames: I,
    /// The current top-of-stack register, if any.
    pub tos: Option<Target<K>>,
}

/// The state of a register in a frame.
pub enum RegAllocFrame<K> {
    /// Register is reserved and cannot be used.
    Reserved,
    /// Register is empty and available.
    Empty,
    /// Register holds a stack element.
    Stack {
        /// The stack element.
        elem: StackElement<K>,
    },
    /// Register holds a local variable.
    Local(u32),
}

/// A stack element.
pub enum StackElement<K> {
    /// This element is above another stack element in the given register.
    Above(Target<K>),
    /// This element is at the native stack level.
    Native,
}

/// A command emitted by the register allocator.
pub enum Cmd<K> {
    /// Push a register to the native stack.
    Push(Target<K>),
    /// Pop from the native stack into a register.
    Pop(Target<K>),
    /// Load a local variable into a register.
    GetLocal {
        /// Destination register.
        dest: Target<K>,
        /// Local variable index.
        local: u32,
    },
    /// Store a register into a local variable.
    SetLocal {
        /// Source register.
        src: Target<K>,
        /// Local variable index.
        local: u32,
    },
}

/// Trait for types that have a length.
pub trait Length {
    /// Returns the number of elements.
    fn len(&self) -> usize;
}
impl<T> Length for [T] {
    fn len(&self) -> usize {
        self.len()
    }
}
impl<T, const N: usize> Length for [T; N] {
    fn len(&self) -> usize {
        N
    }
}
impl<
    K: Clone + Eq + TryFrom<usize>,
    const N: usize,
    I: IndexMut<K, Output = [RegAllocFrame<K>; N]> + Length,
> RegAlloc<K, N, I>
{
    /// Frees up (or reports an already-free) register of exactly `kind`.
    ///
    /// This must search only `kind`'s own frame array, never round-robin
    /// across kinds: a caller like [`Self::push_local`] needs a register of
    /// a *specific* kind, and reporting/evicting a slot of a different kind
    /// makes zero progress toward that — the caller's own scan of its
    /// needed kind already found nothing free, so if `evict` "succeeds" via
    /// an unrelated kind's already-empty slot, the caller loops back, finds
    /// its kind still fully occupied, and calls `evict` again forever. (This
    /// previously round-robinned via `for j in 0..self.frames.len()`, which
    /// is exactly this bug — confirmed via a hang where `push_local`'s own
    /// kind was completely full (all Reserved/occupied) while the other
    /// kind still had room, so every `evict` call "succeeded" against the
    /// wrong kind without ever freeing the one actually needed.)
    fn evict(
        &mut self,
        kind: K,
    ) -> Result<
        (Target<K>, impl Iterator<Item = Cmd<K>> + use<N, K, I>),
        <K as TryFrom<usize>>::Error,
    > {
        let mut i = 0;
        let mut c = None;
        loop {
            let f = &mut self.frames[kind.clone()][i & ((N - 1) & 0xff)];

            match f {
                RegAllocFrame::Reserved => {
                    i += 1;
                    continue;
                }
                RegAllocFrame::Empty => {
                    return Ok((
                        Target {
                            reg: i as u8,
                            kind: kind.clone(),
                        },
                        c.into_iter(),
                    ));
                }
                RegAllocFrame::Stack { elem } => {
                    let StackElement::Native = elem else {
                        i += 1;
                        continue;
                    };
                    if let Some(t) = self.tos.as_ref() {
                        if *t
                            == (Target {
                                reg: i as u8,
                                kind: kind.clone(),
                            })
                        {
                            i += 1;
                            continue;
                        }
                    }
                    c = Some(Cmd::Push(Target {
                        reg: i as u8,
                        kind: kind.clone(),
                    }));
                    *f = RegAllocFrame::Empty;
                    for f in self.frames[kind.clone()].iter_mut() {
                        if let RegAllocFrame::Stack { elem } = f {
                            if let StackElement::Above(v) = elem {
                                if *v
                                    == (Target {
                                        reg: i as u8,
                                        kind: kind.clone(),
                                    })
                                {
                                    *elem = StackElement::Native;
                                }
                            }
                        }
                    }
                    return Ok((
                        Target {
                            reg: i as u8,
                            kind: kind.clone(),
                        },
                        c.into_iter(),
                    ));
                }
                RegAllocFrame::Local(l) => {
                    c = Some(Cmd::SetLocal {
                        src: Target {
                            reg: i as u8,
                            kind: kind.clone(),
                        },
                        local: *l,
                    });
                    *f = RegAllocFrame::Empty;
                    return Ok((
                        Target {
                            reg: i as u8,
                            kind: kind.clone(),
                        },
                        c.into_iter(),
                    ));
                }
            }
        }
    }

    /// Pushes a new value onto the virtual stack.
    ///
    /// Allocates a register of the specified kind for the new value.
    /// Returns the allocated register number and any commands needed to make room.
    pub fn push(
        &mut self,
        k: K,
    ) -> Result<(u8, impl Iterator<Item = Cmd<K>>), <K as TryFrom<usize>>::Error> {
        let mut c = None;
        let mut e = None;
        loop {
            let mut i = 0;
            while let Some(a) = self.frames[k.clone()].get_mut(i) {
                if let RegAllocFrame::Empty = a {
                    *a = RegAllocFrame::Stack {
                        elem: match replace(
                            &mut self.tos,
                            Some(Target {
                                reg: i as u8,
                                kind: k.clone(),
                            }),
                        ) {
                            None => StackElement::Native,
                            Some(a) => StackElement::Above(a),
                        },
                    };
                    return Ok((i as u8, e.into_iter().flatten().chain(c.into_iter())));
                }
                i += 1;
            }
            // Free a register by spilling the *bottom* (oldest, `Native`) end
            // of the current unified value-stack chain rooted at `self.tos`
            // — not `self.tos` itself, which must stay exactly where it is
            // (we are not popping the top; we're making room by evicting the
            // deepest element). Walk with independent, cloned `Target`s
            // (tracking both `reg` *and* `kind`, since an `Above` link can
            // cross from one kind's array to the other's) rather than
            // mutating `self.tos` in place — the previous version wrote the
            // walk cursor directly into `self.tos.as_mut()` and only updated
            // `.reg` (never `.kind`) at each step, so by the time it reached
            // the bottom, `self.tos` had been overwritten to point at the
            // wrong (bottom) register — and, once a cross-kind `Above` link
            // was involved, at the wrong kind's array entirely — producing
            // dangling/self-referential chains with no `Native` anchor left.
            if let Some(top) = self.tos.clone() {
                let mut cur = top;
                let mut parent: Option<Target<K>> = None;
                let bottom = loop {
                    let f = &self.frames[cur.kind.clone()][cur.reg as usize & ((N - 1) & 0xff)];
                    match f {
                        RegAllocFrame::Stack { elem } => match elem {
                            StackElement::Above(a) => {
                                parent = Some(cur.clone());
                                cur = a.clone();
                            }
                            StackElement::Native => break cur.clone(),
                        },
                        _ => todo!(),
                    }
                };
                c = Some(Cmd::Push(bottom.clone()));
                self.frames[bottom.kind.clone()][bottom.reg as usize] = RegAllocFrame::Empty;
                match parent {
                    Some(parent) => {
                        // `parent`'s `Above(bottom)` link is now dangling
                        // (`bottom` was just spilled) — `parent` becomes the
                        // chain's new bottom.
                        self.frames[parent.kind.clone()][parent.reg as usize] =
                            RegAllocFrame::Stack {
                                elem: StackElement::Native,
                            };
                    }
                    None => {
                        // The chain had exactly one element (`self.tos`
                        // itself was already `Native`); it is now fully
                        // spilled, so there is no top of stack left.
                        self.tos = None;
                    }
                }
            } else {
                let (_, v) = self.evict(k.clone())?;
                e = Some(v);
            }
        }
    }

    /// Pushes an existing register onto the virtual stack.
    ///
    /// Marks the specified register as holding a stack value.
    pub fn push_existing(&mut self, a: Target<K>) -> impl Iterator<Item = Cmd<K>> {
        let c: Option<Cmd<K>> = None;
        if let RegAllocFrame::Empty = &self.frames[a.kind.clone()][a.reg as usize] {
            self.frames[a.kind.clone()][a.reg as usize] = RegAllocFrame::Stack {
                elem: match replace(&mut self.tos, Some(a.clone())) {
                    None => StackElement::Native,
                    Some(a) => StackElement::Above(a.clone()),
                },
            };
            return c.into_iter();
        }
        todo!()
    }

    /// Pops a value from the virtual stack.
    ///
    /// Returns the register containing the value and any commands needed.
    pub fn pop(&mut self, kind: K) -> (Target<K>, impl Iterator<Item = Cmd<K>>) {
        let mut c = None;
        'a: loop {
            match self.tos.take() {
                Some(i) => {
                    let a = &mut self.frames[i.kind.clone()][i.reg as usize & ((N - 1) & 0xff)];
                    if let RegAllocFrame::Stack { elem } = replace(a, RegAllocFrame::Empty) {
                        self.tos = match elem {
                            StackElement::Above(v) => Some(v),
                            StackElement::Native => None,
                        };
                        return (i, c.into_iter());
                    }
                }
                None => {
                    let mut i = 0;
                    while let Some(a) = self.frames[kind.clone()].get_mut(i) {
                        if let RegAllocFrame::Empty = a {
                            *a = RegAllocFrame::Stack { elem: StackElement::Native };
                            c = Some(Cmd::Pop(Target {
                                reg: i as u8,
                                kind: kind.clone(),
                            }));
                            self.tos = Some(Target {
                                reg: i as u8,
                                kind: kind.clone(),
                            });
                            continue 'a;
                        }
                        i += 1;
                    }
                    panic!("regalloc::pop: no empty frame available (all registers occupied)");
                }
            }
        }
    }

    /// Pops a value from the virtual stack into a local variable.
    ///
    /// The value is stored in the specified local variable slot.
    pub fn pop_local(&mut self, kind: K, target: u32) -> impl Iterator<Item = Cmd<K>> {
        let mut c = None;
        'a: loop {
            match self.tos.take() {
                Some(i) => {
                    let a = &mut self.frames[i.kind][i.reg as usize];
                    if let RegAllocFrame::Stack { elem } = replace(a, RegAllocFrame::Local(target))
                    {
                        self.tos = match elem {
                            StackElement::Above(v) => Some(v),
                            StackElement::Native => None,
                        };
                        return c.into_iter();
                    }
                }
                None => {
                    let mut i = 0;
                    while let Some(a) = self.frames[kind.clone()].get_mut(i) {
                        if let RegAllocFrame::Empty = a {
                            *a = RegAllocFrame::Stack { elem: StackElement::Native };
                            c = Some(Cmd::Pop(Target {
                                reg: i as u8,
                                kind: kind.clone(),
                            }));
                            self.tos = Some(Target {
                                reg: i as u8,
                                kind: kind.clone(),
                            });
                            continue 'a;
                        }
                        i += 1;
                    }
                    panic!("regalloc::pop_local: no empty frame available (all registers occupied)");
                }
            }
        }
    }

    /// Pushes a local variable onto the virtual stack.
    ///
    /// Loads the value from the specified local variable slot.
    pub fn push_local(
        &mut self,
        kind: K,
        src: u32,
    ) -> Result<impl Iterator<Item = Cmd<K>>, <K as TryFrom<usize>>::Error> {
        let mut c = None;
        let mut e = None;
        // Set once this call's own cache-miss branch below materializes
        // `src` into a register: the very next spin of `'a: loop` then finds
        // that fresh `Local(src)` marking on its first scan and would
        // otherwise treat it as a genuine pre-existing cache hit. A register
        // this call just loaded is clean by construction (its value came
        // straight from `src`'s memory slot moments ago) — flushing it right
        // back would be redundant at best, and at worst (see below) clobbers
        // the pending `GetLocal` outright, since `c` is a single slot: this
        // flag distinguishes that same-call resettle from an actual
        // cross-call cache hit, which is the only case that needs the flush.
        let mut just_loaded = false;
        'a: loop {
            let mut i = 0;
            while let Some(a) = self.frames[kind.clone()].get_mut(i) {
                if let RegAllocFrame::Local(l) = a {
                    if *l == src {
                        if !just_loaded {
                            // This register is `src`'s only home, and its write
                            // may still be deferred (never flushed to memory —
                            // see `pop_local`'s doc comment). Relabeling it
                            // straight to `Stack` here, as this used to do,
                            // drops the last record that it's also local
                            // `src`'s current value: if the caller pops/
                            // consumes it without ever routing through
                            // `evict`/`flush` again for this local (e.g.
                            // `local.get src; i64.add` — the add's `pop()`
                            // just frees the register once the sum is
                            // computed), the local's value is gone forever
                            // and a later `local.get src` silently reloads
                            // the *stale* pre-write copy from memory.
                            // `local.get` must be non-destructive to the
                            // local's home per WASM semantics, so flush it to
                            // memory *now* (making the home irrelevant —
                            // memory is authoritative) before handing this
                            // register to the operand stack.
                            c = Some(Cmd::SetLocal {
                                src: Target { reg: i as u8, kind: kind.clone() },
                                local: src,
                            });
                        }
                        *a = RegAllocFrame::Stack {
                            elem: match replace(
                                &mut self.tos,
                                Some(Target {
                                    reg: i as u8,
                                    kind: kind.clone(),
                                }),
                            ) {
                                None => StackElement::Native,
                                Some(a) => StackElement::Above(a),
                            },
                        };
                        return Ok(e.into_iter().flatten().chain(c.into_iter()));
                    }
                }
                i += 1;
            }
            i = 0;
            while let Some(a) = self.frames[kind.clone()].get_mut(i) {
                if let RegAllocFrame::Empty = a {
                    *a = RegAllocFrame::Local(src);
                    c = Some(Cmd::GetLocal {
                        dest: Target {
                            reg: i as u8,
                            kind: kind.clone(),
                        },
                        local: src,
                    });
                    just_loaded = true;
                    continue 'a;
                }
                i += 1;
            }
            let (_, v) = self.evict(kind.clone())?;
            e = Some(v);
        }
    }

    /// Flushes all registers to their backing stores.
    ///
    /// Emits commands to push stack values and store locals to their
    /// backing storage locations.
    pub fn flush(&mut self) -> impl Iterator<Item = Cmd<K>> {
        let mut i = 0u8;
        core::iter::from_fn(move || {
            for k in 0..self.frames.len() {
                let Ok(k) = K::try_from(k) else {
                    continue;
                };
                for _ in 0u8..=(((N - 1) & 0xff) as u8) {
                    i = i.wrapping_add(1);
                    // `i` is a free-running u8 counter across the whole scan (it
                    // isn't reset per-kind or per-call), so it routinely exceeds
                    // N-1 well before wrapping at 256. Every use of it as an
                    // actual register index/number below must go through this
                    // mask, not just the lookup that already did.
                    let mi = i as usize & ((N - 1) & 0xff);
                    match &self.frames[k.clone()][mi] {
                        RegAllocFrame::Reserved => {}
                        RegAllocFrame::Empty => {}
                        RegAllocFrame::Stack { elem } => match elem {
                            StackElement::Above(_) => {}
                            StackElement::Native => {
                                self.frames[k.clone()][mi] = RegAllocFrame::Empty;
                                for k2 in 0..self.frames.len() {
                                    let Ok(k2) = K::try_from(k2) else {
                                        continue;
                                    };
                                    for f in self.frames[k2.clone()].iter_mut() {
                                        if let RegAllocFrame::Stack { elem } = f {
                                            if let StackElement::Above(v) = elem {
                                                if v.reg as usize == mi && v.kind == k {
                                                    *elem = StackElement::Native;
                                                }
                                            }
                                        }
                                    }
                                }
                                if self.tos.as_ref().is_some_and(|a| a.reg as usize == mi && a.kind == k) {
                                    self.tos = None;
                                }
                                return Some(Cmd::Push(Target {
                                    reg: mi as u8,
                                    kind: k.clone(),
                                }));
                            }
                        },
                        RegAllocFrame::Local(l) => {
                            let l = *l;
                            self.frames[k.clone()][mi] = RegAllocFrame::Empty;
                            return Some(Cmd::SetLocal {
                                src: Target {
                                    reg: mi as u8,
                                    kind: k.clone(),
                                },
                                local: l,
                            });
                        }
                    }
                }
            }
            return None;
        })
    }
}
