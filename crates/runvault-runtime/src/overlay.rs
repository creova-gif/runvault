//! Thin wrapper over `mount(8)`/`umount(8)` for OverlayFS.
//!
//! Mounting overlayfs requires CAP_SYS_ADMIN. On kernels with unprivileged
//! user namespaces enabled, callers can wrap operations in
//! `unshare -rm` (or the runtime can be started inside such a namespace).
//! This module deliberately shells out rather than using raw syscalls so
//! behaviour matches the platform `mount` implementation.

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

/// A mounted overlay: lower (read-only base) + upper/work (writable).
pub struct OverlayMount {
    pub merged: PathBuf,
    pub upper: PathBuf,
    pub work: PathBuf,
    pub lower: PathBuf,
}

impl OverlayMount {
    /// Mount a fresh overlay at `merged`.
    pub fn mount(lower: &Path, upper: &Path, work: &Path, merged: &Path) -> Result<Self> {
        for d in [lower, upper, work, merged] {
            std::fs::create_dir_all(d).with_context(|| format!("create dir {}", d.display()))?;
        }
        let opts = format!(
            "lowerdir={},upperdir={},workdir={}",
            lower.display(),
            upper.display(),
            work.display()
        );
        run_mount("overlay", merged, Some(&opts))?;
        Ok(Self {
            merged: merged.to_path_buf(),
            upper: upper.to_path_buf(),
            work: work.to_path_buf(),
            lower: lower.to_path_buf(),
        })
    }

    /// Unmount the merged view. Idempotent-ish: errors if not mounted.
    pub fn unmount(&self) -> Result<()> {
        run_umount(&self.merged)
    }
}

impl Drop for OverlayMount {
    fn drop(&mut self) {
        let _ = run_umount(&self.merged);
    }
}

fn run_mount(fstype: &str, target: &Path, opts: Option<&str>) -> Result<()> {
    let mut cmd = Command::new("mount");
    cmd.arg("-t").arg(fstype);
    if let Some(o) = opts {
        cmd.arg("-o").arg(o);
    }
    cmd.arg("none").arg(target);
    let out = cmd.output().context("spawn mount(8)")?;
    if !out.status.success() {
        bail!(
            "mount -t {} {} failed: {}",
            fstype,
            target.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}

fn run_umount(target: &Path) -> Result<()> {
    let out = Command::new("umount")
        .arg(target)
        .output()
        .context("spawn umount(8)")?;
    if !out.status.success() {
        bail!(
            "umount {} failed: {}",
            target.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}

/// True when `path` is currently a mount point (best-effort via /proc).
#[cfg(target_os = "linux")]
pub fn is_mounted(path: &Path) -> bool {
    std::fs::read_to_string("/proc/mounts")
        .map(|m| {
            m.lines()
                .any(|l| l.split_whitespace().nth(1) == Some(&*path.to_string_lossy()))
        })
        .unwrap_or(false)
}

#[cfg(not(target_os = "linux"))]
pub fn is_mounted(_path: &Path) -> bool {
    false
}
