#!/usr/bin/env python3
"""Synchronizes `community/` templates and exports a sanitized Community Repository tree.

Used by the two-repository architecture:
  - Development Repository (Private): holds all Rust source (`src/`), `.bbmodel` 3D sources,
    internal tooling (`tools/`), assets/data, and Wasm build pipelines.
  - Community Repository (Public): holds ONLY the public download page (`docs/`), `README.md`,
    `CHANGELOG.md`, `LICENSE`, `SOUND-CREDITS.md`, Issue templates, and static Pages workflow,
    receiving compiled `.hmod` binaries via GitHub Releases.

Includes a strict security audit (`assert_no_private_files`) ensuring source code, `.bbmodel`
files, manifests, and developer scripts can never leak into the exported Community tree.
"""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent.parent
COMMUNITY_SRC = ROOT / "community"
DOCS_TEMPLATE = COMMUNITY_SRC / "docs"

DEFAULT_COMMUNITY_REPO = "celso-abreu/Just_a_Rifle-Community"

FORBIDDEN_SUFFIXES = {
    ".rs",
    ".bbmodel",
    ".py",
    ".pyc",
    ".wasm",
    ".rlib",
    ".rmeta",
    ".d",
}
FORBIDDEN_FILENAMES = {
    "Cargo.toml",
    "Cargo.lock",
    "horizon-mod.toml",
    "NEXT.md",
}


def validate_repo_slug(slug: str) -> tuple[str, str]:
    cleaned = slug.strip().strip("/")
    parts = cleaned.split("/")
    if len(parts) != 2 or not all(re.match(r"^[A-Za-z0-9_.-]+$", p) for p in parts):
        raise ValueError(f"Invalid GitHub repository slug: {slug!r} (expected 'owner/repo')")
    return parts[0], parts[1]


def pages_url_for(slug: str) -> str:
    owner, repo = validate_repo_slug(slug)
    if repo.lower() == f"{owner.lower()}.github.io":
        return f"https://{owner}.github.io/"
    return f"https://{owner}.github.io/{repo}/"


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


def build_metadata(
    community_repo: str,
    hmod_path: Path | None,
    include_timestamp: bool,
) -> dict[str, object]:
    validate_repo_slug(community_repo)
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
    size_bytes: int | None = None
    sha256_hex: str | None = None

    if hmod_path is not None and hmod_path.is_file():
        raw = hmod_path.read_bytes()
        size_bytes = len(raw)
        sha256_hex = hashlib.sha256(raw).hexdigest()

    return {
        "mod_id": mod_id,
        "name": name,
        "version": version,
        "tag": tag,
        "repo": community_repo,
        "pages_url": pages_url_for(community_repo),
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
        "has_bundled_hmod": False,
        "bundled_download_url": None,
        "bundled_versioned_url": None,
        "release_latest_url": f"https://github.com/{community_repo}/releases/latest/download/{hmod_filename}",
        "release_tagged_url": f"https://github.com/{community_repo}/releases/download/{tag}/{hmod_filename}",
        "releases_page_url": f"https://github.com/{community_repo}/releases",
        "repo_url": f"https://github.com/{community_repo}",
        "hmod_size_bytes": size_bytes,
        "hmod_sha256": sha256_hex,
    }


def rewrite_community_html(html: str, version: str, community_repo: str) -> str:
    tag = f"v{version}"
    html = re.sub(
        r'(<span[^>]*id="dl-badge"[^>]*>)v\d+\.\d+\.\d+(</span>)',
        rf"\g<1>{tag}\2",
        html,
    )
    html = re.sub(
        r'(<span[^>]*id="foot-version"[^>]*>)v\d+\.\d+\.\d+(</span>)',
        rf"\g<1>{tag}\2",
        html,
    )
    html = re.sub(
        r'(<a[^>]*id="github-repo-link"[^>]*href=")https://github\.com/[^"]+(")',
        rf"\g<1>https://github.com/{community_repo}\2",
        html,
    )
    html = re.sub(
        r'(<a[^>]*id="primary-download-btn"[^>]*href=")https://github\.com/[^"]+/releases/latest/download/just_a_rifle\.hmod(")',
        rf"\g<1>https://github.com/{community_repo}/releases/latest/download/just_a_rifle.hmod\2",
        html,
    )
    html = re.sub(
        r'(<a[^>]*id="release-link"[^>]*href=")https://github\.com/[^"]+/releases/latest(")',
        rf"\g<1>https://github.com/{community_repo}/releases/latest\2",
        html,
    )
    return html


