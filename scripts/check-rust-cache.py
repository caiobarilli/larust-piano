#!/usr/bin/env python3
"""Read-only, non-blocking Rust/Cargo cache advisory checker (ADR 0009).

Measures compiled artifacts in the current worktree against a 600 MB decimal SI
threshold (600,000,000 bytes), provides an accumulated view across local
worktrees of this repository without accessing sibling source code or sensitive
files, and reports CARGO_HOME (registry + git) and free disk space as machine
context.

Guarantees:
- Strictly read-only (never modifies or deletes any files).
- Strictly non-blocking in advisory mode (always exits 0, even on errors).
- Never follows symlinks or Windows NTFS junctions/reparse points outside
  authorized artifact directories.
- Explicitly labels COMPLETA, PARCIAL (>=), and INDISPONIVEL states.
- Zero external dependencies (Python 3.9+ standard library only).
"""

from __future__ import annotations

import argparse
import dataclasses
import json
import os
import shutil
import stat
import subprocess
import sys
import time
from pathlib import Path
from typing import Iterable

DEFAULT_THRESHOLD_BYTES = 600_000_000  # 600 MB decimal SI (ADR 0009)
DEFAULT_BUDGET_SECONDS = 2.0
DEFAULT_SUBPROCESS_TIMEOUT = 1.5
WORKSPACES = ("engine", "laravel")
DEADLINE_CHECK_INTERVAL = 256
FILE_ATTRIBUTE_REPARSE_POINT = getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x0400)


@dataclasses.dataclass
class ScanResult:
    path: str
    exists: bool = False
    bytes_total: int = 0
    files_counted: int = 0
    skipped_links: int = 0
    deduped_hardlinks: int = 0
    io_errors: int = 0
    timed_out: bool = False
    status: str = "COMPLETA"
    reasons: list[str] = dataclasses.field(default_factory=list)


@dataclasses.dataclass
class WorkspaceReport:
    name: str
    resolution_method: str  # "cargo-metadata" | "fallback"
    target_directory: str
    build_directory: str
    status: str
    reasons: list[str]
    scans: list[ScanResult]
    bytes_total: int


@dataclasses.dataclass
class SiblingWorktreeReport:
    path: str
    status: str
    reasons: list[str]
    scans: list[ScanResult]
    bytes_total: int


def norm_key(path: str | Path) -> str:
    """Return a canonical, case-normalized key for cross-platform path comparisons."""
    return os.path.normcase(os.path.realpath(str(path)))


def is_within_scope(candidate: str | Path, allowed_root: str | Path) -> bool:
    """Return True iff canonical candidate is equal to or inside allowed_root."""
    cand_norm = norm_key(candidate)
    root_norm = norm_key(allowed_root)
    try:
        return os.path.commonpath([cand_norm, root_norm]) == root_norm
    except ValueError:
        # Different drives on Windows.
        return False


def is_symlink_or_junction(
    path: str | Path, entry: os.DirEntry[str] | None = None
) -> bool:
    """Detect POSIX symlinks and Windows NTFS junctions / reparse points."""
    path_str = str(path)
    try:
        if entry is not None:
            if entry.is_symlink():
                return True
        elif os.path.islink(path_str):
            return True
    except OSError:
        return True

    isjunction_fn = getattr(os.path, "isjunction", None)
    if callable(isjunction_fn):
        try:
            if isjunction_fn(path_str):
                return True
        except OSError:
            return True

    try:
        st = entry.stat(follow_symlinks=False) if entry is not None else os.lstat(path_str)
    except OSError:
        return False

    if stat.S_ISLNK(st.st_mode):
        return True

    attrs = getattr(st, "st_file_attributes", 0)
    if attrs and (attrs & FILE_ATTRIBUTE_REPARSE_POINT):
        return True

    return False


