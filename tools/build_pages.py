#!/usr/bin/env python3
"""Builds the static GitHub Pages download site (`docs/` or `_site/`) for Just a Rifle.

Keeps the download page synchronized with `Cargo.toml` and `horizon-mod.toml`. When
`--hmod` is supplied in CI (`.github/workflows/pages.yml`), also bundles
`downloads/just_a_rifle.hmod` and its `.sha256` checksum directly into the deployed
Pages artifact.
"""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess

ROOT = Path(__file__).resolve().parent.parent
DOCS_SRC = ROOT / "docs"
REPO_SLUG = "celso-abreu/Just_a_Rifle"


def parse_toml_str(text: str, key: str) -> str:
    m = re.search(rf'^{re.escape(key)}\s*=\s*"([^"]+)"', text, re.M)
    if not m:
        raise ValueError(f"Missing {key} in TOML")
    return m.group(1)


def git_head_short() -> str:
    try:
        out = subprocess.check_output(
            ["git", "rev-parse", "--short=7", "HEAD"],
            cwd=ROOT,
            stderr=subprocess.DEVNULL,
            text=True,
        ).strip()
        return out or "main"
    except Exception:
        return "main"


def sync_static_assets(target_dir: Path) -> None:
    assets_dir = target_dir / "assets"
    assets_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / "icon.png", assets_dir / "icon.png")


def build_metadata(hmod_path: Path | None, include_timestamp: bool) -> dict[str, object]:
    cargo_txt = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    hmod_txt = (ROOT / "horizon-mod.toml").read_text(encoding="utf-8")

    version = parse_toml_str(cargo_txt, "version")
    mod_id = parse_toml_str(hmod_txt, "id")
    name = parse_toml_str(hmod_txt, "name")
    sdk_match = re.search(r'^sdk\s*=\s*"([0-9a-f]{40})"', cargo_txt, re.M)
    if not sdk_match:
        raise ValueError("Missing sdk commit in Cargo.toml")
    sdk_commit = sdk_match.group(1)

    tag = f"v{version}"
    hmod_filename = f"{mod_id}.hmod"
    has_bundled = hmod_path is not None and hmod_path.is_file()
    size_bytes: int | None = None
    sha256_hex: str | None = None

    if has_bundled and hmod_path is not None:
        raw = hmod_path.read_bytes()
        size_bytes = len(raw)
        sha256_hex = hashlib.sha256(raw).hexdigest()

    return {
        "mod_id": mod_id,
        "name": name,
        "version": version,
        "tag": tag,
        "repo": REPO_SLUG,
        "sdk_commit": sdk_commit,
        "sdk_short": sdk_commit[:7],
        "minecraft_target": "Java Edition 26.3 (Horizon)",
        "git_sha": git_head_short() if include_timestamp else None,
        "built_at_utc": (
            datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
            if include_timestamp
            else None
        ),
        "hmod_filename": hmod_filename,
        "has_bundled_hmod": has_bundled,
        "bundled_download_url": (
            f"./downloads/{hmod_filename}?v={sha256_hex[:12]}"
            if has_bundled and sha256_hex
            else (f"./downloads/{hmod_filename}" if has_bundled else None)
        ),
        "bundled_versioned_url": (
            f"./downloads/{mod_id}-{tag}.hmod" if has_bundled else None
        ),
        "release_latest_url": f"https://github.com/{REPO_SLUG}/releases/latest/download/{hmod_filename}",
        "release_tagged_url": f"https://github.com/{REPO_SLUG}/releases/download/{tag}/{hmod_filename}",
        "releases_page_url": f"https://github.com/{REPO_SLUG}/releases",
        "repo_url": f"https://github.com/{REPO_SLUG}",
        "hmod_size_bytes": size_bytes,
        "hmod_sha256": sha256_hex,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--out",
        type=Path,
        default=DOCS_SRC,
        help="Output directory for the generated site (default: docs/)",
    )
    parser.add_argument(
        "--hmod",
        type=Path,
        default=None,
        help="Optional compiled .hmod binary to bundle under <out>/downloads/",
    )
    parser.add_argument(
        "--sync-docs",
        action="store_true",
        help="Refresh deterministic assets and build-info.json inside docs/",
    )
    args = parser.parse_args()

    out_dir: Path = DOCS_SRC if args.sync_docs else args.out
    if out_dir.resolve() != DOCS_SRC.resolve():
        if out_dir.exists():
            shutil.rmtree(out_dir)
        shutil.copytree(DOCS_SRC, out_dir)

    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / ".nojekyll").write_text("", encoding="utf-8")
    sync_static_assets(out_dir)

    include_live_stamp = not args.sync_docs
    meta = build_metadata(args.hmod, include_timestamp=include_live_stamp)

    if args.hmod is not None and args.hmod.is_file():
        dl_dir = out_dir / "downloads"
        dl_dir.mkdir(parents=True, exist_ok=True)
        hmod_name = str(meta["hmod_filename"])
        tag = str(meta["tag"])
        dest_main = dl_dir / hmod_name
        dest_ver = dl_dir / f"{meta['mod_id']}-{tag}.hmod"
        shutil.copy2(args.hmod, dest_main)
        shutil.copy2(args.hmod, dest_ver)
        dest_main.chmod(0o644)
        dest_ver.chmod(0o644)
        sha256_hex = str(meta["hmod_sha256"])
        (dl_dir / f"{hmod_name}.sha256").write_text(
            f"{sha256_hex}  {hmod_name}\n",
            encoding="utf-8",
        )

    (out_dir / "build-info.json").write_text(
        json.dumps(meta, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    print(
        f"Built Pages site in {out_dir} -> {meta['name']} {meta['tag']} "
        f"(bundled_hmod={meta['has_bundled_hmod']})"
    )


if __name__ == "__main__":
    main()
