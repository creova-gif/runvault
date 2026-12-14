//! runvault — zero-secret credential broker CLI.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use runvault_engine::policy::EgressPolicy;
use runvault_engine::proxy::{self, ProxyState};
use runvault_engine::receipts::{self, Tape};
use runvault_engine::vault::Vault;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Parser)]
#[command(
    name = "runvault",
    version,
    about = "Zero-secret egress credential broker for AI agents"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Initialize ~/.runvault (CA + dirs). Prints agent env setup hints.
    Init,
    /// Manage the encrypted credential vault.
    Vault {
        #[command(subcommand)]
        cmd: VaultCmd,
    },
    /// Run the egress broker proxy.
    Proxy {
        #[arg(long, default_value = "127.0.0.1:8787")]
        listen: SocketAddr,
        #[arg(long, default_value = "policy.yaml")]
        policy: PathBuf,
    },
    /// Verify the broker actually intercepts this agent's egress.
    Doctor,
    /// Stream redacted broker activity (tail the tape).
    Logs {
        #[arg(long)]
        follow: bool,
        #[arg(long, default_value = "50")]
        tail: usize,
    },
    /// Dry-run a request against the policy without sending it.
    Simulate {
        #[arg(long)]
        method: String,
        #[arg(long)]
        url: String,
        #[arg(long, default_value = "policy.yaml")]
        policy: PathBuf,
    },
    /// List credential scopes an agent can request via vault:// URIs.
    Caps {
        #[arg(long, default_value = "policy.yaml")]
        policy: PathBuf,
    },
    /// Replay the recorded tape as a scripted demo.
    Demo,
    /// Verify the hash-chained audit tape.
    Receipt {
        #[command(subcommand)]
        cmd: ReceiptCmd,
    },
    /// Phase-2a: OverlayFS copy-on-write sandbox filesystem (ADR-003).
    /// Filesystem snapshots only — not yet a process/VM isolation boundary.
    Sandbox {
        #[command(subcommand)]
        cmd: SandboxCmd,
    },
}

#[derive(Subcommand)]
enum VaultCmd {
    Init,
    Set {
        key: String,
        #[arg(long)]
        secret: Option<String>,
    },
    Get {
        key: String,
    },
    List,
    Delete {
        key: String,
    },
}

#[derive(Subcommand)]
enum ReceiptCmd {
    /// Verify tape chain integrity.
    Verify {
        #[arg(long)]
        tape: Option<PathBuf>,
    },
    /// Print the last N receipts.
    Tail {
        #[arg(long, default_value = "20")]
        n: usize,
    },
}