def deduplicate_roots(roots: Iterable[Path]) -> list[Path]:
    """Remove duplicate and nested directory roots without following escaping links."""
    preserved_links: list[Path] = []
    canonical_items: list[tuple[str, Path]] = []

    for root in roots:
        if is_symlink_or_junction(root):
            preserved_links.append(root)
            continue
        canonical_items.append((norm_key(root), root))

    # Shortest canonical path first so parent directories precede nested ones.
    canonical_items.sort(key=lambda item: (len(item[0]), item[0]))
    accepted: list[tuple[str, Path]] = []
    for key, root in canonical_items:
        is_nested = False
        for existing_key, _ in accepted:
            try:
                if os.path.commonpath([key, existing_key]) == existing_key:
                    is_nested = True
                    break
            except ValueError:
                continue
        if not is_nested:
            accepted.append((key, root))

    return [root for _, root in accepted] + preserved_links


def scan_directory_tree(
    root: Path,
    seen_inodes: set[tuple[int, int]],
    deadline: float,
    allowed_scope: Path | None = None,
    check_root_link: bool = True,
) -> ScanResult:
    """Recursively sum st_size under root without following symlinks or junctions."""
    result = ScanResult(path=str(root))

    try:
        root_stat = os.lstat(root)
    except FileNotFoundError:
        result.exists = False
        return result
    except OSError as exc:
        result.exists = True
        result.status = "PARCIAL"
        result.io_errors += 1
        result.reasons.append(f"erro de acesso a raiz ({exc.__class__.__name__})")
        return result

    result.exists = True

    if check_root_link and is_symlink_or_junction(root):
        if allowed_scope is None or not is_within_scope(root, allowed_scope):
            result.status = "PARCIAL"
            result.skipped_links += 1
            result.reasons.append(
                "symlink/junction na raiz fora do escopo autorizado nao seguido"
            )
            return result

    if stat.S_ISREG(root_stat.st_mode):
        _accumulate_file_stat(root_stat, seen_inodes, result)
        return result

    if not stat.S_ISDIR(root_stat.st_mode):
        return result

    stack: list[str] = [str(root)]
    ticks = 0

    while stack:
        if time.monotonic() >= deadline:
            result.timed_out = True
            result.status = "PARCIAL"
            result.reasons.append("orcamento de tempo de varredura excedido")
            break

        current = stack.pop()
        try:
            with os.scandir(current) as it:
                for entry in it:
                    ticks += 1
                    if ticks % DEADLINE_CHECK_INTERVAL == 0 and time.monotonic() >= deadline:
                        result.timed_out = True
                        result.status = "PARCIAL"
                        result.reasons.append("orcamento de tempo de varredura excedido")
                        return result

                    try:
                        if is_symlink_or_junction(entry.path, entry):
                            result.skipped_links += 1
                            continue
                        if entry.is_dir(follow_symlinks=False):
                            stack.append(entry.path)
                        elif entry.is_file(follow_symlinks=False):
                            st = entry.stat(follow_symlinks=False)
                            _accumulate_file_stat(st, seen_inodes, result)
                    except (FileNotFoundError, PermissionError, OSError):
                        result.io_errors += 1
                        result.status = "PARCIAL"
        except (FileNotFoundError, PermissionError, OSError):
            result.io_errors += 1
            result.status = "PARCIAL"

    if result.io_errors > 0 and not any("E/S" in r for r in result.reasons):
        result.reasons.append(f"{result.io_errors} erro(s) transitorio(s) de E/S")

    return result


def _accumulate_file_stat(
    st: os.stat_result,
    seen_inodes: set[tuple[int, int]],
    result: ScanResult,
) -> None:
    if st.st_nlink > 1 and st.st_ino != 0:
        inode_key = (st.st_dev, st.st_ino)
        if inode_key in seen_inodes:
            result.deduped_hardlinks += 1
            return
        seen_inodes.add(inode_key)
    result.bytes_total += st.st_size
    result.files_counted += 1


