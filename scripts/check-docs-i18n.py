#!/usr/bin/env python3
"""Verify multilingual documentation parity, language selectors, and relative links."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LOCALES = ("fr", "pt-BR", "en-US", "zh-TW")
SELECTOR_PREFIXES = {
    "fr": "> **Langue :**",
    "pt-BR": "> **Idioma:**",
    "en-US": "> **Language:**",
    "zh-TW": "> **語言：**",
}
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")


def strip_fenced_code(text: str) -> str:
    out: list[str] = []
    in_fence = False
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if not in_fence:
            out.append(line)
    return "\n".join(out)


def check_parity(errors: list[str]) -> dict[str, set[str]]:
    docs_dir = ROOT / "docs"
    for entry in sorted(docs_dir.iterdir()):
        if entry.is_dir() and entry.name not in LOCALES:
            errors.append(f"Unexpected directory under docs/: {entry.relative_to(ROOT)}")

    trees: dict[str, set[str]] = {}
    for locale in LOCALES:
        locale_dir = docs_dir / locale
        if not locale_dir.is_dir():
            errors.append(f"Missing locale directory: docs/{locale}/")
            trees[locale] = set()
            continue
        trees[locale] = {
            p.relative_to(locale_dir).as_posix() for p in locale_dir.rglob("*.md")
        }

    canonical = trees["fr"]
    for locale in LOCALES[1:]:
        missing = sorted(canonical - trees[locale])
        extra = sorted(trees[locale] - canonical)
        for rel in missing:
            errors.append(f"Missing in docs/{locale}/: {rel}")
        for rel in extra:
            errors.append(f"Extra file in docs/{locale}/ not in docs/fr/: {rel}")
    return trees


def check_selectors(errors: list[str]) -> None:
    root_docs = [
        (ROOT / "README.md", SELECTOR_PREFIXES["fr"]),
        (ROOT / "infra/terraform/README.md", SELECTOR_PREFIXES["fr"]),
    ]
    for path, prefix in root_docs:
        first = path.read_text(encoding="utf-8").splitlines()[0] if path.exists() else ""
        if not first.startswith(prefix):
            errors.append(f"Missing/invalid language selector in {path.relative_to(ROOT)}")

    for locale, prefix in SELECTOR_PREFIXES.items():
        locale_dir = ROOT / "docs" / locale
        if not locale_dir.is_dir():
            continue
        for md in sorted(locale_dir.rglob("*.md")):
            lines = md.read_text(encoding="utf-8").splitlines()
            first = lines[0] if lines else ""
            if not first.startswith(prefix):
                errors.append(f"Missing/invalid language selector in {md.relative_to(ROOT)}")


def check_relative_links(errors: list[str]) -> None:
    targets: list[Path] = [
        ROOT / "README.md",
        ROOT / "infra/terraform/README.md",
        *sorted((ROOT / "docs").rglob("*.md")),
        *sorted((ROOT / ".ai").rglob("*.md")),
    ]
    for md in targets:
        if not md.exists():
            continue
        cleaned = strip_fenced_code(md.read_text(encoding="utf-8"))
        for raw_target in LINK_RE.findall(cleaned):
            target = raw_target.strip().split()[0]
            if (
                not target
                or target.startswith(("http://", "https://", "mailto:", "#"))
            ):
                continue
            path_part = target.split("#", 1)[0]
            if not path_part:
                continue
            resolved = (md.parent / path_part).resolve()
            if not resolved.exists():
                errors.append(
                    f"Broken relative link in {md.relative_to(ROOT)}: {raw_target}"
                )


def main() -> int:
    errors: list[str] = []
    trees = check_parity(errors)
    check_selectors(errors)
    check_relative_links(errors)

    if errors:
        print(f"FAILED ({len(errors)} error(s)):", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    count = len(trees["fr"])
    print(
        f"OK: {count} docs per locale ({', '.join(LOCALES)}), "
        "selectors valid, 0 broken relative links."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