#[derive(Subcommand)]
enum SandboxCmd {
    /// Create a sandbox and mount its overlay filesystem.
    /// --rootfs seeds the read-only lower layer from a directory, tarball,
    /// or https?:// tarball URL (phase-2c, ADR-004) — gives the sandbox a
    /// real userland. URLs are fetched with curl; verify the source yourself.
    Create {
        #[arg(long, default_value = "")]
        label: String,
        #[arg(long)]
        rootfs: Option<PathBuf>,
    },
    /// List sandboxes under ~/.runvault/sandboxes.
    List,
    /// Snapshot a sandbox's filesystem (O(1) upper-dir rotation).
    Snapshot {
        id: String,
        #[arg(long, default_value = "")]
        label: String,
    },
    /// Roll back a sandbox to a snapshot seq, discarding later writes.
    Rollback { id: String, seq: u64 },
    /// List snapshots for a sandbox.
    Snapshots { id: String },
    /// Run a command inside the sandbox's merged filesystem.
    /// --isolate adds Linux user/mount/pid namespace isolation (phase-2b).
    /// --egress points the command's proxy env vars at `runvault proxy`
    /// (broker must already be running on --proxy, default 127.0.0.1:8787).
    /// With --netns the proxy must listen on a non-loopback address
    /// (e.g. `runvault proxy --listen 0.0.0.0:8787`) to be reachable via
    /// the veth gateway.
    Exec {
        id: String,
        #[arg(long)]
        isolate: bool,
        /// Isolation runtime tier (ADR-004). `local` = namespaces.
        #[arg(long)]
        runtime: Option<String>,
        #[arg(long)]
        egress: bool,
        /// Run in a dedicated netns+veth with no NAT — the only reachable
        /// host address is the veth gateway (Linux, needs root). With
        /// --egress, proxy env vars point at the gateway; without it the
        /// sandbox is fully offline. Env-var bypass is impossible: there is
        /// simply no route off-host. Works with the local exec path and
        /// --runtime gvisor (runsc --network=host inside the netns).
        #[arg(long)]
        netns: bool,
        #[arg(long, default_value = "127.0.0.1:8787")]
        proxy: String,
        #[arg(trailing_var_arg = true, required = true)]
        cmd: Vec<String>,
    },
    /// Garbage-collect discarded rollback uppers for a sandbox.
    Gc { id: String },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "runvault=info".into()),
        )
        .init();
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Init => cmd_init(),
        Cmd::Vault { cmd } => cmd_vault(cmd),
        Cmd::Proxy { listen, policy } => cmd_proxy(listen, policy).await,
        Cmd::Doctor => cmd_doctor(),
        Cmd::Logs { follow, tail } => cmd_logs(follow, tail),
        Cmd::Simulate {
            method,
            url,
            policy,
        } => cmd_simulate(&method, &url, policy.as_path()),
        Cmd::Caps { policy } => cmd_caps(policy.as_path()),
        Cmd::Demo => cmd_demo(),
        Cmd::Receipt { cmd } => cmd_receipt(cmd),
        Cmd::Sandbox { cmd } => cmd_sandbox(cmd),
    }
}

fn rv_root() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".runvault")
}

fn cmd_sandbox(cmd: SandboxCmd) -> Result<()> {
    use runvault_runtime::sandbox::Sandbox;
    let root = rv_root();
    match cmd {
        SandboxCmd::Create { label, rootfs } => {
            let sb = Sandbox::create_with_rootfs(&root, &label, rootfs.as_deref())
                .context("sandbox create (needs overlayfs; try `unshare -rm runvault ...`)")?;
            println!("{}", sb.id);
        }
        SandboxCmd::List => {
            for id in Sandbox::list(&root)? {
                println!("{id}");
            }
        }
        SandboxCmd::Snapshot { id, label } => {
            let sb = Sandbox::open(&root, &id)?;
            let meta = sb.snapshot(&label)?;
            println!("snapshot seq={} label={:?}", meta.seq, meta.label);
        }
        SandboxCmd::Rollback { id, seq } => {
            let sb = Sandbox::open(&root, &id)?;
            sb.rollback(seq)?;
            println!("rolled back {id} to snapshot {seq}");
        }
        SandboxCmd::Snapshots { id } => {
            let sb = Sandbox::open(&root, &id)?;
            for m in sb.snapshots()? {
                println!("#{} {} {}", m.seq, m.unix_ts, m.label);
            }
        }
        SandboxCmd::Exec {
            id,
            isolate,
            runtime,
            egress,
            netns,
            proxy,
            cmd,
        } => {
            let sb = Sandbox::open(&root, &id)?;
            let (prog, args) = cmd.split_first().context("empty command")?;
            // netns sets its own proxy vars pointing at the veth gateway —
            // don't also inject the host-loopback ones.
            let env = if egress && !netns {
                vec![
                    ("HTTPS_PROXY".to_string(), format!("http://{proxy}")),
                    ("HTTP_PROXY".to_string(), format!("http://{proxy}")),
                    (
                        "SSL_CERT_FILE".to_string(),
                        rv_root()
                            .join("ca")
                            .join("ca.pem")
                            .to_string_lossy()
                            .into_owned(),
                    ),
                ]
            } else if netns {
                vec![(
                    "SSL_CERT_FILE".to_string(),
                    rv_root()
                        .join("ca")
                        .join("ca.pem")
                        .to_string_lossy()
                        .into_owned(),
                )]
            } else {
                vec![]
            };
            let status = if netns {
                match runtime.as_deref() {
                    Some("gvisor") => {
                        sb.exec_gvisor_netns(prog, args, &env, egress.then_some(proxy.as_str()))?
                    }
                    Some(rt) => anyhow::bail!(
                        "--netns is only supported with the local exec path or --runtime gvisor (got {rt:?})"
                    ),
                    None => sb.exec_netns(prog, args, &env, egress.then_some(proxy.as_str()))?,
                }
            } else {
                match runtime.as_deref() {
                    Some(rt) => sb.exec_tiered(rt, prog, args, &env)?,
                    None if isolate => sb.exec_tiered("local", prog, args, &env)?,
                    None => sb.exec_env(prog, args, &env)?,
                }
            };
            std::process::exit(status.code().unwrap_or(1));
        }
        SandboxCmd::Gc { id } => {
            let sb = Sandbox::open(&root, &id)?;
            let freed = sb.gc()?;
            println!("freed {} bytes of discarded uppers", freed);
        }
    }
    Ok(())
}