def resolve_workspace_dirs(
    ws_dir: Path,
    timeout: float,
) -> tuple[str, list[Path], str, str, str, list[str]]:
    """Resolve effective target_directory and build_directory via cargo metadata.

    Falls back to <ws_dir>/target with explicit PARCIAL status if cargo metadata
    is unavailable, fails, or times out.
    """
    fallback_target = ws_dir / "target"
    cargo_bin = shutil.which("cargo")
    if cargo_bin is None:
        return (
            "fallback",
            [fallback_target],
            str(fallback_target),
            str(fallback_target),
            "PARCIAL",
            ["cargo indisponivel no PATH; usado fallback <workspace>/target"],
        )

    try:
        proc = subprocess.run(
            [cargo_bin, "metadata", "--no-deps", "--offline", "--format-version", "1"],
            cwd=str(ws_dir),
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
        )
    except subprocess.TimeoutExpired:
        return (
            "fallback",
            [fallback_target],
            str(fallback_target),
            str(fallback_target),
            "PARCIAL",
            [f"cargo metadata expirou ({timeout:.1f}s); usado fallback <workspace>/target"],
        )
    except OSError as exc:
        return (
            "fallback",
            [fallback_target],
            str(fallback_target),
            str(fallback_target),
            "PARCIAL",
            [f"falha ao invocar cargo ({exc.__class__.__name__}); usado fallback <workspace>/target"],
        )

    if proc.returncode != 0:
        return (
            "fallback",
            [fallback_target],
            str(fallback_target),
            str(fallback_target),
            "PARCIAL",
            [f"cargo metadata retornou codigo {proc.returncode}; usado fallback <workspace>/target"],
        )

    try:
        data = json.loads(proc.stdout)
        target_dir = data.get("target_directory")
        build_dir = data.get("build_directory") or target_dir
        if not target_dir:
            raise ValueError("target_directory ausente no JSON")
    except (ValueError, json.JSONDecodeError) as exc:
        return (
            "fallback",
            [fallback_target],
            str(fallback_target),
            str(fallback_target),
            "PARCIAL",
            [f"saida invalida de cargo metadata ({exc.__class__.__name__}); usado fallback"],
        )

    roots = deduplicate_roots([Path(target_dir), Path(build_dir)])
    return ("cargo-metadata", roots, str(target_dir), str(build_dir), "COMPLETA", [])


def parse_git_worktree_porcelain(output: str) -> list[dict[str, object]]:
    """Parse `git worktree list --porcelain` stanzas."""
    entries: list[dict[str, object]] = []
    current: dict[str, object] | None = None

    for raw_line in output.splitlines():
        line = raw_line.strip()
        if not line:
            if current is not None:
                entries.append(current)
                current = None
            continue
        if line.startswith("worktree "):
            if current is not None:
                entries.append(current)
            current = {
                "path": line[len("worktree ") :],
                "bare": False,
                "prunable": False,
            }
        elif current is not None:
            if line == "bare":
                current["bare"] = True
            elif line == "prunable" or line.startswith("prunable "):
                current["prunable"] = True

    if current is not None:
        entries.append(current)
    return entries


def discover_sibling_worktrees(
    repo_root: Path,
    timeout: float,
) -> tuple[str, list[dict[str, object]], list[str]]:
    """Discover sibling worktrees of this repo on the current machine."""
    git_bin = shutil.which("git")
    if git_bin is None:
        return ("INDISPONIVEL", [], ["git indisponivel no PATH"])

    try:
        proc = subprocess.run(
            [git_bin, "worktree", "list", "--porcelain"],
            cwd=str(repo_root),
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
        )
    except subprocess.TimeoutExpired:
        return ("INDISPONIVEL", [], [f"git worktree list expirou ({timeout:.1f}s)"])
    except OSError as exc:
        return ("INDISPONIVEL", [], [f"falha ao invocar git ({exc.__class__.__name__})"])

    if proc.returncode != 0:
        return ("INDISPONIVEL", [], [f"git worktree list retornou codigo {proc.returncode}"])

    parsed = parse_git_worktree_porcelain(proc.stdout)
    current_key = norm_key(repo_root)
    siblings: list[dict[str, object]] = []
    for entry in parsed:
        if entry.get("bare"):
            continue
        wt_path = str(entry["path"])
        if norm_key(wt_path) == current_key:
            continue
        siblings.append(entry)

    return ("COMPLETA", siblings, [])


