//! Generic transactional code-writer capabilities.
//!
//! This crate deliberately knows nothing about an instruction set, WASM, or a
//! concrete output buffer.  Architecture writers implement its small trait to
//! expose a safe seam for speculative code generation and outlining.

#![no_std]

/// A deterministic fingerprint of an opaque code blob.
///
/// The fingerprint is a lookup key, not a proof of equality.  Callers that
/// deduplicate blobs must use the concrete writer's equality check before
/// treating equal fingerprints as identical code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct CodeHash(pub [u8; 32]);

/// Transactional output-buffer operations used by assembly-level rewriters.
///
/// `Blob` is deliberately opaque: callers may retain, compare through this
/// trait, append, or discard it, but may not patch its bytes, labels, fixups,
/// or relocations.  Implementations must make `drain_after` and
/// `rewind_after` atomic: on error the writer retains its prior state.
pub trait RewindableCodeWriter<L> {
    /// A move-only, writer-private region of previously emitted code.
    type Blob;
    /// Error returned when an anchor, blob, or transactional operation is
    /// unsupported by the concrete writer.
    type Error;

    /// Remove code strictly after an already-placed `anchor` label.
    ///
    /// The anchor remains bound at the new end of the writer.  The returned
    /// blob carries all writer-private metadata necessary for a later
    /// [`append_blob`](Self::append_blob).
    fn drain_after(&mut self, anchor: &L) -> Result<Self::Blob, Self::Error>;

    /// Remove code strictly after `anchor`, discarding it.
    ///
    /// This has the same final writer state as dropping the blob returned by
    /// [`drain_after`](Self::drain_after).
    fn rewind_after(&mut self, anchor: &L) -> Result<(), Self::Error>;

    /// Append an opaque blob at the current output position.
    fn append_blob(&mut self, blob: Self::Blob) -> Result<(), Self::Error>;

    /// Return a deterministic, process-independent fingerprint for `blob`.
    fn blob_hash(&self, blob: &Self::Blob) -> CodeHash;

    /// Return the encoded byte length of `blob`.
    fn blob_len(&self, blob: &Self::Blob) -> usize;

    /// Compare two opaque blobs exactly.
    ///
    /// A matching [`CodeHash`] is insufficient for code sharing.  This method
    /// gives coordinators a collision-safe equality check without exposing the
    /// blob representation.
    fn blob_eq(&self, left: &Self::Blob, right: &Self::Blob) -> bool;
}

#[cfg(test)]
mod tests {
    use super::CodeHash;

    #[test]
    fn code_hash_is_a_fixed_comparable_key() {
        assert_eq!(CodeHash::default(), CodeHash([0; 32]));
        assert_ne!(CodeHash([1; 32]), CodeHash([2; 32]));
    }
}

/// Forwarding implementation for mutable references, matching the standard
/// `fmt::Write for &mut W` delegation pattern so handles like
/// `WaxHandle<&mut W, _>` work with sharing drivers.
impl<L, W: RewindableCodeWriter<L> + ?Sized> RewindableCodeWriter<L> for &mut W {
    type Blob = W::Blob;
    type Error = W::Error;

    fn drain_after(&mut self, anchor: &L) -> Result<Self::Blob, Self::Error> {
        (**self).drain_after(anchor)
    }
    fn rewind_after(&mut self, anchor: &L) -> Result<(), Self::Error> {
        (**self).rewind_after(anchor)
    }
    fn append_blob(&mut self, blob: Self::Blob) -> Result<(), Self::Error> {
        (**self).append_blob(blob)
    }
    fn blob_hash(&self, blob: &Self::Blob) -> CodeHash {
        (**self).blob_hash(blob)
    }
    fn blob_len(&self, blob: &Self::Blob) -> usize {
        (**self).blob_len(blob)
    }
    fn blob_eq(&self, left: &Self::Blob, right: &Self::Blob) -> bool {
        (**self).blob_eq(left, right)
    }
}
