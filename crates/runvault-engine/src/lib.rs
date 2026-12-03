//! runvault-engine — zero-secret egress credential broker core.
//!
//! Boundary (ADR-001): this crate owns interception, scope binding, policy
//! evaluation, credential vault access, receipts, and the audit tape. The
//! `runvault` CLI is a thin shell over this API; phase-2 runtimes plug in
//! behind it.

pub mod ca;
pub mod policy;
pub mod proxy;
pub mod receipts;
pub mod scope;
pub mod secrets;
pub mod vault;