def resolve_cargo_home() -> Path:
    """Resolve CARGO_HOME following The Cargo Book specification."""
    env_home = os.environ.get("CARGO_HOME", "").strip()
    if env_home:
        return Path(os.path.abspath(os.path.expanduser(env_home)))
    return Path.home() / ".cargo"


def format_mb(num_bytes: int) -> str:
    """Format byte size in decimal SI MB with MiB equivalent."""
    mb = num_bytes / 1_000_000
    mib = num_bytes / (1024 * 1024)
    return f"{mb:.1f} MB / {mib:.1f} MiB"


def format_gb(num_bytes: int) -> str:
    """Format disk free space in decimal SI GB."""
    return f"{num_bytes / 1_000_000_000:.2f} GB"


def combine_status(*statuses: str) -> str:
    if "INDISPONIVEL" in statuses:
        return "INDISPONIVEL"
    if "PARCIAL" in statuses:
        return "PARCIAL"
    return "COMPLETA"


def collect_report(
    repo_root: Path,
    threshold_bytes: int = DEFAULT_THRESHOLD_BYTES,
    budget_seconds: float = DEFAULT_BUDGET_SECONDS,
    subprocess_timeout: float = DEFAULT_SUBPROCESS_TIMEOUT,
    include_worktrees: bool = True,
    include_cargo_home: bool = True,
) -> dict[str, object]:
    """Run full read-only cache analysis and return structured report."""
    t_start = time.monotonic()
    deadline = t_start + max(0.05, budget_seconds)

    # 1. Current worktree (primary 600 MB threshold scope).
    wt_seen_inodes: set[tuple[int, int]] = set()
    wt_counted_roots: list[Path] = []
    workspace_reports: list[WorkspaceReport] = []
    wt_reasons: list[str] = []
    wt_status = "COMPLETA"
    wt_bytes = 0

    ws_root_map: list[tuple[str, Path, str, list[Path], str, str, str, list[str]]] = []
    for ws_name in WORKSPACES:
        ws_dir = repo_root / ws_name
        if not (ws_dir / "Cargo.toml").is_file():
            continue
        method, roots, target_dir, build_dir, res_status, res_reasons = resolve_workspace_dirs(
            ws_dir, timeout=subprocess_timeout
        )
        ws_root_map.append(
            (ws_name, ws_dir, method, roots, target_dir, build_dir, res_status, res_reasons)
        )

    # Track already-scanned canonical roots within current worktree so shared
    # build-dirs or overlapping roots are never counted twice.
    scanned_keys_in_wt: list[str] = []
    for ws_name, ws_dir, method, roots, target_dir, build_dir, res_status, res_reasons in ws_root_map:
        scans: list[ScanResult] = []
        ws_status = res_status
        ws_reasons = list(res_reasons)
        ws_bytes = 0

        for root in roots:
            is_link = is_symlink_or_junction(root)
            if not is_link:
                rkey = norm_key(root)
                if any(_is_same_or_child(rkey, prev) for prev in scanned_keys_in_wt):
                    continue
                scanned_keys_in_wt.append(rkey)
                wt_counted_roots.append(root)

            # Enforce scope strictly using the parent directory's realpath so
            # macOS /var -> /private/var works without resolving a symlinked root.
            parent_in_repo = is_within_scope(root.parent, repo_root)
            allowed_scope = ws_dir if parent_in_repo else None
            scan = scan_directory_tree(
                root=root,
                seen_inodes=wt_seen_inodes,
                deadline=deadline,
                allowed_scope=allowed_scope,
                check_root_link=True,
            )
            scans.append(scan)
            ws_bytes += scan.bytes_total
            ws_status = combine_status(ws_status, scan.status)
            ws_reasons.extend(scan.reasons)

        wt_bytes += ws_bytes
        wt_status = combine_status(wt_status, ws_status)
        wt_reasons.extend(f"{ws_name}: {r}" for r in ws_reasons)
        workspace_reports.append(
            WorkspaceReport(
                name=ws_name,
                resolution_method=method,
                target_directory=target_dir,
                build_directory=build_dir,
                status=ws_status,
                reasons=ws_reasons,
                scans=scans,
                bytes_total=ws_bytes,
            )
        )

    # 2. Accumulated local worktrees view (strictly artifact target/ dirs only
    #    for sibling worktrees; never reads sibling code, configs, or secrets).
    accumulated_seen_inodes = set(wt_seen_inodes)
    accumulated_keys = list(scanned_keys_in_wt)
    sibling_reports: list[SiblingWorktreeReport] = []
    accumulated_bytes = wt_bytes
    accumulated_status = wt_status
    accumulated_reasons: list[str] = list(wt_reasons)

    if include_worktrees:
        disc_status, sibling_entries, disc_reasons = discover_sibling_worktrees(
            repo_root, timeout=subprocess_timeout
        )
        if disc_status != "COMPLETA":
            accumulated_status = combine_status(accumulated_status, disc_status)
            accumulated_reasons.extend(disc_reasons)
        else:
            for entry in sibling_entries:
                sib_path = Path(str(entry["path"]))
                sib_reasons: list[str] = []
                sib_scans: list[ScanResult] = []
                sib_bytes = 0
                sib_status = "COMPLETA"

                if entry.get("prunable") or not sib_path.exists():
                    sib_status = "PARCIAL"
                    sib_reasons.append("worktree irmao prunable ou inacessivel")
                elif is_symlink_or_junction(sib_path):
                    sib_status = "PARCIAL"
                    sib_reasons.append("raiz de worktree irmao e symlink/junction nao seguido")
                else:
                    # Strictly inspect ONLY standard artifact directories
                    # <sibling>/{engine,laravel}/target. Never read sibling code,
                    # Cargo.toml, .cargo/*, .env, or .git.
                    for ws_name in WORKSPACES:
                        candidate = sib_path / ws_name / "target"
                        is_link = is_symlink_or_junction(candidate)
                        if not is_link:
                            ckey = norm_key(candidate)
                            if any(_is_same_or_child(ckey, prev) for prev in accumulated_keys):
                                continue
                            accumulated_keys.append(ckey)

                        scan = scan_directory_tree(
                            root=candidate,
                            seen_inodes=accumulated_seen_inodes,
                            deadline=deadline,
                            allowed_scope=sib_path,
                            check_root_link=True,
                        )
                        sib_scans.append(scan)
                        sib_bytes += scan.bytes_total
                        sib_status = combine_status(sib_status, scan.status)
                        sib_reasons.extend(scan.reasons)

                accumulated_bytes += sib_bytes
                accumulated_status = combine_status(accumulated_status, sib_status)
                accumulated_reasons.extend(f"worktree({sib_path.name}): {r}" for r in sib_reasons)
                sibling_reports.append(
                    SiblingWorktreeReport(
                        path=str(sib_path),
                        status=sib_status,
                        reasons=sib_reasons,
                        scans=sib_scans,
                        bytes_total=sib_bytes,
                    )
                )

    # 3. Global CARGO_HOME context (registry + git only; never reads credentials).
    cargo_home_path = resolve_cargo_home()
    cargo_home_scans: list[ScanResult] = []
    cargo_home_bytes = 0
    cargo_home_status = "COMPLETA"
    cargo_home_reasons: list[str] = []

    if include_cargo_home:
        cargo_home_seen: set[tuple[int, int]] = set()
        if is_symlink_or_junction(cargo_home_path):
            cargo_home_status = "PARCIAL"
            cargo_home_reasons.append("CARGO_HOME e symlink/junction nao seguido")
        else:
            for subdir in ("registry", "git"):
                subpath = cargo_home_path / subdir
                scan = scan_directory_tree(
                    root=subpath,
                    seen_inodes=cargo_home_seen,
                    deadline=deadline,
                    allowed_scope=cargo_home_path,
                    check_root_link=True,
                )
                cargo_home_scans.append(scan)
                cargo_home_bytes += scan.bytes_total
                cargo_home_status = combine_status(cargo_home_status, scan.status)
                cargo_home_reasons.extend(f"{subdir}: {r}" for r in scan.reasons)

    # 4. Free disk space context.
    disk_free_bytes: int | None = None
    disk_total_bytes: int | None = None
    disk_status = "COMPLETA"
    try:
        usage = shutil.disk_usage(str(repo_root))
        disk_free_bytes = usage.free
        disk_total_bytes = usage.total
    except OSError:
        disk_status = "INDISPONIVEL"

    elapsed_ms = round((time.monotonic() - t_start) * 1000.0, 2)
    alert_triggered = wt_bytes > threshold_bytes

    return {
        "schema_version": 1,
        "policy": "ADR 0009",
        "repo_root": str(repo_root),
        "threshold_bytes": threshold_bytes,
        "alert_triggered": alert_triggered,
        "elapsed_ms": elapsed_ms,
        "worktree": {
            "bytes": wt_bytes,
            "status": wt_status,
            "reasons": _dedup_list(wt_reasons),
            "workspaces": [dataclasses.asdict(w) for w in workspace_reports],
        },
        "accumulated_worktrees": {
            "enabled": include_worktrees,
            "worktree_count": 1 + len(sibling_reports),
            "bytes": accumulated_bytes,
            "status": accumulated_status,
            "reasons": _dedup_list(accumulated_reasons),
            "sibling_scope_note": (
                "Worktrees irmaos inspecionados apenas em <wt>/{engine,laravel}/target "
                "(sem ler codigo, configuracoes locais ou credenciais)."
            ),
            "siblings": [dataclasses.asdict(s) for s in sibling_reports],
        },
        "cargo_home": {
            "enabled": include_cargo_home,
            "path": str(cargo_home_path),
            "bytes": cargo_home_bytes,
            "status": cargo_home_status,
            "reasons": _dedup_list(cargo_home_reasons),
            "scans": [dataclasses.asdict(s) for s in cargo_home_scans],
        },
        "disk": {
            "status": disk_status,
            "free_bytes": disk_free_bytes,
            "total_bytes": disk_total_bytes,
        },
    }


