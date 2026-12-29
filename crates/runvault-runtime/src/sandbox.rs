//! Sandbox lifecycle: create / snapshot / rollback / exec over OverlayFS.
//!
//! Layout under `<root>/sandboxes/<id>/`:
//! ```text
//!   lower/          read-only base image (empty dir in v1)
//!   upper/          live writable layer (rotated on snapshot/rollback)
//!   work/           overlayfs workdir (must share fs with upper)
//!   merged/         mount point — the sandbox-visible filesystem
//!   snaps/<seq>/    preserved upper dirs + meta.json (outside merged view)
//! ```

use crate::overlay::{is_mounted, OverlayMount};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMeta {
    pub seq: u64,
    pub label: String,
    pub unix_ts: i64,
}

pub struct Sandbox {
    pub id: String,
    pub dir: PathBuf,
}

impl Sandbox {
    pub fn sandboxes_root(root: &Path) -> PathBuf {
        root.join("sandboxes")
    }

    /// Allocate a new sandbox and mount its overlay.
    pub fn create(root: &Path, label: &str) -> Result<Self> {
        Self::create_with_rootfs(root, label, None)
    }

    /// Allocate a new sandbox, optionally seeding `lower/` from a rootfs
    /// (directory copied in, tarball extracted, or https?:// tarball URL —
    /// phase-2c, ADR-004). Must be populated before the overlay mounts.
    pub fn create_with_rootfs(root: &Path, label: &str, rootfs: Option<&Path>) -> Result<Self> {
        let id = format!(
            "sb-{}-{}",
            chrono::Utc::now().format("%Y%m%d%H%M%S"),
            uuidish()
        );
        let dir = Self::sandboxes_root(root).join(&id);
        for sub in ["lower", "upper", "work", "merged", "snaps"] {
            fs::create_dir_all(dir.join(sub))
                .with_context(|| format!("create {}/{}", dir.display(), sub))?;
        }
        if let Some(src) = rootfs {
            populate_lower(&dir.join("lower"), src)?;
        }
        fs::write(
            dir.join("meta.json"),
            serde_json::json!({"id": id, "label": label, "created_unix_ts": chrono::Utc::now().timestamp(), "has_rootfs": rootfs.is_some()}).to_string(),
        )?;
        Self::mount_at(&dir)?;
        Ok(Self { id, dir })
    }

    /// True when `lower/` was seeded with a real rootfs image.
    pub fn has_rootfs(&self) -> bool {
        self.dir
            .join("lower")
            .read_dir()
            .map(|mut d| d.next().is_some())
            .unwrap_or(false)
    }

    /// Open an existing sandbox by id (does not mount).
    pub fn open(root: &Path, id: &str) -> Result<Self> {
        let dir = Self::sandboxes_root(root).join(id);
        if !dir.join("merged").is_dir() {
            bail!(
                "no sandbox {id} under {}",
                Self::sandboxes_root(root).display()
            );
        }
        Ok(Self {
            id: id.to_string(),
            dir,
        })
    }

    pub fn list(root: &Path) -> Result<Vec<String>> {
        let base = Self::sandboxes_root(root);
        if !base.is_dir() {
            return Ok(vec![]);
        }
        let mut ids = vec![];
        for e in fs::read_dir(&base)? {
            let e = e?;
            if e.path().join("merged").is_dir() {
                ids.push(e.file_name().to_string_lossy().into_owned());
            }
        }
        ids.sort();
        Ok(ids)
    }

    fn mount_at(dir: &Path) -> Result<()> {
        // The mount must outlive this struct: forget it so Drop doesn't
        // immediately unmount. Kernel mounts persist after process exit.
        let m = OverlayMount::mount(
            &dir.join("lower"),
            &dir.join("upper"),
            &dir.join("work"),
            &dir.join("merged"),
        )?;
        std::mem::forget(m);
        Ok(())
    }

    /// Workdir must be empty for overlayfs; reset it.
    fn reset_work(dir: &Path) -> Result<()> {
        let work = dir.join("work");
        if work.exists() {
            fs::remove_dir_all(&work)?;
        }
        fs::create_dir_all(&work)?;
        Ok(())
    }