fn cmd_init() -> Result<()> {
    let dir = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let rv = dir.join(".runvault");
    std::fs::create_dir_all(rv.join("ca"))?;
    let (cert, _) = runvault_engine::ca::ensure_ca()?;
    println!("runvault initialized at {}", rv.display());
    println!("Tenant CA: {}", rv.join("ca").join("ca.pem").display());
    println!("CA cert ({} bytes) generated.", cert.len());
    println!();
    println!("Point your agent at the broker:");
    println!("  export HTTPS_PROXY=http://127.0.0.1:8787");
    println!("  export HTTP_PROXY=http://127.0.0.1:8787");
    println!(
        "  export SSL_CERT_FILE={}",
        rv.join("ca").join("ca.pem").display()
    );
    println!("  export REQUESTS_CA_BUNDLE=$SSL_CERT_FILE   # python/pip");
    println!("  export NODE_EXTRA_CA_CERTS=$SSL_CERT_FILE  # node");
    println!("Then: runvault doctor");
    Ok(())
}

fn cmd_vault(cmd: VaultCmd) -> Result<()> {
    match cmd {
        VaultCmd::Init => {
            let pubkey = Vault::init()?;
            println!("vault initialized; public key: {pubkey}");
            Ok(())
        }
        VaultCmd::Set { key, secret } => {
            let secret = match secret {
                Some(s) => s,
                None => {
                    print!("secret for {key}: ");
                    use std::io::Write;
                    std::io::stdout().flush()?;
                    let mut line = String::new();
                    std::io::stdin().read_line(&mut line)?;
                    line.trim_end().to_string()
                }
            };
            let mut v = Vault::open()?;
            v.set(&key, &secret)?;
            println!("set {key}");
            Ok(())
        }
        VaultCmd::Get { key } => {
            let v = Vault::open()?;
            match v.get(&key) {
                Some(s) => {
                    // Printing secrets is allowed only via explicit `get`;
                    // agents should never hold vault keys.
                    println!("{s}");
                    Ok(())
                }
                None => anyhow::bail!("no such key: {key}"),
            }
        }
        VaultCmd::List => {
            let v = Vault::open()?;
            for k in v.keys() {
                println!("{k}");
            }
            Ok(())
        }
        VaultCmd::Delete { key } => {
            let mut v = Vault::open()?;
            if v.delete(&key)? {
                println!("deleted {key}");
            } else {
                println!("no such key: {key}");
            }
            Ok(())
        }
    }
}

async fn cmd_proxy(listen: SocketAddr, policy_path: PathBuf) -> Result<()> {
    let policy = if policy_path.exists() {
        EgressPolicy::load_yaml(&policy_path)?
    } else {
        anyhow::bail!("policy file not found: {}", policy_path.display());
    };
    let vault = Vault::open()?;
    let tape = Tape::open(receipts::default_tape_path())?;
    let state = Arc::new(ProxyState::new(policy, vault, tape)?);
    proxy::serve(listen, state).await
}