def _is_same_or_child(path_key: str, parent_key: str) -> bool:
    try:
        return os.path.commonpath([path_key, parent_key]) == parent_key
    except ValueError:
        return False


def _dedup_list(items: list[str]) -> list[str]:
    seen: set[str] = set()
    out: list[str] = []
    for item in items:
        if item not in seen:
            seen.add(item)
            out.append(item)
    return out


def _prefix_for_status(status: str) -> str:
    return ">= " if status == "PARCIAL" else ""


def format_human_report(report: dict[str, object], verbose: bool = False) -> str:
    """Format a concise, deterministic, ASCII-safe advisory report."""
    threshold = int(report["threshold_bytes"])
    alert = bool(report["alert_triggered"])
    wt = report["worktree"]
    acc = report["accumulated_worktrees"]
    ch = report["cargo_home"]
    disk = report["disk"]
    assert isinstance(wt, dict) and isinstance(acc, dict) and isinstance(ch, dict) and isinstance(disk, dict)

    wt_status = str(wt["status"])
    acc_status = str(acc["status"])
    ch_status = str(ch["status"])
    wt_bytes = int(wt["bytes"])
    acc_bytes = int(acc["bytes"])
    ch_bytes = int(ch["bytes"])

    disk_text = (
        format_gb(int(disk["free_bytes"]))
        if disk["free_bytes"] is not None
        else "INDISPONIVEL"
    )

    lines: list[str] = []
    if not alert and not verbose:
        overall = combine_status(wt_status, acc_status, ch_status)
        wt_val = f"{_prefix_for_status(wt_status)}{format_mb(wt_bytes)}"
        acc_val = (
            "INDISPONIVEL"
            if acc_status == "INDISPONIVEL"
            else f"{_prefix_for_status(acc_status)}{format_mb(acc_bytes)}"
        )
        ch_val = (
            "INDISPONIVEL"
            if ch_status == "INDISPONIVEL"
            else f"{_prefix_for_status(ch_status)}{format_mb(ch_bytes)}"
        )
        lines.append(
            f"[rust-cache] OK ({overall}): worktree {wt_val} / {threshold / 1_000_000:.0f} MB | "
            f"acumulado ({acc['worktree_count']} wt): {acc_val} | "
            f"CARGO_HOME: {ch_val} | disco livre: {disk_text} ({report['elapsed_ms']} ms)"
        )
        all_reasons = _dedup_list(
            list(wt["reasons"]) + list(acc["reasons"]) + list(ch["reasons"])
        )
        if all_reasons:
            lines.append(f"[rust-cache] Notas ({overall}): {'; '.join(all_reasons)}")
        return "\n".join(lines)

    if alert:
        lines.append(
            f"[rust-cache] ALERTA (informativo, nao bloqueante - ADR 0009): "
            f"artefatos do worktree atual ({_prefix_for_status(wt_status)}{format_mb(wt_bytes)}) "
            f"excedem o limiar de {threshold / 1_000_000:.0f} MB ({threshold:,} B)."
        )
    else:
        lines.append(
            f"[rust-cache] Relatorio detalhado (ADR 0009): "
            f"worktree atual {_prefix_for_status(wt_status)}{format_mb(wt_bytes)} / "
            f"{threshold / 1_000_000:.0f} MB [{wt_status}]"
        )

    lines.append(f"  Worktree atual ({wt_status}):")
    for ws in wt["workspaces"]:
        ws_pref = _prefix_for_status(str(ws["status"]))
        lines.append(
            f"    - {ws['name']}: {ws_pref}{format_mb(int(ws['bytes_total']))} "
            f"[{ws['status']} | {ws['resolution_method']}]"
        )
        if ws["target_directory"] != ws["build_directory"]:
            lines.append(
                f"      target={ws['target_directory']} | build={ws['build_directory']}"
            )
    if wt["reasons"]:
        lines.append(f"    Observacoes: {'; '.join(wt['reasons'])}")

    if acc["enabled"]:
        if acc_status == "INDISPONIVEL":
            lines.append(
                f"  Worktrees locais acumulados: INDISPONIVEL ({'; '.join(acc['reasons'])})"
            )
        else:
            lines.append(
                f"  Worktrees locais acumulados ({acc['worktree_count']} worktree(s), {acc_status}): "
                f"{_prefix_for_status(acc_status)}{format_mb(acc_bytes)}"
            )
            for sib in acc["siblings"]:
                sib_pref = _prefix_for_status(str(sib["status"]))
                lines.append(
                    f"    - irmao {Path(str(sib['path'])).name}: "
                    f"{sib_pref}{format_mb(int(sib['bytes_total']))} [{sib['status']}]"
                )
            lines.append(f"    Escopo irmaos: {acc['sibling_scope_note']}")

    if ch["enabled"]:
        lines.append(
            f"  CARGO_HOME (registry + git, {ch_status}): "
            f"{_prefix_for_status(ch_status)}{format_mb(ch_bytes)} ({ch['path']})"
        )
        if ch["reasons"]:
            lines.append(f"    Observacoes: {'; '.join(ch['reasons'])}")

    lines.append(f"  Disco livre no volume: {disk_text} | tempo de verificacao: {report['elapsed_ms']} ms")

    if alert:
        external_builds = [
            (ws["name"], ws["build_directory"])
            for ws in wt["workspaces"]
            if ws["target_directory"] != ws["build_directory"]
            and not is_within_scope(ws["build_directory"], report["repo_root"])
        ]
        if external_builds:
            for ws_name, bdir in external_builds:
                lines.append(
                    f"  [!] Atencao ({ws_name}): build-dir externo ({bdir}); "
                    "evite 'cargo clean' se outro worktree compartilhar esse diretorio."
                )
        lines.append("  Manutencao manual segura (nenhuma limpeza automatica executada):")
        lines.append("    1. Inspecionar antes:   cargo clean --dry-run")
        lines.append("    2. Preservar dev/inc:   cargo clean --release   |   cargo clean --doc")
        lines.append("    3. Preservar deps:      cargo clean --workspace |   cargo clean -p <crate>")
        lines.append("    4. Limpeza total:       cargo clean   (apenas quando estritamente necessario)")

    return "\n".join(lines)