    fn unmount_at(dir: &Path) -> Result<()> {
        if is_mounted(&dir.join("merged")) {
            let m = OverlayMount {
                merged: dir.join("merged"),
                upper: dir.join("upper"),
                work: dir.join("work"),
                lower: dir.join("lower"),
            };
            m.unmount()?;
        }
        Ok(())
    }

    /// Snapshot current FS state. O(1): rotates the upper dir.
    pub fn snapshot(&self, label: &str) -> Result<SnapshotMeta> {
        let seq = self.next_seq()?;
        Self::unmount_at(&self.dir)?;
        let snap_dir = self.dir.join("snaps").join(seq.to_string());
        fs::create_dir_all(&snap_dir)?;
        fs::rename(self.dir.join("upper"), snap_dir.join("upper"))?;
        fs::create_dir_all(self.dir.join("upper"))?;
        Self::reset_work(&self.dir)?;
        Self::mount_at(&self.dir)?;
        let meta = SnapshotMeta {
            seq,
            label: label.to_string(),
            unix_ts: chrono::Utc::now().timestamp(),
        };
        fs::write(
            snap_dir.join("meta.json"),
            serde_json::to_string_pretty(&meta)?,
        )?;
        Ok(meta)
    }

    /// Roll back to snapshot `seq`, discarding all later writes.
    pub fn rollback(&self, seq: u64) -> Result<()> {
        let snap_upper = self.dir.join("snaps").join(seq.to_string()).join("upper");
        if !snap_upper.is_dir() {
            bail!("no snapshot {seq} for sandbox {}", self.id);
        }
        Self::unmount_at(&self.dir)?;
        // Preserve the discarded live upper for forensics, then restore.
        // Timestamp alone collides within one second — add nanos + seq.
        let discarded = self.dir.join("snaps").join(format!(
            "discarded-{}-{}-{}",
            chrono::Utc::now().timestamp(),
            seq,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&discarded)?;
        if self.dir.join("upper").read_dir()?.next().is_some() {
            fs::rename(self.dir.join("upper"), discarded.join("upper"))?;
        }
        fs::rename(&snap_upper, self.dir.join("upper"))?;
        Self::reset_work(&self.dir)?;
        Self::mount_at(&self.dir)?;
        Ok(())
    }

    /// List snapshot metadata, ascending by seq.
    pub fn snapshots(&self) -> Result<Vec<SnapshotMeta>> {
        let snaps = self.dir.join("snaps");
        let mut out = vec![];
        if !snaps.is_dir() {
            return Ok(out);
        }
        for e in fs::read_dir(&snaps)? {
            let e = e?;
            let meta_path = e.path().join("meta.json");
            if meta_path.is_file() {
                let m: SnapshotMeta = serde_json::from_str(&fs::read_to_string(&meta_path)?)?;
                out.push(m);
            }
        }
        out.sort_by_key(|m| m.seq);
        Ok(out)
    }

    /// Run a command inside the merged view. cwd = merged.
    /// v1 default: filesystem CoW only, no isolation.
    pub fn exec(&self, program: &str, args: &[String]) -> Result<std::process::ExitStatus> {
        self.exec_env(program, args, &[])
    }

    /// Run under the selected isolation runtime (ADR-004).
    /// `local` = namespaces; `gvisor`/`firecracker` are reserved tiers.
    pub fn exec_tiered(
        &self,
        runtime: &str,
        program: &str,
        args: &[String],
        env: &[(String, String)],
    ) -> Result<std::process::ExitStatus> {
        match runtime {
            "local" => self.exec_isolated(program, args, env),
            "gvisor" => self.exec_gvisor(program, args, env),
            "firecracker" => bail!("firecracker runtime deferred to hosted tier (ADR-004 tier 3)"),
            other => bail!("unknown runtime {other:?} (expected local|gvisor|firecracker)"),
        }
    }

    /// Run under gVisor (`runsc`) — ADR-004 tier 2. The sandbox's merged
    /// overlay is used directly as the OCI rootfs, so writes still land in
    /// the same upper dir and snapshot/rollback semantics are preserved.
    /// Requires Linux + `runsc` on PATH (rootless or root, per runsc config).
    pub fn exec_gvisor(
        &self,
        program: &str,
        args: &[String],
        env: &[(String, String)],
    ) -> Result<std::process::ExitStatus> {
        self.exec_gvisor_inner(program, args, env, None)
    }

    /// gVisor exec inside a dedicated netns+veth (see `exec_netns`).
    /// runsc's own OCI network namespace cannot join an existing one, so
    /// runsc runs *inside* the netns with `--network=host`: the container's
    /// sockets are served through the netns's only interface (veth_s,
    /// 10.77.0.2, no default route). The only reachable host address is the
    /// veth gateway — same fail-closed guarantee as `exec_netns`.
    pub fn exec_gvisor_netns(
        &self,
        program: &str,
        args: &[String],
        env: &[(String, String)],
        egress: Option<&str>,
    ) -> Result<std::process::ExitStatus> {
        let guard = NetnsGuard::setup(egress)?;
        self.exec_gvisor_inner(program, args, env, Some(&guard))
    }

    fn exec_gvisor_inner(
        &self,
        program: &str,
        args: &[String],
        env: &[(String, String)],
        netns: Option<&NetnsGuard>,
    ) -> Result<std::process::ExitStatus> {
        if !cfg!(target_os = "linux") {
            bail!("gvisor runtime requires Linux");
        }
        if Command::new("runsc").arg("--version").output().is_err() {
            bail!("runsc not found on PATH — install gVisor or use --runtime local");
        }

        // OCI bundle: rootfs = merged overlay; config.json per OCI runtime spec.
        let bundle = self.dir.join("gvbundle");
        fs::create_dir_all(&bundle)?;
        fs::create_dir_all(self.dir.join("gvstate"))?;
        // runsc's gofer does not follow a symlinked rootfs, so point
        // root.path at the merged overlay directly (absolute path).
        let rootfs_path = self.dir.join("merged");
        let cid = format!("{}-{}", self.id, uuidish());
        let mut proc_args: Vec<String> = vec![program.to_string()];
        proc_args.extend(args.iter().cloned());
        let mut env_map = std::collections::BTreeMap::new();
        for (k, v) in std::env::vars() {
            env_map.insert(k, v);
        }
        for (k, v) in env {
            env_map.insert(k.clone(), v.clone());
        }
        if let Some(guard) = netns {
            // Inside the veth netns the only reachable host address is the
            // gateway — point proxy vars there, overriding any inherited
            // host proxy settings (127.0.0.1 would be the container's own
            // loopback).
            if let Some(port) = guard.proxy_port() {
                let url = format!("http://{HOST_VETH_IP}:{port}");
                for k in ["HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy"] {
                    env_map.insert(k.to_string(), url.clone());
                }
            }
        }
        let env_json: Vec<String> = env_map
            .into_iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        // v1 rootfs story: when `lower/` is empty the merged view has no
        // userland, so bind-mount the host's binary dirs + resolver read-only.
        // With a real rootfs image (`--rootfs`, phase-2c) the image provides
        // the userland and no host binds are added. Writes land in the
        // overlay upper either way (ADR-004).
        const BINDS: &[(&str, &str, bool)] = &[
            ("/usr", "/usr", true),
            ("/lib", "/lib", true),
            ("/lib64", "/lib64", true),
            ("/bin", "/bin", true),
            ("/sbin", "/sbin", true),
            ("/etc/resolv.conf", "/etc/resolv.conf", false),
        ];
        let merged = self.dir.join("merged");
        let mut bind_mounts = Vec::new();
        // Real rootfs image supplies the userland — host binds only for the
        // empty-lower v1 stopgap.
        if !self.has_rootfs() {
            for (dest, src, is_dir) in BINDS {
                let dest_path = merged.join(dest.trim_start_matches('/'));
                if *is_dir {
                    fs::create_dir_all(&dest_path)?;
                } else {
                    fs::create_dir_all(dest_path.parent().unwrap_or(&merged))?;
                    if !dest_path.exists() {
                        fs::write(&dest_path, b"")?;
                    }
                }
                if Path::new(src).exists() {
                    bind_mounts.push(serde_json::json!({
                        "destination": dest,
                        "type": "bind",
                        "source": src,
                        "options": ["rbind", "ro", "nosuid", "nodev"]
                    }));
                }
            }
        }

        let mut mounts = vec![
            serde_json::json!({"destination": "/proc", "type": "proc", "source": "proc"}),
            serde_json::json!({"destination": "/dev", "type": "tmpfs", "source": "tmpfs",
                 "options": ["nosuid", "strictatime", "mode=755", "size=65536k"]}),
            serde_json::json!({"destination": "/dev/pts", "type": "devpts",
                 "source": "devpts", "options": ["nosuid", "noexec", "newinstance", "ptmxmode=0666", "mode=0620"]}),
            serde_json::json!({"destination": "/dev/shm", "type": "tmpfs", "source": "shm",
                 "options": ["nosuid", "noexec", "nodev", "mode=1777", "size=65536k"]}),
            serde_json::json!({"destination": "/dev/mqueue", "type": "mqueue", "source": "mqueue",
                 "options": ["nosuid", "noexec", "nodev"]}),
            serde_json::json!({"destination": "/sys", "type": "sysfs", "source": "sysfs",
                 "options": ["nosuid", "noexec", "nodev", "ro"]}),
        ];
        mounts.extend(bind_mounts);
        let config = serde_json::json!({
            "ociVersion": "1.0.2",
            "process": {
                "terminal": false,
                "user": {"uid": 0, "gid": 0},
                "args": proc_args,
                "env": env_json,
                "cwd": "/",
                "capabilities": {
                    "bounding": [], "effective": [], "inheritable": [],
                    "permitted": [], "ambient": []
                },
                "rlimits": [{"type": "RLIMIT_NOFILE", "hard": 1024, "soft": 1024}]
            },
            "root": {"path": rootfs_path.to_string_lossy(), "readonly": false},
            "hostname": "runvault",
            "mounts": mounts,
            "linux": {
                "resources": {"devices": [{"allow": false, "access": "rwm"}]},
                "namespaces": ({
                    let mut ns = vec![
                        serde_json::json!({"type": "pid"}),
                        serde_json::json!({"type": "ipc"}),
                        serde_json::json!({"type": "uts"}),
                        serde_json::json!({"type": "mount"}),
                    ];
                    // With --network=host runsc serves sockets through the
                    // process netns (our veth netns) — no inner netns.
                    if netns.is_none() {
                        ns.insert(1, serde_json::json!({"type": "network"}));
                    }
                    ns
                }),
                "maskedPaths": [
                    "/proc/acpi", "/proc/asound", "/proc/kcore", "/proc/keys",
                    "/proc/latency_stats", "/proc/timer_list", "/proc/timer_stats",
                    "/proc/sched_debug", "/proc/scsi", "/sys/firmware",
                    "/sys/devices/virtual/powercap"
                ],
                "readonlyPaths": [
                    "/proc/bus", "/proc/fs", "/proc/irq", "/proc/sys",
                    "/proc/sysrq-trigger"
                ]
            }
        });
        fs::write(
            bundle.join("config.json"),
            serde_json::to_string_pretty(&config)?,
        )?;

        // runsc run = create+start+wait; propagates the container exit code.
        // --overlay2=none: gVisor's rootfs tmpfs overlay is on by default and
        // would discard rootfs writes on exit — we need them to land in the
        // sandbox's overlay upper so snapshot/rollback semantics hold.
        // With a netns guard, runsc executes inside the veth netns with
        // --network=host so the container's only interface is veth_s.
        // nsenter (not `ip netns exec`) joins *only* the network namespace:
        // `ip netns exec` also enters a fresh mount namespace where
        // /sys/fs/cgroup is unmounted, which breaks runsc's cgroup setup.
        let mut cmd = if let Some(guard) = netns {
            let net_arg = format!("--net=/var/run/netns/{}", guard.name());
            let mut c = Command::new("nsenter");
            c.args([net_arg.as_str(), "runsc"])
                .args(["--network=host", "--overlay2=none"])
                .arg("--root")
                .arg(self.dir.join("gvstate"))
                .arg("run")
                .arg("--bundle")
                .arg(&bundle)
                .arg(&cid);
            c
        } else {
            let mut c = Command::new("runsc");
            c.arg("--overlay2=none")
                .arg("--root")
                .arg(self.dir.join("gvstate"))
                .arg("run")
                .arg("--bundle")
                .arg(&bundle)
                .arg(&cid);
            c
        };
        let status = cmd.status().with_context(|| format!("runsc run {cid}"))?;
        // Best-effort cleanup of the container state.
        let _ = Command::new("runsc")
            .arg("--root")
            .arg(self.dir.join("gvstate"))
            .arg("delete")
            .arg("--force")
            .arg(&cid)
            .status();
        Ok(status)
    }

    /// Like `exec` but with extra environment variables (e.g. proxy egress).
    pub fn exec_env(
        &self,
        program: &str,
        args: &[String],
        env: &[(String, String)],
    ) -> Result<std::process::ExitStatus> {
        let mut cmd = Command::new(program);
        cmd.args(args)
            .current_dir(self.dir.join("merged"))
            .envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        cmd.status().with_context(|| format!("exec {program}"))
    }

    /// Run in a dedicated network namespace + veth pair with **no NAT or
    /// forwarding** — the sandbox's only reachable host address is the veth
    /// gateway (10.77.0.1). With `egress` set, proxy env vars point at that
    /// gateway; an agent that ignores them has no route off-host at all
    /// (fail-closed, no iptables redirect required). iptables INPUT rules
    /// additionally restrict the veth to the proxy port only (best-effort —
    /// warns and continues if iptables is unavailable).
    ///
    /// Linux only; needs CAP_NET_ADMIN (root or `sudo`). Namespace is created
    /// per-exec and destroyed on exit.
    pub fn exec_netns(
        &self,
        program: &str,
        args: &[String],
        env: &[(String, String)],
        egress: Option<&str>,
    ) -> Result<std::process::ExitStatus> {
        if !cfg!(target_os = "linux") {
            bail!("exec_netns requires Linux");
        }
        for tool in ["ip", "unshare"] {
            if Command::new(tool).arg("--version").output().is_err() {
                bail!("{tool} not found — netns exec needs iproute2");
            }
        }

        let guard = NetnsGuard::setup(egress)?;
        let ns = guard.name().to_string();

        // Env: minimal, no inherited host proxy vars. Proxy vars (when
        // egress) point at the veth gateway — the only reachable host addr.
        let mut full_env: Vec<(String, String)> = vec![
            (
                "PATH".into(),
                "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin".into(),
            ),
            ("HOME".into(), "/".into()),
        ];
        full_env.extend(env.iter().cloned());
        if let Some(port) = guard.proxy_port() {
            let url = format!("http://{HOST_VETH_IP}:{port}");
            for k in ["HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy"] {
                full_env.push((k.into(), url.clone()));
            }
        }

        let mut cmd = Command::new("ip");
        cmd.args(["netns", "exec", &ns, "unshare"])
            .args([
                "-Urm",
                "--fork",
                "--pid",
                "--mount-proc",
                "--kill-child",
                "--",
            ])
            .arg(program)
            .args(args)
            .current_dir(self.dir.join("merged"))
            .env_clear()
            .envs(full_env.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        let status = cmd
            .status()
            .with_context(|| format!("netns exec {program}"));
        // guard drops here: iptables rules removed, netns deleted.
        status
    }

    /// Run a command in user+mount+pid namespaces (`unshare -Urm --fork
    /// --pid --mount-proc`). Writes still land in the same overlay upper —
    /// CoW semantics preserved. Not a VM; kernel-shared. Linux only.
    pub fn exec_isolated(
        &self,
        program: &str,
        args: &[String],
        env: &[(String, String)],
    ) -> Result<std::process::ExitStatus> {
        if !cfg!(target_os = "linux") {
            bail!("exec_isolated requires Linux user namespaces");
        }
        let mut cmd = Command::new("unshare");
        cmd.args([
            "-Urm", // user+mount ns, map root
            "--fork",
            "--pid",
            "--mount-proc",
            "--kill-child",
        ])
        .arg(program)
        .args(args)
        .current_dir(self.dir.join("merged"))
        .envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        cmd.status()
            .with_context(|| format!("exec_isolated {program}"))
    }

    /// Remove forensic `snaps/discarded-*` dirs left by rollbacks.
    /// Returns bytes freed.
    pub fn gc(&self) -> Result<u64> {
        let snaps = self.dir.join("snaps");
        let mut freed = 0u64;
        if !snaps.is_dir() {
            return Ok(0);
        }
        for e in fs::read_dir(&snaps)? {
            let e = e?;
            if e.file_name().to_string_lossy().starts_with("discarded-") {
                freed += dir_size(&e.path())?;
                fs::remove_dir_all(e.path())?;
            }
        }
        Ok(freed)
    }

    fn next_seq(&self) -> Result<u64> {
        Ok(self.snapshots()?.last().map(|m| m.seq + 1).unwrap_or(1))
    }
}

/// Host-side address of the per-exec veth pair (see `exec_netns`).
const HOST_VETH_IP: &str = "10.77.0.1";
const SB_VETH_IP: &str = "10.77.0.2";

/// Per-exec network namespace + veth pair with **no NAT or forwarding** —
/// the sandbox's only reachable host address is the veth gateway
/// (10.77.0.1). iptables INPUT rules restrict the veth to the proxy port
/// only (best-effort — warns and continues if iptables is unavailable).
/// Linux only; needs CAP_NET_ADMIN. Namespace is created per-exec and
/// destroyed on drop.
struct NetnsGuard {
    ns: String,
    veth_h: String,
    port: Option<String>,
}

impl NetnsGuard {
    fn setup(egress: Option<&str>) -> Result<Self> {
        if !cfg!(target_os = "linux") {
            bail!("netns exec requires Linux");
        }
        if Command::new("ip").arg("--version").output().is_err() {
            bail!("ip not found — netns exec needs iproute2");
        }

        // IFNAMSIZ is 16 bytes incl. NUL — keep names <=15 chars.
        let suffix = format!("{:08x}", (nanos() & 0xFFFF_FFFF) as u32);
        let ns = format!("rv{suffix}");
        let veth_h = format!("rvh{suffix}");
        let veth_s = format!("rvs{suffix}");

        let ip = |args: &[&str]| -> Result<()> {
            let st = Command::new("ip").args(args).status()?;
            if !st.success() {
                bail!("ip {} exited {st}", args.join(" "));
            }
            Ok(())
        };

        ip(&["netns", "add", &ns])?;
        let guard = Self {
            ns,
            veth_h,
            port: egress.and_then(|p| {
                p.rsplit(':')
                    .next()
                    .filter(|port| port.len() <= 5)
                    .map(str::to_string)
            }),
        };
        let setup = (|| -> Result<()> {
            ip(&[
                "link",
                "add",
                &guard.veth_h,
                "type",
                "veth",
                "peer",
                "name",
                &veth_s,
            ])?;
            ip(&["link", "set", &veth_s, "netns", &guard.ns])?;
            ip(&[
                "addr",
                "add",
                &format!("{HOST_VETH_IP}/30"),
                "dev",
                &guard.veth_h,
            ])?;
            ip(&["link", "set", &guard.veth_h, "up"])?;
            ip(&[
                "-n",
                &guard.ns,
                "addr",
                "add",
                &format!("{SB_VETH_IP}/30"),
                "dev",
                &veth_s,
            ])?;
            ip(&["-n", &guard.ns, "link", "set", &veth_s, "up"])?;
            ip(&["-n", &guard.ns, "link", "set", "lo", "up"])?;
            Ok(())
        })();
        if let Err(e) = setup {
            drop(guard);
            return Err(e);
        }

        // Best-effort host firewall: only the proxy port is reachable via
        // the veth; everything else from the sandbox is dropped.
        if let Some(port) = &guard.port {
            for rule in [
                vec![
                    "-A",
                    "INPUT",
                    "-i",
                    guard.veth_h.as_str(),
                    "-p",
                    "tcp",
                    "--dport",
                    port.as_str(),
                    "-j",
                    "ACCEPT",
                ],
                vec!["-A", "INPUT", "-i", guard.veth_h.as_str(), "-j", "DROP"],
            ] {
                let _ = Command::new("iptables").args(&rule).status();
            }
        } else {
            let _ = Command::new("iptables")
                .args(["-A", "INPUT", "-i", &guard.veth_h, "-j", "DROP"])
                .status();
        }

        Ok(guard)
    }

    fn name(&self) -> &str {
        &self.ns
    }

    /// Proxy port parsed from the `--proxy` listen address, if valid.
    fn proxy_port(&self) -> Option<&str> {
        self.port.as_deref()
    }
}

impl Drop for NetnsGuard {
    fn drop(&mut self) {
        // Remove iptables rules, then the netns (veth pair dies with it).
        if let Some(port) = &self.port {
            let _ = Command::new("iptables")
                .args([
                    "-D",
                    "INPUT",
                    "-i",
                    self.veth_h.as_str(),
                    "-p",
                    "tcp",
                    "--dport",
                    port.as_str(),
                    "-j",
                    "ACCEPT",
                ])
                .status();
        }
        let _ = Command::new("iptables")
            .args(["-D", "INPUT", "-i", &self.veth_h, "-j", "DROP"])
            .status();
        let _ = Command::new("ip").args(["netns", "del", &self.ns]).status();
    }
}

fn dir_size(path: &Path) -> Result<u64> {
    let mut total = 0u64;
    if path.is_dir() {
        for e in fs::read_dir(path)? {
            let e = e?;
            let p = e.path();
            if p.is_dir() {
                total += dir_size(&p)?;
            } else {
                total += e.metadata()?.len();
            }
        }
    }
    Ok(total)
}

/// Seed `lower/` from a rootfs source: a directory (copied recursively,
/// symlinks preserved via `cp -a`), a tarball (`tar -xf`, compression
/// auto-detected), or an `https?://` URL to a tarball (fetched with curl —
/// the user supplies the source explicitly, same trust as a local file).
/// Runs before the overlay mounts.
fn populate_lower(lower: &Path, src: &Path) -> Result<()> {
    let src_str = src.to_string_lossy();
    if src_str.starts_with("http://") || src_str.starts_with("https://") {
        return populate_lower_url(lower, &src_str);
    }
    if !src.exists() {
        bail!("rootfs source {} does not exist", src.display());
    }
    if src.is_dir() {
        let status = Command::new("cp")
            .args(["-a"])
            .arg(format!("{}/.", src.display()))
            .arg(lower)
            .status()
            .context("cp -a rootfs")?;
        if !status.success() {
            bail!("cp -a rootfs exited {status}");
        }
    } else {
        // Tarball: let system tar auto-detect compression (gz/bz2/xz/zstd).
        let status = Command::new("tar")
            .args(["-xf"])
            .arg(src)
            .arg("-C")
            .arg(lower)
            .status()
            .context("tar -xf rootfs")?;
        if !status.success() {
            bail!("tar -xf rootfs exited {status}");
        }
    }
    if lower.read_dir()?.next().is_none() {
        bail!("rootfs source {} produced an empty lower/", src.display());
    }
    Ok(())
}

/// Fetch a rootfs tarball over HTTPS and extract it into `lower/`.
/// The tarball is deleted after extraction — `lower/` is the artifact.
fn populate_lower_url(lower: &Path, url: &str) -> Result<()> {
    let staging = lower
        .parent()
        .map(|p| p.join("rootfs-download.tar"))
        .context("rootfs staging path")?;
    let status = Command::new("curl")
        .args([
            "-fSL",
            "--proto",
            "=http,https",
            "--proto-redir",
            "=http,https",
            "-o",
        ])
        .arg(&staging)
        .arg(url)
        .status()
        .context("curl rootfs download")?;
    if !status.success() {
        let _ = fs::remove_file(&staging);
        bail!("curl rootfs download exited {status}");
    }
    let result = (|| -> Result<()> {
        let status = Command::new("tar")
            .args(["-xf"])
            .arg(&staging)
            .arg("-C")
            .arg(lower)
            .status()
            .context("tar -xf downloaded rootfs")?;
        if !status.success() {
            bail!("tar -xf downloaded rootfs exited {status}");
        }
        if lower.read_dir()?.next().is_none() {
            bail!("downloaded rootfs produced an empty lower/");
        }
        Ok(())
    })();
    let _ = fs::remove_file(&staging);
    result
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn uuidish() -> String {
    format!("{:08x}", nanos() as u32)
}
