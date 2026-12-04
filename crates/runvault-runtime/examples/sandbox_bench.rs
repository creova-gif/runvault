//! E6 benchmark: snapshot/rollback latency on real OverlayFS.
//! Linux-only; run inside a user+mount namespace: `unshare -rm cargo run -p runvault-runtime --example sandbox_bench`

use runvault_runtime::sandbox::Sandbox;
use std::time::Instant;

fn main() -> anyhow::Result<()> {
    if !cfg!(target_os = "linux") {
        println!("sandbox_bench is Linux-only (OverlayFS)");
        return Ok(());
    }
    let root = std::env::temp_dir().join(format!("rv-bench-{}", std::process::id()));
    let sb = Sandbox::create(&root, "bench")?;
    let merged = sb.dir.join("merged");
    std::fs::write(merged.join("seed"), "x".repeat(4096))?;

    // Warmup
    let w = sb.snapshot("warmup")?;
    sb.rollback(w.seq)?;

    const N: u32 = 50;
    let mut snap_ms = vec![];
    let mut roll_ms = vec![];
    for i in 0..N {
        std::fs::write(merged.join(format!("f{i}")), "y".repeat(1024))?;
        let t = Instant::now();
        let m = sb.snapshot(&format!("s{i}"))?;
        snap_ms.push(t.elapsed().as_secs_f64() * 1e3);
        let t = Instant::now();
        sb.rollback(m.seq)?;
        roll_ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    snap_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    roll_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p = |v: &[f64], q: f64| v[((v.len() - 1) as f64 * q) as usize];
    println!(
        "snapshots: n={} p50={:.2}ms p95={:.2}ms max={:.2}ms",
        N,
        p(&snap_ms, 0.5),
        p(&snap_ms, 0.95),
        snap_ms[N as usize - 1]
    );
    println!(
        "rollbacks: n={} p50={:.2}ms p95={:.2}ms max={:.2}ms",
        N,
        p(&roll_ms, 0.5),
        p(&roll_ms, 0.95),
        roll_ms[N as usize - 1]
    );
    // cleanup: unmount then remove tree
    let _ = std::process::Command::new("umount")
        .arg(sb.dir.join("merged"))
        .status();
    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}