def parse_threshold(cli_value: int | None) -> int:
    if cli_value is not None and cli_value > 0:
        return cli_value
    env_raw = os.environ.get("RUST_CACHE_WARN_BYTES", "").strip()
    if env_raw:
        try:
            parsed = int(env_raw)
            if parsed > 0:
                return parsed
        except ValueError:
            pass
    return DEFAULT_THRESHOLD_BYTES


def build_arg_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Non-blocking Rust/Cargo cache advisory monitor (ADR 0009)."
    )
    parser.add_argument(
        "--repo-root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
        help="Repository worktree root (default: parent of scripts/).",
    )
    parser.add_argument(
        "--threshold-bytes",
        type=int,
        default=None,
        help=f"Warning threshold in decimal bytes (default: {DEFAULT_THRESHOLD_BYTES}).",
    )
    parser.add_argument(
        "--budget-seconds",
        type=float,
        default=DEFAULT_BUDGET_SECONDS,
        help=f"Defensive scan time budget in seconds (default: {DEFAULT_BUDGET_SECONDS}).",
    )
    parser.add_argument(
        "--metadata-timeout",
        type=float,
        default=DEFAULT_SUBPROCESS_TIMEOUT,
        help=f"Timeout in seconds for cargo/git metadata commands (default: {DEFAULT_SUBPROCESS_TIMEOUT}).",
    )
    parser.add_argument(
        "--verbose",
        action="store_true",
        help="Always print full breakdown even when below threshold.",
    )
    parser.add_argument(
        "--json",
        action="store_true",
        dest="as_json",
        help="Output structured JSON report.",
    )
    parser.add_argument(
        "--no-worktrees",
        action="store_true",
        help="Skip accumulated sibling worktree scan.",
    )
    parser.add_argument(
        "--no-cargo-home",
        action="store_true",
        help="Skip CARGO_HOME registry/git scan.",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    try:
        parser = build_arg_parser()
        args = parser.parse_args(argv)
        threshold = parse_threshold(args.threshold_bytes)
        report = collect_report(
            repo_root=args.repo_root.resolve(),
            threshold_bytes=threshold,
            budget_seconds=args.budget_seconds,
            subprocess_timeout=args.metadata_timeout,
            include_worktrees=not args.no_worktrees,
            include_cargo_home=not args.no_cargo_home,
        )
        if args.as_json:
            print(json.dumps(report, indent=2, ensure_ascii=True))
        else:
            print(format_human_report(report, verbose=args.verbose))
    except SystemExit as exc:
        if exc.code == 0:
            return 0
        # Even argument parsing failure must not block pre-push if triggered.
        print(
            "[rust-cache] INDISPONIVEL: argumentos invalidos no verificador "
            "(alerta ignorado; push nao bloqueado)."
        )
        return 0
    except Exception as exc:  # noqa: BLE001 — non-blocking guarantee (ADR 0009)
        print(
            f"[rust-cache] INDISPONIVEL: erro inesperado no verificador "
            f"({exc.__class__.__name__}: {exc}) — push nao bloqueado."
        )
        return 0
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
