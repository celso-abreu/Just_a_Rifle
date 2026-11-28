#!/usr/bin/env python3
"""Semantic Versioning (`MAJOR.MINOR.PATCH`) analyzer, manifest synchronizer & CI release helper.

Implements Semantic Versioning 2.0.0 + Conventional Commits for `Just a Rifle`:
- 1st digit (`MAJOR`, `X.0.0` — advanced / breaking / milestone change):
  Triggered by `<type>!:`, `BREAKING CHANGE:` in commit body, or `[major]` / `[semver:major]`.
- 2nd digit (`MINOR`, `X.Y.0` — medium / new compatible feature):
  Triggered by `feat:` / `feat(scope):` touching mod package files, or `[minor]` / `[semver:minor]`.
- 3rd digit (`PATCH`, `X.Y.Z` — basic / bugfix, pose, audio, balance, refactor, perf):
  Triggered by `fix:`, `perf:`, `refactor:`, etc., `[patch]` / `[semver:patch]`, or any commit
  modifying mod package files (`src/`, `assets/`, `data/`, `Cargo.toml`, `horizon-mod.toml`, `icon.png`).
- `none`:
  When commits only touch documentation/CI/website files (without an explicit `[major|minor|patch]`
  tag), or when `Cargo.toml` was already manually bumped above the latest `vX.Y.Z` Git tag.

Synchronizes all versioned files atomically:
  1. `Cargo.toml`
  2. `horizon-mod.toml`
  3. `README.md`
  4. `CHANGELOG.md`
  5. `docs/index.html`
  6. `docs/build-info.json` (via `tools/build_pages.py --sync-docs`)
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
from datetime import datetime, timezone
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent

SEMVER_RE = re.compile(r"^v?(\d+)\.(\d+)\.(\d+)$")
CONVENTIONAL_RE = re.compile(
    r"^(?P<type>[a-zA-Z]+)(?:\((?P<scope>[^)\r\n]+)\))?(?P<breaking>!)?:\s*(?P<desc>.+)$"
)
MERGE_PR_RE = re.compile(r"^Merge pull request #\d+\b", re.I)

MOD_PACKAGE_PREFIXES = (
    "src/",
    "assets/",
    "data/",
    "models/",
)
MOD_PACKAGE_FILES = {
    "Cargo.toml",
    "horizon-mod.toml",
    "icon.png",
}

LEVEL_RANK = {"none": 0, "patch": 1, "minor": 2, "major": 3}


@dataclass(frozen=True)
class CommitRecord:
    sha: str
    subject: str
    body: str
    files: tuple[str, ...]

    @property
    def full_text(self) -> str:
        return f"{self.subject}\n{self.body}".strip()

    def effective_header(self) -> str:
        """For GitHub merge commits (`Merge pull request #N...`), extract the PR title line."""
        if MERGE_PR_RE.match(self.subject.strip()):
            for line in self.body.splitlines():
                stripped = line.strip()
                if stripped:
                    return stripped
        return self.subject.strip()


def parse_semver(raw: str) -> tuple[int, int, int]:
    m = SEMVER_RE.match(raw.strip())
    if not m:
        raise ValueError(f"Invalid semantic version: {raw!r} (expected MAJOR.MINOR.PATCH)")
    return int(m.group(1)), int(m.group(2)), int(m.group(3))


def format_semver(ver: tuple[int, int, int]) -> str:
    return f"{ver[0]}.{ver[1]}.{ver[2]}"


def increment_semver(ver: tuple[int, int, int], level: str) -> tuple[int, int, int]:
    major, minor, patch = ver
    if level == "major":
        return (major + 1, 0, 0)
    if level == "minor":
        return (major, minor + 1, 0)
    if level == "patch":
        return (major, minor, patch + 1)
    if level == "none":
        return ver
    raise ValueError(f"Unknown bump level: {level!r}")


def touches_mod_package(files: tuple[str, ...] | list[str]) -> bool:
    for path in files:
        norm = path.strip().replace("\\", "/")
        if norm in MOD_PACKAGE_FILES or norm.startswith(MOD_PACKAGE_PREFIXES):
            return True
    return False


def explicit_tag_override(text: str) -> str | None:
    low = text.lower()
    if "[skip release]" in low or "[no bump]" in low or "[semver:none]" in low:
        return "none"
    if "[semver:major]" in low or "[major]" in low:
        return "major"
    if "[semver:minor]" in low or "[minor]" in low:
        return "minor"
    if "[semver:patch]" in low or "[patch]" in low:
        return "patch"
    return None


def classify_commit(commit: CommitRecord) -> str:
    """Classifies one commit into `major`, `minor`, `patch`, or `none`."""
    if commit.subject.strip().startswith("chore(release):"):
        return "none"

    override = explicit_tag_override(commit.full_text)
    if override is not None:
        return override

    has_breaking_footer = bool(
        re.search(r"^(?:BREAKING[ -]CHANGE)\s*:", commit.body, re.M)
    )
    header = commit.effective_header()
    m = CONVENTIONAL_RE.match(header)

    mod_touched = touches_mod_package(commit.files)

    if has_breaking_footer or (m and m.group("breaking") == "!"):
        # Breaking indicator bumps MAJOR whenever mod files changed (or commit file list is empty).
        if mod_touched or not commit.files:
            return "major"

    if m:
        ctype = m.group("type").lower()
        scope = (m.group("scope") or "").strip().lower()
        # Website/CI/docs-only commits never inflate the `.hmod` version without an explicit tag.
        if not mod_touched and scope in {"pages", "docs", "ci", "readme", "site"}:
            return "none"
        if not mod_touched and ctype in {"docs", "ci", "chore", "style", "test"}:
            return "none"
        if ctype == "feat" and mod_touched:
            return "minor"
        if mod_touched:
            return "patch"
        return "none"

    return "patch" if mod_touched else "none"


def classify_commits(commits: list[CommitRecord]) -> str:
    best = "none"
    for c in commits:
        lvl = classify_commit(c)
        if LEVEL_RANK[lvl] > LEVEL_RANK[best]:
            best = lvl
    return best


def read_manifest_version(root: Path = ROOT) -> tuple[int, int, int]:
    cargo_txt = (root / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"([^"]+)"', cargo_txt, re.M)
    if not m:
        raise RuntimeError("Missing version in Cargo.toml")
    return parse_semver(m.group(1))


def latest_git_semver_tag(root: Path = ROOT) -> tuple[str, tuple[int, int, int]] | None:
    out = subprocess.check_output(
        ["git", "tag", "-l", "v*"],
        cwd=root,
        text=True,
    )
    parsed: list[tuple[tuple[int, int, int], str]] = []
    for raw in out.splitlines():
        tag = raw.strip()
        m = SEMVER_RE.match(tag)
        if m and tag.startswith("v"):
            parsed.append(((int(m.group(1)), int(m.group(2)), int(m.group(3))), tag))
    if not parsed:
        return None
    parsed.sort(key=lambda item: item[0])
    ver, tag = parsed[-1]
    return tag, ver


def collect_commits_since(base_ref: str | None, root: Path = ROOT) -> list[CommitRecord]:
    rev_spec = f"{base_ref}..HEAD" if base_ref else "HEAD"
    # Use `--first-parent` on `main` so each merged PR is evaluated cleanly via its merge commit
    # + full diff against its first parent (avoiding noisy intermediate WIP branch commits).
    shas_out = subprocess.check_output(
        ["git", "rev-list", "--first-parent", "--reverse", rev_spec],
        cwd=root,
        text=True,
    )
    records: list[CommitRecord] = []
    for sha in (line.strip() for line in shas_out.splitlines() if line.strip()):
        meta = subprocess.check_output(
            ["git", "show", "-s", "--format=%s%x00%b", sha],
            cwd=root,
            text=True,
        )
        subject, _, body = meta.partition("\x00")
        diff_files = subprocess.check_output(
            ["git", "diff-tree", "--no-commit-id", "--name-only", "-r", "-m", "--first-parent", sha],
            cwd=root,
            text=True,
        )
        files = tuple(f.strip() for f in diff_files.splitlines() if f.strip())
        if not files and base_ref:
            # Shallow-clone safety fallback when `sha`'s parent is a graft boundary.
            range_diff = subprocess.check_output(
                ["git", "diff", "--name-only", base_ref, sha],
                cwd=root,
                text=True,
            )
            files = tuple(f.strip() for f in range_diff.splitlines() if f.strip())
        records.append(
            CommitRecord(
                sha=sha,
                subject=subject.strip(),
                body=body.strip(),
                files=files,
            )
        )
    return records


def format_changelog_section(
    new_ver: str,
    level: str,
    commits: list[CommitRecord],
    date_str: str | None = None,
) -> str:
    if date_str is None:
        try:
            date_str = subprocess.check_output(
                ["git", "log", "-1", "--format=%cs"],
                cwd=ROOT,
                text=True,
                stderr=subprocess.DEVNULL,
            ).strip()
        except Exception:
            date_str = ""
        if not date_str:
            date_str = datetime.now(timezone.utc).strftime("%Y-%m-%d")

    level_label = {
        "major": "Atualização Principal (Major)",
        "minor": "Novas Funcionalidades (Minor)",
        "patch": "Correções & Ajustes (Patch)",
    }.get(level, "Atualização")

    feats: list[str] = []
    fixes: list[str] = []
    others: list[str] = []

    for c in commits:
        if c.subject.strip().startswith("chore(release):"):
            continue
        header = c.effective_header()
        m = CONVENTIONAL_RE.match(header)
        short = c.sha[:7]
        if m:
            ctype = m.group("type").lower()
            scope = m.group("scope")
            desc = m.group("desc").strip()
            prefix = f"**`{scope}`:** " if scope else ""
            bullet = f"- {prefix}{desc} (`{short}`)"
            if ctype == "feat":
                feats.append(bullet)
            elif ctype in {"fix", "perf", "refactor", "audio", "balance"}:
                fixes.append(bullet)
            else:
                others.append(bullet)
        else:
            others.append(f"- {header} (`{short}`)")

    lines = [f"## `v{new_ver}` — {level_label} ({date_str})", ""]
    if feats:
        lines.append("### Novidades")
        lines.extend(feats)
        lines.append("")
    if fixes:
        lines.append("### Correções & Ajustes")
        lines.extend(fixes)
        lines.append("")
    if others and not (feats or fixes):
        lines.append("### Alterações")
        lines.extend(others)
        lines.append("")
    elif others:
        lines.append("### Manutenção & Infraestrutura")
        lines.extend(others)
        lines.append("")
    if not (feats or fixes or others):
        lines.append(f"- Pacote sincronizado e verificado para `v{new_ver}`.")
        lines.append("")

    return "\n".join(lines).rstrip() + "\n"


def sync_version_across_files(
    new_ver_tuple: tuple[int, int, int],
    level: str = "patch",
    commits: list[CommitRecord] | None = None,
    root: Path = ROOT,
) -> str:
    new_ver = format_semver(new_ver_tuple)

    # 1. Cargo.toml
    cargo_path = root / "Cargo.toml"
    cargo_txt = cargo_path.read_text(encoding="utf-8")
    cargo_new, n_cargo = re.subn(
        r'^(version\s*=\s*)"[^"]+"',
        rf'\g<1>"{new_ver}"',
        cargo_txt,
        count=1,
        flags=re.M,
    )
    if n_cargo != 1:
        raise RuntimeError("Failed to update version in Cargo.toml")
    cargo_path.write_text(cargo_new, encoding="utf-8")

    # 2. horizon-mod.toml
    hmod_path = root / "horizon-mod.toml"
    hmod_txt = hmod_path.read_text(encoding="utf-8")
    hmod_new, n_hmod = re.subn(
        r'^(version\s*=\s*)"[^"]+"',
        rf'\g<1>"{new_ver}"',
        hmod_txt,
        count=1,
        flags=re.M,
    )
    if n_hmod != 1:
        raise RuntimeError("Failed to update version in horizon-mod.toml")
    hmod_path.write_text(hmod_new, encoding="utf-8")

    # 3. README.md
    readme_path = root / "README.md"
    readme_txt = readme_path.read_text(encoding="utf-8")
    readme_txt = re.sub(
        r"^\*\*v\d+\.\d+\.\d+(\s+—)",
        rf"**v{new_ver}\1",
        readme_txt,
        count=1,
        flags=re.M,
    )
    readme_txt = re.sub(
        r'(horizon-mod\.toml\s+# manifest: id = "just_a_rifle", version )\d+\.\d+\.\d+',
        rf"\g<1>{new_ver}",
        readme_txt,
        count=1,
    )
    readme_txt = re.sub(
        r"(CHANGELOG\.md\s+# version history \(v\d+\.\d+\.\d+\s*->\s*v)\d+\.\d+\.\d+\)",
        rf"\g<1>{new_ver})",
        readme_txt,
        count=1,
    )
    readme_path.write_text(readme_txt, encoding="utf-8")

    # 4. CHANGELOG.md (prepend section only if `## \`v<new_ver>\`` is not already documented)
    changelog_path = root / "CHANGELOG.md"
    changelog_txt = changelog_path.read_text(encoding="utf-8")
    if not re.search(rf"^##\s+`v{re.escape(new_ver)}`", changelog_txt, re.M):
        section = format_changelog_section(new_ver, level, commits or [])
        marker = "\n---\n\n"
        idx = changelog_txt.find(marker)
        if idx >= 0:
            insert_at = idx + len(marker)
            changelog_txt = (
                changelog_txt[:insert_at]
                + section
                + "\n---\n\n"
                + changelog_txt[insert_at:]
            )
        else:
            changelog_txt = changelog_txt.rstrip() + "\n\n---\n\n" + section
        changelog_path.write_text(changelog_txt, encoding="utf-8")

    # 5. docs/index.html static fallback badges
    index_path = root / "docs" / "index.html"
    if index_path.is_file():
        idx_txt = index_path.read_text(encoding="utf-8")
        idx_txt = re.sub(
            r'(<span[^>]*id="dl-badge"[^>]*>)v\d+\.\d+\.\d+(</span>)',
            rf"\g<1>v{new_ver}\2",
            idx_txt,
        )
        idx_txt = re.sub(
            r'(<span[^>]*id="foot-version"[^>]*>)v\d+\.\d+\.\d+(</span>)',
            rf"\g<1>v{new_ver}\2",
            idx_txt,
        )
        index_path.write_text(idx_txt, encoding="utf-8")

    # 6. docs/build-info.json via build_pages.py --sync-docs
    subprocess.run(
        [sys.executable, str(root / "tools" / "build_pages.py"), "--sync-docs"],
        cwd=root,
        check=True,
    )
    return new_ver


def extract_changelog_notes(changelog_path: Path, tag: str) -> str:
    if changelog_path.is_file():
        txt = changelog_path.read_text(encoding="utf-8")
        m = re.search(rf"^##\s+`{re.escape(tag)}`[^\n]*\n(.*?)(?=^##\s+`v|\Z)", txt, re.M | re.S)
        if m and m.group(1).strip():
            body = re.sub(r"(?:\n---\s*)+\Z", "", m.group(1).strip()).strip()
            if body:
                return body
    return f"Automated verified Horizon WASM build for {tag}."


def emit_ci_outputs(bumped: bool, level: str, ver_str: str, root: Path = ROOT) -> None:
    tag = f"v{ver_str}"
    notes = extract_changelog_notes(root / "CHANGELOG.md", tag)
    temp_dir = Path(os.environ.get("RUNNER_TEMP") or "/tmp")
    temp_dir.mkdir(parents=True, exist_ok=True)
    notes_path = temp_dir / "just-a-rifle-release-notes.md"
    notes_path.write_text(notes + "\n", encoding="utf-8")

    values = {
        "bumped": "true" if bumped else "false",
        "level": level,
        "version": ver_str,
        "tag": tag,
        "notes_file": str(notes_path),
    }
    out_file = os.environ.get("GITHUB_OUTPUT")
    if out_file:
        with open(out_file, "a", encoding="utf-8") as fh:
            for k, v in values.items():
                fh.write(f"{k}={v}\n")


def cmd_ci_prepare(mode: str) -> int:
    manifest_ver = read_manifest_version()
    latest = latest_git_semver_tag()
    latest_tag = latest[0] if latest else None
    latest_ver = latest[1] if latest else (0, 0, 0)

    commits = collect_commits_since(latest_tag)

    if mode == "none":
        ver_str = format_semver(manifest_ver)
        print(f"SemVer CI: mode=none -> keeping v{ver_str}")
        emit_ci_outputs(False, "none", ver_str)
        return 0

    if mode in {"patch", "minor", "major"}:
        base = max(manifest_ver, latest_ver)
        target = increment_semver(base, mode)
        ver_str = sync_version_across_files(target, level=mode, commits=commits)
        print(f"SemVer CI: forced {mode} bump -> v{ver_str} (from {format_semver(base)})")
        emit_ci_outputs(True, mode, ver_str)
        return 0

    # `mode == "auto"`:
    # 1. If the PR/commit already manually bumped Cargo.toml above the latest release tag, respect it!
    if latest is not None and manifest_ver > latest_ver:
        ver_str = format_semver(manifest_ver)
        print(
            f"SemVer CI: manifest v{ver_str} is already ahead of latest tag {latest_tag}; publishing v{ver_str} as-is."
        )
        emit_ci_outputs(False, "manual", ver_str)
        return 0

    if latest is None:
        ver_str = format_semver(manifest_ver)
        print(f"SemVer CI: no prior v* tag found; initializing release at v{ver_str}.")
        emit_ci_outputs(False, "initial", ver_str)
        return 0

    level = classify_commits(commits)
    if level == "none":
        ver_str = format_semver(manifest_ver)
        print(
            f"SemVer CI: {len(commits)} commit(s) since {latest_tag} touched only non-mod files; keeping v{ver_str}."
        )
        emit_ci_outputs(False, "none", ver_str)
        return 0

    base = max(manifest_ver, latest_ver)
    target = increment_semver(base, level)
    ver_str = sync_version_across_files(target, level=level, commits=commits)
    print(
        f"SemVer CI: detected '{level}' change across {len(commits)} commit(s) since {latest_tag} -> bumped v{format_semver(base)} -> v{ver_str}"
    )
    emit_ci_outputs(True, level, ver_str)
    return 0


def run_self_tests() -> None:
    assert parse_semver("0.11.0") == (0, 11, 0)
    assert parse_semver("v1.2.3") == (1, 2, 3)
    assert increment_semver((0, 11, 0), "patch") == (0, 11, 1)
    assert increment_semver((0, 11, 4), "minor") == (0, 12, 0)
    assert increment_semver((0, 12, 3), "major") == (1, 0, 0)

    # 1. Docs/Pages-only commits never bump the mod `.hmod` version.
    c_pages = CommitRecord(
        sha="1111111",
        subject="Merge pull request #21 from celso-abreu/branch",
        body="style(pages): minimalist download screen",
        files=("docs/index.html", "docs/styles.css"),
    )
    assert classify_commit(c_pages) == "none"

    c_feat_pages = CommitRecord(
        sha="2222222",
        subject="feat(pages): add sha256 copy button",
        body="",
        files=("docs/app.js", "tools/build_pages.py"),
    )
    assert classify_commit(c_feat_pages) == "none"

    # 2. Basic/bugfix commit touching `src/` or `assets/` -> PATCH (3rd digit).
    c_fix = CommitRecord(
        sha="3333333",
        subject="Merge pull request #22 from celso-abreu/branch",
        body="fix(tp-audio): 3rd-person rifle poses & remove arrow hit sound",
        files=("src/lib.rs", "assets/just_a_rifle/items/winchester_1873.json"),
    )
    assert classify_commit(c_fix) == "patch"

    # Plain non-conventional message touching `src/` also defaults safely to PATCH.
    c_plain = CommitRecord(
        sha="4444444",
        subject="Ajusta recuo da Winchester em F5",
        body="",
        files=("src/pose.rs",),
    )
    assert classify_commit(c_plain) == "patch"

    # 3. Medium/feature commit touching `src/` or `data/` -> MINOR (2nd digit).
    c_feat = CommitRecord(
        sha="5555555",
        subject="Merge pull request #25 from celso-abreu/branch",
        body="feat(ballistics): add brass reloading bench",
        files=("src/server.rs", "data/just_a_rifle/recipe/reloading.json"),
    )
    assert classify_commit(c_feat) == "minor"

    # 4. Advanced/breaking commit (`!:` or `BREAKING CHANGE:` or `[major]`) -> MAJOR (1st digit).
    c_major_bang = CommitRecord(
        sha="6666666",
        subject="feat(gunsmith)!: complete v1.0 attachment & ammunition overhaul",
        body="",
        files=("src/lib.rs",),
    )
    assert classify_commit(c_major_bang) == "major"

    c_major_tag = CommitRecord(
        sha="7777777",
        subject="Lançamento oficial 1.0 [major]",
        body="",
        files=("docs/index.html",),
    )
    assert classify_commit(c_major_tag) == "major"

    # 5. Highest severity wins across a range of commits.
    assert classify_commits([c_pages, c_fix]) == "patch"
    assert classify_commits([c_pages, c_fix, c_feat]) == "minor"
    assert classify_commits([c_fix, c_feat, c_major_bang]) == "major"

    # 6. Release commits are ignored to prevent recursive bumps.
    c_rel = CommitRecord(
        sha="8888888",
        subject="chore(release): v0.11.1 [skip ci]",
        body="",
        files=("Cargo.toml", "horizon-mod.toml"),
    )
    assert classify_commit(c_rel) == "none"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_analyze = sub.add_parser("analyze", help="Inspect commits since latest v* tag and print next version")
    p_analyze.add_argument("--base", default=None, help="Override base git ref (default: latest v* tag)")

    p_bump = sub.add_parser("bump", help="Bump version across all project manifests & docs")
    p_bump.add_argument(
        "target",
        help="Bump level ('patch', 'minor', 'major') or explicit version ('X.Y.Z')",
    )

    p_ci = sub.add_parser("ci-prepare", help="Run automated SemVer check & sync before CI WASM build")
    p_ci.add_argument(
        "--mode",
        choices=["auto", "patch", "minor", "major", "none"],
        default="auto",
    )

    sub.add_parser("self-test", help="Run built-in unit tests for SemVer & Conventional Commits rules")

    args = parser.parse_args()

    if args.cmd == "self-test":
        run_self_tests()
        print("OK: semver_release.py self-tests passed.")
        return 0

    if args.cmd == "analyze":
        manifest_ver = read_manifest_version()
        latest = latest_git_semver_tag()
        base_ref = args.base or (latest[0] if latest else None)
        commits = collect_commits_since(base_ref)
        lvl = classify_commits(commits)
        nxt = increment_semver(manifest_ver, lvl)
        print(f"Manifest version : v{format_semver(manifest_ver)}")
        print(f"Latest git tag   : {latest[0] if latest else 'none'}")
        print(f"Commits analyzed : {len(commits)} (since {base_ref or 'root'})")
        print(f"Detected level   : {lvl}")
        print(f"Next version     : v{format_semver(nxt)}")
        return 0

    if args.cmd == "bump":
        cur = read_manifest_version()
        latest = latest_git_semver_tag()
        commits = collect_commits_since(latest[0] if latest else None)
        if args.target in {"patch", "minor", "major"}:
            nxt = increment_semver(cur, args.target)
            lvl = args.target
        else:
            nxt = parse_semver(args.target)
            lvl = (
                "major"
                if nxt[0] > cur[0]
                else ("minor" if nxt[1] > cur[1] else "patch")
            )
        ver_str = sync_version_across_files(nxt, level=lvl, commits=commits)
        print(f"Synchronized version v{format_semver(cur)} -> v{ver_str}")
        return 0

    if args.cmd == "ci-prepare":
        return cmd_ci_prepare(args.mode)

    return 1


if __name__ == "__main__":
    raise SystemExit(main())
