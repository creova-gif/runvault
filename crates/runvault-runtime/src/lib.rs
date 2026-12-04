//! runvault-runtime — phase-2a sandbox filesystem (ADR-003).
//!
//! Provides per-sandbox OverlayFS mounts with O(1) snapshot and rollback
//! via upper-directory rotation. Filesystem CoW only; process/VM
//! isolation is phase-2b and must not be claimed before it exists.

pub mod overlay;
pub mod sandbox;

pub use sandbox::{Sandbox, SnapshotMeta};
