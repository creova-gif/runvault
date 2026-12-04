//! Linux-gated OverlayFS snapshot/rollback integration tests (ADR-003).
//! Requires unprivileged userns+overlayfs; skips when unavailable.

#![cfg(target_os = "linux")]

use runvault_runtime::sandbox::Sandbox;
use std::path::Path;

fn try_create(root: &Path) -> Option<Sandbox> {
    match Sandbox::create(root, "test") {
        Ok(sb) => Some(sb),
        Err(e) => {
            eprintln!("skipping overlayfs test: {e:#}");
            None
        }
    }
}

#[test]
fn snapshot_rollback_roundtrip() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let Some(sb) = try_create(tmp.path()) else {
        return Ok(());
    };
    let merged = sb.dir.join("merged");

    // Write a file, snapshot, mutate, rollback, verify restoration.
    std::fs::write(merged.join("a.txt"), "v1")?;
    let m1 = sb.snapshot("first")?;
    std::fs::write(merged.join("a.txt"), "v2")?;
    std::fs::write(merged.join("b.txt"), "extra")?;
    assert_eq!(std::fs::read_to_string(merged.join("a.txt"))?, "v2");

    sb.rollback(m1.seq)?;
    assert_eq!(std::fs::read_to_string(merged.join("a.txt"))?, "v1");
    assert!(!merged.join("b.txt").exists());

    // Second snapshot chains correctly.
    let m2 = sb.snapshot("second")?;
    assert!(m2.seq > m1.seq);
    let snaps = sb.snapshots()?;
    assert_eq!(snaps.len(), 2);
    Ok(())
}

#[test]
fn rollback_to_earlier_snapshot_discards_later() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let Some(sb) = try_create(tmp.path()) else {
        return Ok(());
    };
    let merged = sb.dir.join("merged");

    std::fs::write(merged.join("state"), "s0")?;
    let s1 = sb.snapshot("s1")?;
    std::fs::write(merged.join("state"), "s1")?;
    let s2 = sb.snapshot("s2")?;
    std::fs::write(merged.join("state"), "s2-live")?;

    // Snapshot seq N captures FS state at snapshot time: seq1 -> "s0",
    // seq2 -> "s1". Rolling back to seq1 must restore "s0".
    sb.rollback(s1.seq)?;
    assert_eq!(std::fs::read_to_string(merged.join("state"))?, "s0");
    sb.rollback(s2.seq)?;
    assert_eq!(std::fs::read_to_string(merged.join("state"))?, "s1");
    Ok(())
}

#[test]
fn exec_runs_in_merged_dir() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let Some(sb) = try_create(tmp.path()) else {
        return Ok(());
    };
    let status = sb.exec("sh", &["-c".into(), "pwd > cwd.txt".into()])?;
    assert!(status.success());
    let out = std::fs::read_to_string(sb.dir.join("merged").join("cwd.txt"))?;
    assert!(out.trim_end().ends_with("merged"), "cwd was {out}");
    Ok(())
}
