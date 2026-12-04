//! E6g benchmark: sandbox start-path latency (ADR-003/004).
//! Measures: cold create, exec round-trip, snapshot+rollback restore.
//! Linux-only; run as root: `cargo run -p runvault-runtime --release --example start_bench`

use runvault_runtime::sandbox::Sandbox;
use std::time::Instant;

fn pct(v: &mut Vec<f64>, q: f64) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() - 1) as f64 * q) as usize]
}

fn main() -> anyhow::Result<()> {
    if !cfg!(target_os = "linux") {
        println!("start_bench is Linux-only (OverlayFS)");
        return Ok(());
    }
    let root = std::env::temp_dir().join(format!("rv-start-{}", std::process::id()));
    let mut cold = vec![];
    let mut exec_ms = vec![];
    let mut restore = vec![];

    const N: u32 = 30;
    for i in 0..N {
        let t = Instant::now();
        let sb = Sandbox::create(&root, &format!("b{i}"))?;
        cold.push(t.elapsed().as_secs_f64() * 1e3);
        let merged = sb.dir.join("merged");
        std::fs::write(merged.join("seed"), "x".repeat(1024))?;
        let snap = sb.snapshot("base")?;

        // exec round-trip (warm path proxy: process spawn + cwd)
        let t = Instant::now();
        let st = sb.exec("true", &[])?;
        assert!(st.success());
        exec_ms.push(t.elapsed().as_secs_f64() * 1e3);

        // warm-restore path: mutate, rollback to snapshot, exec again
        std::fs::write(merged.join("dirty"), "y".repeat(4096))?;
        let t = Instant::now();
        sb.rollback(snap.seq)?;
        let st = sb.exec("true", &[])?;
        assert!(st.success());
        restore.push(t.elapsed().as_secs_f64() * 1e3);

        // unmount before next create to avoid mount-table clutter
        let _ = std::process::Command::new("umount")
            .arg(sb.dir.join("merged"))
            .status();
    }

    println!(
        "cold create (mkdir+mount):   n={} p50={:.2}ms p95={:.2}ms",
        N,
        pct(&mut cold, 0.5),
        pct(&mut cold, 0.95)
    );
    println!(
        "warm exec (spawn+cwd):       n={} p50={:.2}ms p95={:.2}ms",
        N,
        pct(&mut exec_ms, 0.5),
        pct(&mut exec_ms, 0.95)
    );
    println!(
        "warm restore (snap+exec):    n={} p50={:.2}ms p95={:.2}ms",
        N,
        pct(&mut restore, 0.5),
        pct(&mut restore, 0.95)
    );
    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}