def rewrite_community_readme(readme: str, version: str, community_repo: str) -> str:
    pages_url = pages_url_for(community_repo)
    readme = re.sub(
        r"(\*\*Versão atual:\s*`)v\d+\.\d+\.\d+(`\*\*)",
        rf"\g<1>v{version}\2",
        readme,
        count=1,
    )
    readme = re.sub(
        r"(\[⬇ Página Oficial de Download\]\()https://[^)]+(\))",
        rf"\g<1>{pages_url}\2",
        readme,
    )
    readme = re.sub(
        r"(\[Página de Download\]\()https://[^)]+(\))",
        rf"\g<1>{pages_url}\2",
        readme,
    )
    return readme


def sync_manifest_urls(community_repo: str, root: Path = ROOT) -> None:
    validate_repo_slug(community_repo)
    pages_url = pages_url_for(community_repo)
    issues_url = f"https://github.com/{community_repo}/issues"
    hmod_path = root / "horizon-mod.toml"
    txt = hmod_path.read_text(encoding="utf-8")
    txt = re.sub(r'^(homepage\s*=\s*)"[^"]+"', rf'\g<1>"{pages_url}"', txt, count=1, flags=re.M)
    txt = re.sub(r'^(issues\s*=\s*)"[^"]+"', rf'\g<1>"{issues_url}"', txt, count=1, flags=re.M)
    hmod_path.write_text(txt, encoding="utf-8")