fn cmd_doctor() -> Result<()> {
    let mut ok = true;
    let mut check = |name: &str, pass: bool, hint: &str| {
        println!("{} {} {}", if pass { "PASS" } else { "FAIL" }, name, hint);
        if !pass {
            ok = false;
        }
    };

    let proxy = std::env::var("HTTPS_PROXY").or_else(|_| std::env::var("https_proxy"));
    check(
        "HTTPS_PROXY set",
        proxy.is_ok(),
        "export HTTPS_PROXY=http://127.0.0.1:8787",
    );

    let cafile = std::env::var("SSL_CERT_FILE").or_else(|_| std::env::var("REQUESTS_CA_BUNDLE"));
    let ca_ok = cafile
        .as_ref()
        .map(|p| std::path::Path::new(p).exists())
        .unwrap_or(false);
    check(
        "tenant CA visible to TLS stack",
        ca_ok,
        "export SSL_CERT_FILE=~/.runvault/ca/ca.pem (and REQUESTS_CA_BUNDLE/NODE_EXTRA_CA_CERTS)",
    );

    let ca_exists = runvault_engine::ca::ca_paths().0.exists();
    check("tenant CA generated", ca_exists, "run `runvault init`");

    let vault_exists = runvault_engine::vault::vault_path().exists();
    check(
        "credential vault exists",
        vault_exists,
        "run `runvault vault init`",
    );

    // Canary: try a brokered request through the proxy if it's up.
    if let Ok(proxy_url) = proxy {
        let canary = format!("{}/_runvault_canary", proxy_url.trim_end_matches('/'));
        // We only check TCP reachability here; full canary needs an HTTP client.
        let reachable = canary
            .trim_start_matches("http://")
            .split('/')
            .next()
            .and_then(|hp| hp.parse::<SocketAddr>().ok())
            .map(|addr| {
                std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(500))
                    .is_ok()
            })
            .unwrap_or(false);
        check("proxy reachable", reachable, "is `runvault proxy` running?");
    }

    // Informational: gVisor tier availability (ADR-004). Never fails doctor.
    let runsc = std::process::Command::new("runsc")
        .arg("--version")
        .output()
        .is_ok();
    println!(
        "info runsc (gvisor tier): {}",
        if runsc {
            "present"
        } else {
            "absent — `sandbox exec --runtime gvisor` unavailable"
        }
    );

    // Informational: netns egress needs the proxy reachable via the veth
    // gateway (10.77.0.1), i.e. bound to a non-loopback address.
    if cfg!(target_os = "linux") {
        println!(
            "info netns egress: for `sandbox exec --netns --egress`, run \
             `runvault proxy --listen 0.0.0.0:8787` (or bind 10.77.0.1 via \
             `ip addr add 10.77.0.1/32 dev lo` first) — loopback-only binds \
             are unreachable from the sandbox netns"
        );
    }

    if ok {
        println!("doctor: all checks passed");
        Ok(())
    } else {
        anyhow::bail!("doctor: some checks failed")
    }
}

