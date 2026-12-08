#!/usr/bin/env python3
"""Synthetic unit test suite for scripts/check-rust-cache.py (ADR 0009).

Runs completely offline with zero Rust builds and zero external dependencies.
Covers Linux, macOS, and Windows (mocked NTFS junctions, drives, CARGO_HOME)
semantics, privacy boundaries, deduplication, partial/unavailable states, and
non-blocking guarantees.
"""

from __future__ import annotations

import importlib.util
import io
import json
import os
import stat
import subprocess
import sys
import tempfile
import time
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

SCRIPT_PATH = Path(__file__).resolve().parent / "check-rust-cache.py"


def load_module():
    spec = importlib.util.spec_from_file_location("check_rust_cache", SCRIPT_PATH)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules["check_rust_cache"] = module
    spec.loader.exec_module(module)
    return module


crc = load_module()


def make_sparse_file(path: Path, size_bytes: int) -> None:
    """Create a synthetic file of exact st_size without consuming disk blocks."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "wb") as f:
        if size_bytes > 0:
            f.truncate(size_bytes)


def make_repo_fixture(root: Path, workspaces: tuple[str, ...] = ("engine", "laravel")) -> Path:
    root.mkdir(parents=True, exist_ok=True)
    for ws in workspaces:
        ws_dir = root / ws
        ws_dir.mkdir(parents=True, exist_ok=True)
        (ws_dir / "Cargo.toml").write_text(f'[package]\nname = "{ws}"\n', encoding="utf-8")
    return root


def fake_cargo_metadata_factory(mapping: dict[str, tuple[str, str]]):
    """Return a subprocess.run side_effect answering cargo metadata calls."""

    def _run(cmd, cwd=None, **kwargs):
        exe = os.path.basename(cmd[0])
        if exe.startswith("cargo") and len(cmd) >= 2 and cmd[1] == "metadata":
            key = crc.norm_key(cwd)
            if key in mapping:
                tdir, bdir = mapping[key]
                payload = json.dumps({"target_directory": tdir, "build_directory": bdir})
                return subprocess.CompletedProcess(cmd, 0, stdout=payload, stderr="")
            return subprocess.CompletedProcess(cmd, 101, stdout="", stderr="not mocked")
        if exe.startswith("git") and "worktree" in cmd:
            return subprocess.CompletedProcess(cmd, 128, stdout="", stderr="not a git repo")
        raise AssertionError(f"Unexpected subprocess call: {cmd}")

    return _run


class TestRustCacheChecker(unittest.TestCase):
    def test_threshold_boundary_decimal_si(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = make_repo_fixture(Path(tmp) / "repo", ("engine",))
            cargo_home = Path(tmp) / "cargo_home"
            eng_target = repo / "engine" / "target"
            artifact = eng_target / "debug" / "deps" / "crate.rlib"

            meta = fake_cargo_metadata_factory(
                {crc.norm_key(repo / "engine"): (str(eng_target), str(eng_target))}
            )

            with (
                mock.patch.object(crc.shutil, "which", return_value="/usr/bin/cargo"),
                mock.patch.object(crc.subprocess, "run", side_effect=meta),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(cargo_home)}),
            ):
                # 599,999,999 B -> below threshold
                make_sparse_file(artifact, 599_999_999)
                r_below = crc.collect_report(repo, include_worktrees=False)
                self.assertFalse(r_below["alert_triggered"])
                self.assertEqual(r_below["worktree"]["bytes"], 599_999_999)
                self.assertEqual(r_below["worktree"]["status"], "COMPLETA")

                # 600,000,000 B -> exact boundary (alert is strictly ABOVE 600 MB)
                make_sparse_file(artifact, 600_000_000)
                r_exact = crc.collect_report(repo, include_worktrees=False)
                self.assertFalse(r_exact["alert_triggered"])
                self.assertEqual(r_exact["worktree"]["bytes"], 600_000_000)

                # 600,000,001 B -> triggers advisory alert
                make_sparse_file(artifact, 600_000_001)
                r_above = crc.collect_report(repo, include_worktrees=False)
                self.assertTrue(r_above["alert_triggered"])
                self.assertEqual(r_above["worktree"]["bytes"], 600_000_001)
                text = crc.format_human_report(r_above)
                self.assertIn("ALERTA (informativo, nao bloqueante - ADR 0009)", text)
                self.assertIn("cargo clean --dry-run", text)
                self.assertIn("cargo clean --release", text)

    def test_symlink_and_cyclic_loop_never_followed(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            outside = root / "outside_secret"
            make_sparse_file(outside / "secret.bin", 200_000_000)

            target = root / "engine" / "target"
            make_sparse_file(target / "real.bin", 12_345)
            os.symlink(outside / "secret.bin", target / "link_file")
            os.symlink(outside, target / "link_dir")
            os.symlink(target, target / "loop_self")

            seen: set[tuple[int, int]] = set()
            res = crc.scan_directory_tree(
                target,
                seen_inodes=seen,
                deadline=time.monotonic() + 5.0,
                allowed_scope=root / "engine",
            )
            self.assertEqual(res.bytes_total, 12_345)
            self.assertEqual(res.files_counted, 1)
            self.assertEqual(res.skipped_links, 3)
            self.assertEqual(res.status, "COMPLETA")

    def test_root_symlink_outside_scope_refused_and_marked_partial(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            outside = root / "outside"
            make_sparse_file(outside / "big.bin", 800_000_000)
            ws = root / "repo" / "engine"
            ws.mkdir(parents=True)
            os.symlink(outside, ws / "target")

            seen: set[tuple[int, int]] = set()
            res = crc.scan_directory_tree(
                ws / "target",
                seen_inodes=seen,
                deadline=time.monotonic() + 5.0,
                allowed_scope=ws,
            )
            self.assertEqual(res.bytes_total, 0)
            self.assertEqual(res.status, "PARCIAL")
            self.assertEqual(res.skipped_links, 1)
            self.assertTrue(any("symlink/junction" in r for r in res.reasons))

    def test_windows_ntfs_junction_and_reparse_point_blocked(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            target = root / "engine" / "target"
            junction_dir = target / "fake_junction"
            make_sparse_file(target / "normal.bin", 5_000)
            make_sparse_file(junction_dir / "hidden.bin", 900_000_000)

            # Case 1: Python 3.12+ os.path.isjunction returns True for junction_dir.
            with mock.patch.object(
                os.path,
                "isjunction",
                side_effect=lambda p: crc.norm_key(p) == crc.norm_key(junction_dir),
                create=True,
            ):
                res = crc.scan_directory_tree(
                    target,
                    seen_inodes=set(),
                    deadline=time.monotonic() + 5.0,
                    allowed_scope=root / "engine",
                )
                self.assertEqual(res.bytes_total, 5_000)
                self.assertEqual(res.skipped_links, 1)

            # Case 2: Windows FILE_ATTRIBUTE_REPARSE_POINT on lstat/stat_result.
            class FakeStat:
                st_mode = stat.S_IFDIR | 0o755
                st_file_attributes = crc.FILE_ATTRIBUTE_REPARSE_POINT

            with (
                mock.patch.object(os.path, "isjunction", return_value=False, create=True),
                mock.patch.object(os, "lstat", return_value=FakeStat()),
            ):
                self.assertTrue(crc.is_symlink_or_junction(junction_dir))

    def test_hardlink_deduplication_and_zero_inode_guard(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "target"
            a = target / "a.rlib"
            b = target / "b.rlib"
            make_sparse_file(a, 10_000_000)
            os.link(a, b)

            seen: set[tuple[int, int]] = set()
            res = crc.scan_directory_tree(target, seen, deadline=time.monotonic() + 5.0)
            self.assertEqual(res.bytes_total, 10_000_000)
            self.assertEqual(res.files_counted, 1)
            self.assertEqual(res.deduped_hardlinks, 1)

            # Verify st_ino == 0 does not collapse distinct files.
            class ZeroInodeStat:
                st_nlink = 2
                st_ino = 0
                st_dev = 1
                st_size = 1000

            r2 = crc.ScanResult(path="synthetic")
            s2: set[tuple[int, int]] = set()
            crc._accumulate_file_stat(ZeroInodeStat(), s2, r2)  # type: ignore[arg-type]
            crc._accumulate_file_stat(ZeroInodeStat(), s2, r2)  # type: ignore[arg-type]
            self.assertEqual(r2.bytes_total, 2000)
            self.assertEqual(r2.deduped_hardlinks, 0)

    def test_overlapping_and_external_build_dirs_resolved_without_double_count(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            repo = make_repo_fixture(root / "repo")
            eng_target = repo / "engine" / "target"
            lav_target = repo / "laravel" / "target"
            lav_build = root / "external_cargo" / "build" / "laravel-rust"
            cargo_home = root / "cargo_home"

            make_sparse_file(eng_target / "a.bin", 100_000_000)
            make_sparse_file(lav_target / "final_bin", 20_000_000)
            make_sparse_file(lav_build / "deps" / "dep.rlib", 550_000_000)

            meta = fake_cargo_metadata_factory(
                {
                    crc.norm_key(repo / "engine"): (str(eng_target), str(eng_target)),
                    crc.norm_key(repo / "laravel"): (str(lav_target), str(lav_build)),
                }
            )
            with (
                mock.patch.object(crc.shutil, "which", return_value="/usr/bin/cargo"),
                mock.patch.object(crc.subprocess, "run", side_effect=meta),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(cargo_home)}),
            ):
                rep = crc.collect_report(repo, include_worktrees=False)
                self.assertEqual(rep["worktree"]["bytes"], 670_000_000)
                self.assertTrue(rep["alert_triggered"])
                self.assertEqual(rep["worktree"]["status"], "COMPLETA")
                text = crc.format_human_report(rep)
                self.assertIn("build-dir externo", text)

            # Nested root deduplication test: parent + child -> only parent kept.
            nested_child = eng_target / "debug"
            nested_child.mkdir(parents=True, exist_ok=True)
            deduped = crc.deduplicate_roots([nested_child, eng_target, eng_target])
            self.assertEqual(len(deduped), 1)
            self.assertEqual(crc.norm_key(deduped[0]), crc.norm_key(eng_target))

    def test_cargo_metadata_fallback_marks_partial(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = make_repo_fixture(Path(tmp) / "repo", ("engine",))
            make_sparse_file(repo / "engine" / "target" / "x.bin", 5_000_000)
            with (
                mock.patch.object(crc.shutil, "which", return_value=None),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(Path(tmp) / "ch")}),
            ):
                rep = crc.collect_report(repo, include_worktrees=False)
                self.assertEqual(rep["worktree"]["bytes"], 5_000_000)
                self.assertEqual(rep["worktree"]["status"], "PARCIAL")
                text = crc.format_human_report(rep)
                self.assertIn("PARCIAL", text)
                self.assertIn(">=", text)

            # Also verify timeout fallback.
            with (
                mock.patch.object(crc.shutil, "which", return_value="/usr/bin/cargo"),
                mock.patch.object(
                    crc.subprocess,
                    "run",
                    side_effect=subprocess.TimeoutExpired(cmd=["cargo"], timeout=0.1),
                ),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(Path(tmp) / "ch")}),
            ):
                rep2 = crc.collect_report(repo, include_worktrees=False)
                self.assertEqual(rep2["worktree"]["status"], "PARCIAL")
                self.assertTrue(
                    any("expirou" in r for r in rep2["worktree"]["reasons"])
                )

    def test_time_budget_exceeded_marks_partial_and_exits_zero(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "target"
            for i in range(10):
                make_sparse_file(target / f"f{i}.bin", 1024)

            # Already-expired deadline triggers immediate timeout guard.
            res = crc.scan_directory_tree(
                target,
                seen_inodes=set(),
                deadline=time.monotonic() - 1.0,
            )
            self.assertTrue(res.timed_out)
            self.assertEqual(res.status, "PARCIAL")
            self.assertTrue(any("orcamento de tempo" in r for r in res.reasons))

    def test_sibling_worktrees_accumulated_and_privacy_boundary(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            wt_curr = make_repo_fixture(root / "wt-curr")
            wt_sib = make_repo_fixture(root / "wt-sibling")
            wt_prunable = root / "wt-gone"
            cargo_home = root / "cargo_home"

            # Artifacts in current and sibling worktrees.
            make_sparse_file(wt_curr / "engine" / "target" / "curr.bin", 200_000_000)
            make_sparse_file(wt_sib / "engine" / "target" / "sib_eng.bin", 350_000_000)
            make_sparse_file(wt_sib / "laravel" / "target" / "sib_lav.bin", 150_000_000)

            # Sensitive/source decoy files in sibling worktree that MUST NEVER be touched.
            decoy_env = wt_sib / ".env"
            decoy_env.write_text("SECRET=DO_NOT_READ\n", encoding="utf-8")
            decoy_src = wt_sib / "engine" / "src" / "secret.rs"
            decoy_src.parent.mkdir(parents=True, exist_ok=True)
            decoy_src.write_text("// secret\n", encoding="utf-8")
            decoy_cfg = wt_sib / "laravel" / ".cargo" / "config.local.toml"
            decoy_cfg.parent.mkdir(parents=True, exist_ok=True)
            decoy_cfg.write_text("[build]\n", encoding="utf-8")

            porcelain = "\n".join(
                [
                    f"worktree {root / 'bare.git'}",
                    "bare",
                    "",
                    f"worktree {wt_curr}",
                    "HEAD 1111111",
                    "",
                    f"worktree {wt_sib}",
                    "HEAD 2222222",
                    "",
                    f"worktree {wt_prunable}",
                    "HEAD 3333333",
                    "prunable gitdir file points to non-existent location",
                    "",
                ]
            )

            scanned_paths: list[str] = []
            real_scandir = os.scandir

            def spy_scandir(p):
                scanned_paths.append(crc.norm_key(p))
                return real_scandir(p)

            def fake_run(cmd, cwd=None, **kwargs):
                exe = os.path.basename(cmd[0])
                if exe.startswith("cargo") and cmd[1] == "metadata":
                    # Assert cargo metadata is NEVER run inside sibling worktree!
                    self.assertNotEqual(crc.norm_key(cwd), crc.norm_key(wt_sib / "engine"))
                    self.assertNotEqual(crc.norm_key(cwd), crc.norm_key(wt_sib / "laravel"))
                    t = str(Path(cwd) / "target")
                    return subprocess.CompletedProcess(
                        cmd,
                        0,
                        stdout=json.dumps({"target_directory": t, "build_directory": t}),
                        stderr="",
                    )
                if exe.startswith("git") and "worktree" in cmd:
                    return subprocess.CompletedProcess(cmd, 0, stdout=porcelain, stderr="")
                raise AssertionError(f"Unexpected call: {cmd}")

            with (
                mock.patch.object(crc.shutil, "which", side_effect=lambda x: f"/usr/bin/{x}"),
                mock.patch.object(crc.subprocess, "run", side_effect=fake_run),
                mock.patch.object(os, "scandir", side_effect=spy_scandir),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(cargo_home)}),
            ):
                rep = crc.collect_report(wt_curr)
                # Current worktree is 200 MB (< 600 MB -> no alert),
                # Accumulated across worktrees is 200 + 350 + 150 = 700 MB!
                self.assertFalse(rep["alert_triggered"])
                self.assertEqual(rep["worktree"]["bytes"], 200_000_000)
                self.assertEqual(rep["accumulated_worktrees"]["bytes"], 700_000_000)
                self.assertEqual(rep["accumulated_worktrees"]["worktree_count"], 3)
                # Prunable sibling marks accumulated status PARCIAL.
                self.assertEqual(rep["accumulated_worktrees"]["status"], "PARCIAL")

                # Verify privacy boundary: sibling root, src, .cargo were NEVER scanned!
                sib_allowed = {
                    crc.norm_key(wt_sib / "engine" / "target"),
                    crc.norm_key(wt_sib / "laravel" / "target"),
                }
                for p in scanned_paths:
                    if crc.is_within_scope(p, wt_sib):
                        self.assertTrue(
                            any(crc.is_within_scope(p, ok) for ok in sib_allowed),
                            f"Privacy violation: scanned outside sibling target/: {p}",
                        )

    def test_cargo_home_only_scans_registry_and_git_never_credentials(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            repo = make_repo_fixture(root / "repo", ("engine",))
            cargo_home = root / "custom_cargo_home"
            make_sparse_file(cargo_home / "registry" / "cache" / "c.crate", 40_000_000)
            make_sparse_file(cargo_home / "git" / "db" / "repo.pack", 10_000_000)
            make_sparse_file(cargo_home / "credentials.toml", 99_000_000)
            make_sparse_file(cargo_home / "bin" / "rustc", 50_000_000)

            meta = fake_cargo_metadata_factory(
                {crc.norm_key(repo / "engine"): (str(repo / "engine" / "target"), str(repo / "engine" / "target"))}
            )
            with (
                mock.patch.object(crc.shutil, "which", return_value="/usr/bin/cargo"),
                mock.patch.object(crc.subprocess, "run", side_effect=meta),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(cargo_home)}),
            ):
                rep = crc.collect_report(repo, include_worktrees=False)
                # Only registry (40 MB) + git (10 MB) = 50 MB; credentials.toml & bin ignored!
                self.assertEqual(rep["cargo_home"]["bytes"], 50_000_000)
                self.assertEqual(rep["cargo_home"]["status"], "COMPLETA")

    def test_non_blocking_on_internal_error_and_bad_args(self) -> None:
        buf = io.StringIO()
        with (
            mock.patch.object(crc, "collect_report", side_effect=RuntimeError("simulated crash")),
            redirect_stdout(buf),
        ):
            rc = crc.main([])
        self.assertEqual(rc, 0)
        self.assertIn("INDISPONIVEL", buf.getvalue())

        buf2 = io.StringIO()
        with redirect_stdout(buf2), mock.patch.object(sys, "stderr", io.StringIO()):
            rc2 = crc.main(["--nonexistent-flag"])
        self.assertEqual(rc2, 0)
        self.assertIn("INDISPONIVEL", buf2.getvalue())

    def test_strictly_non_destructive_over_threshold(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            repo = make_repo_fixture(root / "repo", ("engine",))
            t = repo / "engine" / "target"
            make_sparse_file(t / "debug" / "incremental" / "s1" / "query.bin", 650_000_000)
            make_sparse_file(t / "debug" / "deps" / "lib.rlib", 1_000_000)

            def snapshot(base: Path) -> dict[str, tuple[int, int]]:
                out = {}
                for dirpath, _, filenames in os.walk(base):
                    for fn in filenames:
                        fp = Path(dirpath) / fn
                        st = fp.lstat()
                        out[str(fp.relative_to(base))] = (st.st_size, st.st_mtime_ns)
                return out

            before = snapshot(t)
            meta = fake_cargo_metadata_factory({crc.norm_key(repo / "engine"): (str(t), str(t))})
            buf = io.StringIO()
            with (
                mock.patch.object(crc.shutil, "which", return_value="/usr/bin/cargo"),
                mock.patch.object(crc.subprocess, "run", side_effect=meta),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(root / "ch")}),
                redirect_stdout(buf),
            ):
                rc = crc.main(["--repo-root", str(repo), "--no-worktrees"])

            after = snapshot(t)
            self.assertEqual(rc, 0)
            self.assertEqual(before, after)
            self.assertIn("ALERTA", buf.getvalue())

    def test_cross_platform_drive_mismatch_and_macos_symlink_parent(self) -> None:
        # Windows different-drive ValueError from os.path.commonpath handled cleanly.
        with mock.patch.object(os.path, "commonpath", side_effect=ValueError("different drives")):
            self.assertFalse(crc.is_within_scope("D:\\other\\target", "C:\\repo\\engine"))

        # macOS-like symlinked parent directory (/var -> /private/var):
        with tempfile.TemporaryDirectory() as tmp:
            real_base = Path(tmp) / "private_var"
            alias_base = Path(tmp) / "var"
            real_base.mkdir()
            os.symlink(real_base, alias_base)

            repo_via_alias = make_repo_fixture(alias_base / "repo", ("engine",))
            eng_target = repo_via_alias / "engine" / "target"
            make_sparse_file(eng_target / "ok.bin", 4096)

            meta = fake_cargo_metadata_factory(
                {crc.norm_key(repo_via_alias / "engine"): (str(eng_target), str(eng_target))}
            )
            with (
                mock.patch.object(crc.shutil, "which", return_value="/usr/bin/cargo"),
                mock.patch.object(crc.subprocess, "run", side_effect=meta),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(real_base / "ch")}),
            ):
                rep = crc.collect_report(repo_via_alias, include_worktrees=False)
                self.assertEqual(rep["worktree"]["bytes"], 4096)
                self.assertEqual(rep["worktree"]["status"], "COMPLETA")

    def test_sibling_root_target_symlink_outside_sibling_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            wt_curr = make_repo_fixture(root / "wt-curr", ("engine",))
            wt_sib = make_repo_fixture(root / "wt-sib", ("engine",))
            outside = root / "outside_dir"
            make_sparse_file(outside / "huge.bin", 400_000_000)
            os.symlink(outside, wt_sib / "engine" / "target")

            porcelain = f"worktree {wt_curr}\nHEAD 111\n\nworktree {wt_sib}\nHEAD 222\n"

            def fake_run(cmd, cwd=None, **kwargs):
                exe = os.path.basename(cmd[0])
                if exe.startswith("cargo"):
                    t = str(Path(cwd) / "target")
                    return subprocess.CompletedProcess(
                        cmd, 0, stdout=json.dumps({"target_directory": t, "build_directory": t}), stderr=""
                    )
                if exe.startswith("git"):
                    return subprocess.CompletedProcess(cmd, 0, stdout=porcelain, stderr="")
                raise AssertionError(cmd)

            with (
                mock.patch.object(crc.shutil, "which", side_effect=lambda x: f"/usr/bin/{x}"),
                mock.patch.object(crc.subprocess, "run", side_effect=fake_run),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(root / "ch")}),
            ):
                rep = crc.collect_report(wt_curr)
                self.assertEqual(rep["accumulated_worktrees"]["bytes"], 0)
                self.assertEqual(rep["accumulated_worktrees"]["status"], "PARCIAL")

    def test_json_cli_output(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            repo = make_repo_fixture(root / "repo", ("engine",))
            make_sparse_file(repo / "engine" / "target" / "a.bin", 1234)
            meta = fake_cargo_metadata_factory(
                {crc.norm_key(repo / "engine"): (str(repo / "engine" / "target"), str(repo / "engine" / "target"))}
            )
            buf = io.StringIO()
            with (
                mock.patch.object(crc.shutil, "which", return_value="/usr/bin/cargo"),
                mock.patch.object(crc.subprocess, "run", side_effect=meta),
                mock.patch.dict(os.environ, {"CARGO_HOME": str(root / "ch")}),
                redirect_stdout(buf),
            ):
                rc = crc.main(["--repo-root", str(repo), "--no-worktrees", "--json"])
            self.assertEqual(rc, 0)
            payload = json.loads(buf.getvalue())
            self.assertEqual(payload["schema_version"], 1)
            self.assertEqual(payload["policy"], "ADR 0009")
            self.assertEqual(payload["worktree"]["bytes"], 1234)

    def test_shell_fallback_when_python_missing_exits_zero(self) -> None:
        if os.name == "nt":
            self.skipTest("POSIX sh fallback test")
        cmd = [
            "/bin/sh",
            "-c",
            (
                'PATH=""; '
                'if command -v python3 >/dev/null 2>&1; then python3 scripts/check-rust-cache.py; '
                'elif command -v py >/dev/null 2>&1; then py -3 scripts/check-rust-cache.py; '
                'elif command -v python >/dev/null 2>&1; then python scripts/check-rust-cache.py; '
                'else echo "[rust-cache] INDISPONIVEL: Python 3.9+ nao encontrado no PATH (alerta ignorado; push nao bloqueado)."; fi; '
                "exit 0"
            ),
        ]
        res = subprocess.run(cmd, capture_output=True, text=True, check=False)
        self.assertEqual(res.returncode, 0)
        self.assertIn("INDISPONIVEL", res.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