def sync_template(community_repo: str, root: Path = ROOT) -> dict[str, object]:
    meta = build_metadata(community_repo, hmod_path=None, include_timestamp=False)
    version = str(meta["version"])

    docs_dir = root / "community" / "docs"
    assets_dir = docs_dir / "assets"
    assets_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(root / "icon.png", assets_dir / "icon.png")
    (docs_dir / ".nojekyll").write_text("", encoding="utf-8")

    index_path = docs_dir / "index.html"
    index_path.write_text(
        rewrite_community_html(index_path.read_text(encoding="utf-8"), version, community_repo),
        encoding="utf-8",
    )
    (docs_dir / "build-info.json").write_text(
        json.dumps(meta, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )

    comm_readme = root / "community" / "README.md"
    comm_readme.write_text(
        rewrite_community_readme(comm_readme.read_text(encoding="utf-8"), version, community_repo),
        encoding="utf-8",
    )
    return meta


def assert_no_private_files(export_dir: Path) -> None:
    """Fails immediately if any private source, model, manifest, or tool file is present."""
    for path in export_dir.rglob("*"):
        if not path.is_file():
            continue
        rel = path.relative_to(export_dir).as_posix()
        if path.name in FORBIDDEN_FILENAMES:
            raise AssertionError(f"SECURITY BLOCK: private file {rel!r} found in Community export!")
        if path.suffix.lower() in FORBIDDEN_SUFFIXES:
            raise AssertionError(
                f"SECURITY BLOCK: private source/model file {rel!r} ({path.suffix}) found in Community export!"
            )
        if rel.startswith(("src/", "models/", "tools/", "data/", "assets/just_a_rifle/")):
            raise AssertionError(f"SECURITY BLOCK: internal directory {rel!r} found in Community export!")


def export_community_repo(
    out_dir: Path,
    community_repo: str,
    hmod_path: Path | None = None,
    include_timestamp: bool = True,
    root: Path = ROOT,
) -> dict[str, object]:
    validate_repo_slug(community_repo)
    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    meta = build_metadata(
        community_repo=community_repo,
        hmod_path=hmod_path,
        include_timestamp=include_timestamp,
    )
    version = str(meta["version"])

    # 1. Copy Community template tree (`docs/`, `.github/`, `.gitignore`, `README.md`)
    shutil.copytree(root / "community", out_dir, dirs_exist_ok=True)

    # 2. Copy shared public-safe documents from root
    for doc_name in ("CHANGELOG.md", "LICENSE", "SOUND-CREDITS.md"):
        shutil.copy2(root / doc_name, out_dir / doc_name)

    # 3. Ensure icon, .nojekyll, HTML/README rewrites & live build-info.json
    docs_out = out_dir / "docs"
    (docs_out / "assets").mkdir(parents=True, exist_ok=True)
    shutil.copy2(root / "icon.png", docs_out / "assets" / "icon.png")
    (docs_out / ".nojekyll").write_text("", encoding="utf-8")

    index_out = docs_out / "index.html"
    index_out.write_text(
        rewrite_community_html(index_out.read_text(encoding="utf-8"), version, community_repo),
        encoding="utf-8",
    )

    readme_out = out_dir / "README.md"
    readme_out.write_text(
        rewrite_community_readme(readme_out.read_text(encoding="utf-8"), version, community_repo),
        encoding="utf-8",
    )

    (docs_out / "build-info.json").write_text(
        json.dumps(meta, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )

    # 4. Mandatory security leak verification
    assert_no_private_files(out_dir)
    return meta


def run_self_tests() -> None:
    assert pages_url_for("celso-abreu/Just_a_Rifle-Community") == (
        "https://celso-abreu.github.io/Just_a_Rifle-Community/"
    )
    assert pages_url_for("celso-abreu/Just_a_Rifle") == (
        "https://celso-abreu.github.io/Just_a_Rifle/"
    )
    with tempfile.TemporaryDirectory() as tmp:
        export_path = Path(tmp) / "community_export"
        meta = export_community_repo(
            out_dir=export_path,
            community_repo="celso-abreu/Just_a_Rifle-Community",
            hmod_path=None,
            include_timestamp=False,
        )
        assert (export_path / "README.md").is_file()
        assert (export_path / "CHANGELOG.md").is_file()
        assert (export_path / "LICENSE").is_file()
        assert (export_path / "SOUND-CREDITS.md").is_file()
        assert (export_path / "docs" / "index.html").is_file()
        assert (export_path / "docs" / "build-info.json").is_file()
        assert (export_path / ".github" / "workflows" / "pages.yml").is_file()
        assert (export_path / ".github" / "ISSUE_TEMPLATE" / "bug_report.yml").is_file()
        assert str(meta["repo"]) == "celso-abreu/Just_a_Rifle-Community"

        # Verify leak guard catches any accidental `.rs` or `.bbmodel` file immediately
        leaked_rs = export_path / "leaked.rs"
        leaked_rs.write_text("fn secret() {}", encoding="utf-8")
        try:
            assert_no_private_files(export_path)
            raise AssertionError("Expected assert_no_private_files to block .rs file")
        except AssertionError as exc:
            assert "SECURITY BLOCK" in str(exc)
        finally:
            leaked_rs.unlink(missing_ok=True)


def main() -> None:
    default_slug = os.environ.get("COMMUNITY_REPO", "").strip() or DEFAULT_COMMUNITY_REPO
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--community-repo",
        default=default_slug,
        help=f"Target public Community GitHub repo 'owner/name' (default: {default_slug})",
    )
    parser.add_argument(
        "--sync-template",
        action="store_true",
        help="Synchronize community/ template files with Cargo.toml & horizon-mod.toml",
    )
    parser.add_argument(
        "--sync-manifest-urls",
        action="store_true",
        help="Update homepage & issues URLs in horizon-mod.toml to point at --community-repo",
    )
    parser.add_argument(
        "--export",
        type=Path,
        default=None,
        help="Export a complete, sanitized Community Repository directory to this path",
    )
    parser.add_argument(
        "--hmod",
        type=Path,
        default=None,
        help="Optional compiled .hmod file to record size & SHA-256 in exported build-info.json",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run built-in export & security-leak unit tests",
    )
    args = parser.parse_args()

    if args.self_test:
        run_self_tests()
        print("OK: build_community.py self-tests & security leak guards passed.")
        return

    if args.sync_manifest_urls:
        sync_manifest_urls(args.community_repo)
        print(f"Synced horizon-mod.toml homepage/issues -> {args.community_repo}")

    if args.sync_template:
        meta = sync_template(args.community_repo)
        print(
            f"Synced community/ template -> {meta['name']} {meta['tag']} "
            f"(repo={meta['repo']})"
        )

    if args.export is not None:
        meta = export_community_repo(
            out_dir=args.export,
            community_repo=args.community_repo,
            hmod_path=args.hmod,
            include_timestamp=True,
        )
        print(
            f"Exported sanitized Community repo to {args.export} -> "
            f"{meta['name']} {meta['tag']} (repo={meta['repo']}, sha256={meta['hmod_sha256']})"
        )


if __name__ == "__main__":
    main()