fn cmd_logs(follow: bool, tail: usize) -> Result<()> {
    let path = receipts::default_tape_path();
    if !path.exists() {
        println!("no tape yet at {}", path.display());
        return Ok(());
    }
    let lines: Vec<String> = std::fs::read_to_string(&path)?
        .lines()
        .map(str::to_owned)
        .collect();
    let start = lines.len().saturating_sub(tail);
    for line in &lines[start..] {
        if let Ok(r) = serde_json::from_str::<receipts::EgressReceipt>(line) {
            println!(
                "{} {:<7} {:<6} {} {} -> {} ({})",
                r.ts,
                format!("{:?}", r.action).to_lowercase(),
                r.status,
                r.method,
                r.origin,
                r.path,
                r.scope.as_deref().unwrap_or("-"),
            );
        }
    }
    if follow {
        println!("-- following (Ctrl-C to stop) --");
        let mut offset = std::fs::metadata(&path)?.len();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let len = std::fs::metadata(&path)?.len();
            if len > offset {
                use std::io::{Read, Seek, SeekFrom};
                let mut f = std::fs::File::open(&path)?;
                f.seek(SeekFrom::Start(offset))?;
                let mut buf = String::new();
                f.read_to_string(&mut buf)?;
                offset = len;
                for line in buf.lines() {
                    if let Ok(r) = serde_json::from_str::<receipts::EgressReceipt>(line) {
                        println!(
                            "{} {:<7} {} {} -> {}",
                            r.ts,
                            format!("{:?}", r.action).to_lowercase(),
                            r.method,
                            r.origin,
                            r.path
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

fn cmd_simulate(method: &str, url: &str, policy_path: &Path) -> Result<()> {
    let policy = EgressPolicy::load_yaml(policy_path)?;
    let uri: hyper::Uri = url.parse()?;
    let scheme = uri.scheme_str().unwrap_or("https").to_string();
    let host = uri.host().context("URL has no host")?.to_string();
    let port = uri
        .port_u16()
        .unwrap_or(if scheme == "https" { 443 } else { 80 });
    let path = uri
        .path_and_query()
        .map(|p| p.as_str())
        .unwrap_or("/")
        .to_string();
    let origin = runvault_engine::policy::EgressRequest::origin_of(&scheme, &host, port);
    let req = runvault_engine::policy::EgressRequest {
        method: method.to_string(),
        scheme,
        host,
        port,
        origin: origin.clone(),
        path: path.clone(),
    };
    let verdict = policy.evaluate(&req, false);
    let scope = policy.matching_scope(&req).map(|s| s.name.clone());
    println!("{method} {url}");
    println!("  origin: {origin}");
    println!("  verdict: {verdict:?}");
    if let Some(s) = scope {
        println!("  scope:   vault://{s}");
    }
    Ok(())
}

fn cmd_caps(policy_path: &Path) -> Result<()> {
    let policy = EgressPolicy::load_yaml(policy_path)?;
    println!("available vault:// scopes:");
    for s in &policy.scopes {
        println!("  vault://{:<20} origins: {}", s.name, s.origins.join(", "));
    }
    if policy.scopes.is_empty() {
        println!("  (none configured)");
    }
    Ok(())
}

fn cmd_demo() -> Result<()> {
    println!("runvault demo — brokered egress walkthrough");
    println!();
    println!("1. init:      runvault init && runvault vault init");
    println!("2. store:     runvault vault set github_ro_token");
    println!("3. policy:    see policy.example.yaml — scope vault://github_ro -> api.github.com");
    println!("4. serve:     runvault proxy --policy policy.yaml");
    println!("5. agent env: export HTTPS_PROXY=http://127.0.0.1:8787 SSL_CERT_FILE=~/.runvault/ca/ca.pem");
    println!("6. observe:   runvault logs --follow   |   runvault receipt verify");
    println!("7. check:     runvault doctor");
    Ok(())
}

fn cmd_receipt(cmd: ReceiptCmd) -> Result<()> {
    match cmd {
        ReceiptCmd::Verify { tape } => {
            let path = tape.unwrap_or_else(receipts::default_tape_path);
            let (n, ok) = receipts::verify_tape(&path)?;
            println!(
                "tape: {} entries, chain {}",
                n,
                if ok { "VALID" } else { "BROKEN" }
            );
            if !ok {
                anyhow::bail!("receipt chain verification failed");
            }
            Ok(())
        }
        ReceiptCmd::Tail { n } => {
            let path = receipts::default_tape_path();
            let text = std::fs::read_to_string(&path)?;
            for line in text
                .lines()
                .rev()
                .take(n)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                if let Ok(r) = serde_json::from_str::<receipts::EgressReceipt>(line) {
                    println!(
                        "#{} {:?} {} {} -> {}",
                        r.seq, r.action, r.method, r.origin, r.path
                    );
                }
            }
            Ok(())
        }
    }
}
