# Safe-assembly verification with `asm-proofs` and Aeneas

Status: proof plan and immediate fail-closed fixes, 2026-12-31  
Formal verification of `asm-arch`: not started

## Non-claims

- No `asm-arch` crate is formally verified yet.
- Aeneas and Charon are not installed here, so no Aeneas translation has run.
- The public `asm-proofs` leaf proof covers one AArch64 `add` function, not these crates.
- That leaf remains `review-required` because the generic auditor rejects pinned Arm-model extensions.
- QEMU tests validate execution against a model; they do not prove the model matches hardware.
- `docs/lfi-spec.md` is a static-sandbox specification, not a Lean proof. Its RISC-V rules are unstable upstream.

## Immediate correctness work completed

Commit `97d60ae` stops all three desugaring backends from emitting a conflicting temporary register:

- AArch64 spills only when `save_temps_on_stack` is enabled and SP is not an operand.
- x86-64 stops on temporary exhaustion with RSP live.
- RISC-V stops on temporary exhaustion when spilling is disabled.
- Four active regression tests pass, and the full workspace test suite passes.

These guards deliberately panic before incorrect emission. They are not the final API. Replace them with typed allocation errors during the refactor below. The pre-existing `Cargo.lock` edit was not changed.

## Proof responsibilities

| Tool | Proof target | Must not be used for |
|---|---|---|
| Aeneas | Functional properties of eligible safe, sequential Rust | Unsafe or concurrent code without a new model |
| `asm-proofs` / NoCompiler | Memory safety, control flow, and termination of exact final machine-code bytes | Proving Rust source correct by itself |
| Lean models in `asm-proofs` | Semantic graphs, desugaring, allocation, and relocation invariants | Replacing the ISA model or statement audit |
| QEMU | Differential execution and mutation testing | Formal correctness or Linux coverage by assertion |

Aeneas proves implementation properties. NoCompiler proves the emitted bytes. The composition requirement is a canonical encoding that binds the proved Rust plan to the exact emitted image and its digest.

## Component proof matrix

| Component | Required property | Refactor before proof |
|---|---|---|
| `InstCodeI4` | Field insert/extract round trips; no shift overflow | Validate ranges or return typed errors; cover width 32 and accumulated widths |
| `InstCodeSlice` | Byte-range round trips; no out-of-bounds access | Define byte-versus-bit ranges; check slice length, shift width, and accumulated width |
| `Perms` | `map`/`try_map` preserve all four permissions and error order | Start with concrete types; model or remove generic closure and `BitSlice` dependencies |
| `asm-semantics` | Every semantic tree has a total, deterministic step relation | Replace `Deref`/boxed predicate graphs with explicit IDs and an owned graph |
| AArch64 desugaring | Temps never conflict; spill/restore and SP displacement are correct | Separate pure planning from writer I/O; model `TempRegManager` as a state machine |
| x86-64 desugaring | Same properties plus transactional stack behavior | Track actual register identity in every stack slot; remove offset-as-register recovery |
| RISC-V desugaring | Scale, displacement, size, class, and LIFO spills are preserved | Check spill capacity and LIFO mismatch; return errors instead of assumptions |
| `asm-regalloc` | Reserved registers stay reserved; chains stay anchored; locals never go stale; eviction progresses | Make cross-kind links and local/stack states explicit; replace `todo!()` and panic paths with errors |
| Writers and fixups | Encodings, label uniqueness, relocation ranges, and rewind atomicity hold | Split pure validation from file I/O; model transactions and exact output bytes |

## Required refactors, in order

### 1. Make failure explicit and typed

Replace temporary-exhaustion panics, `todo!()`, and assumption-driven recovery with typed errors. Add capacity checks for the fixed AArch64 and RISC-V spill arrays. Unsupported writer methods must report `Unsupported`, not silently emit something else.

Acceptance: no conflicting temporary or out-of-capacity spill can reach a writer, and every error path leaves the writer unchanged.

### 2. Extract a pure canonical core

Move bit-field, permission, and validation logic into small safe-Rust functions with explicit inputs and outputs. Keep allocation, formatting, and file I/O outside that core. Use canonical byte encodings from `asm-proofs/SPEC.md` so Aeneas proofs and NoCompiler image proofs refer to the same data.

Acceptance: `InstCodeI4`, `InstCodeSlice`, and concrete `Perms` helpers have Aeneas translations and kernel-checked round-trip and boundary theorems.

### 3. Define semantic state machines

Give semantic graphs, temporary managers, spill managers, and register allocation explicit states and transition relations. Include cross-kind register links, local-versus-stack ownership, SP-relative displacements, and transaction state.

Acceptance: Lean proofs cover determinism, reserved-register preservation, chain anchoring, spill/restore correctness, local freshness, and eviction progress.

### 4. Prove plans, then prove bytes

Generate fixtures from the pure planners. Bind each plan to its canonical encoding and final linked image. Run NoCompiler kernel-only on those exact bytes, then run positive and mutant QEMU tests.

Acceptance: changing a plan, relocation, or emitted byte changes the commitment or breaks the proof. No mutant reaches execution.

## Aeneas workflow

Install Charon and the Aeneas CLI at the revisions pinned by `asm-proofs/tools.lock`. Run translation from each eligible crate root, review every generated external model, and kernel-check the resulting proofs:

```sh
cd ../asm-common
charon cargo --preset=aeneas --dest-file=asm-common.llbc
aeneas -backend lean asm-common.llbc -dest proofs -split-files
cd proofs && lake build
```

Repeat for the extracted pure cores in `asm-semantics`, desugaring, register allocation, and writer validation. Generic closures, mutable references, external crates, and unsupported control flow need models or refactoring. Do not fill external templates with `sorry` or unrestricted axioms.

The current `asm-proofs/aeneas` project is only an import smoke test. It is not evidence for this workflow.

## Verification gates

1. **Rust tests**: `cargo test --offline --workspace` passes from `asm-arch`.
2. **Framework tests**: `cd ../asm-proofs && ./scripts/check-standalone.sh` passes.
3. **Aeneas**: every translated eligible module builds with zero errors and zero `sorry`.
4. **Axioms**: every top theorem has an explicit allowlist; native-compiler axioms are rejected by default.
5. **Machine code**: exact final images pass NoCompiler kernel-only proofs.
6. **Replay**: clean offline builds reproduce statement digests and reject one-word mutations.
7. **Runtime**: approved images execute under bounded QEMU; rejected images never reach entry.
8. **Coverage**: missing Charon, Aeneas, QEMU, ISA-model, or sandbox support is reported as open, not replaced with host claims.

## Next action

Start with refactor 1 and the `InstCodeI4`/`InstCodeSlice` canonical core. Write the range and round-trip theorems before translating with Aeneas. Then apply the same pattern to `Perms` and one desugaring state machine. Do not claim `asm-arch` verification until every gate above has evidence.

Framework interface: `../../asm-proofs/SPEC.md`.
