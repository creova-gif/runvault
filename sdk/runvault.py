"""RunVault Python SDK — thin wrapper over the `runvault` CLI.

Sandboxes support three isolation tiers (Linux): OverlayFS copy-on-write
snapshots/rollback, gVisor (`runtime="gvisor"`) OCI exec, and fail-closed
network namespaces (`netns=True`, optionally with `egress=True` proxy
variables). Filesystem snapshots work on any platform; the stronger tiers
require Linux. Requires the `runvault` binary on PATH.

Usage:
    from runvault import Sandbox
    sb = Sandbox.create("my-task")
    sb.exec(["python", "train.py"], runtime="gvisor", netns=True)
    sb.snapshot("before-eval")
    sb.exec(["python", "train.py", "--more-data"])
    sb.rollback(1)   # restore snapshot seq 1
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path
from typing import List, Optional


class Sandbox:
    def __init__(self, sandbox_id: str) -> None:
        self.id = sandbox_id

    @staticmethod
    def _run(args: List[str]) -> subprocess.CompletedProcess:
        return subprocess.run(["runvault", *args], check=True, capture_output=True, text=True)

    @classmethod
    def create(cls, label: str = "", rootfs: Optional[str] = None) -> "Sandbox":
        args = ["sandbox", "create", "--label", label]
        if rootfs:
            args += ["--rootfs", rootfs]
        out = cls._run(args)
        return cls(out.stdout.strip())

    @classmethod
    def list(cls) -> List[str]:
        out = cls._run(["sandbox", "list"])
        return [l for l in out.stdout.splitlines() if l.strip()]

    @classmethod
    def open(cls, sandbox_id: str) -> "Sandbox":
        return cls(sandbox_id)

    def snapshot(self, label: str = "") -> int:
        out = self._run(["sandbox", "snapshot", self.id, "--label", label])
        # "snapshot seq=N label=..."
        for tok in out.stdout.split():
            if tok.startswith("seq="):
                return int(tok.split("=", 1)[1])
        raise RuntimeError(f"could not parse snapshot output: {out.stdout!r}")

    def rollback(self, seq: int) -> None:
        self._run(["sandbox", "rollback", self.id, str(seq)])

    def snapshots(self) -> List[dict]:
        out = self._run(["sandbox", "snapshots", self.id])
        return [{"seq": int(l.split()[0].lstrip("#"))} for l in out.stdout.splitlines() if l.strip()]

    def exec(
        self,
        argv: List[str],
        check: bool = True,
        isolate: bool = False,
        runtime: str = "local",
        egress: bool = False,
        netns: bool = False,
        proxy: str = "127.0.0.1:8787",
    ) -> subprocess.CompletedProcess:
        args = ["runvault", "sandbox", "exec", self.id]
        if isolate:
            args.append("--isolate")
        if runtime != "local":
            args += ["--runtime", runtime]
        if egress:
            args += ["--egress", "--proxy", proxy]
        if netns:
            args.append("--netns")
        args += argv
        return subprocess.run(args, check=check)

    def gc(self) -> int:
        out = self._run(["sandbox", "gc", self.id])
        # "freed N bytes of discarded uppers"
        for tok in out.stdout.split():
            if tok.isdigit():
                return int(tok)
        return 0
