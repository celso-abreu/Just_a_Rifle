#!/usr/bin/env python3
"""Multi-Mod Hub catalog builder & non-destructive publisher for `celso-abreu/horizon-mods`.

Architecture:
  - Private Development Repositories (one per mod, e.g. `Just_a_Rifle`):
    Hold Rust source (`src/`), Blockbench `.bbmodel` files, internal scripts (`tools/`), and Wasm CI.
  - Public Multi-Mod Hub Repository (`celso-abreu/horizon-mods`):
    Hosts the Modrinth-inspired Horizon Mods portal (`docs/`), per-mod metadata & changelogs under
    `docs/mods/<mod_id>/`, master `docs/catalog.json`, issue templates, and namespaced GitHub
    Releases (`<mod_id>-v<version>` carrying `<mod_id>.hmod` + `.sha256`).

Key guarantees:
  1. Non-destructive Multi-Mod Merge (`--merge-into <cloned_hub_dir>`): updates ONLY
     `docs/mods/<this_mod_id>/` + portal shell files, preserving all other mods in `docs/mods/*/`
     and rebuilding `docs/catalog.json` + Hub `README.md` across every published mod.
  2. Strict Security Leak Guard (`assert_no_private_files`): blocks any `.rs`, `.bbmodel`, `.py`,
     `.wasm`, `Cargo.toml`, `horizon-mod.toml`, or `NEXT.md` from ever entering the public Hub.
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
DEFAULT_COMMUNITY_REPO = "celso-abreu/horizon-mods"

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


def parse_toml_list(text: str, key: str) -> list[str]:
    m = re.search(rf"^{re.escape(key)}\s*=\s*\[([^\]]*)\]", text, re.M)
    if not m:
        return []
    return re.findall(r'"([^"]+)"', m.group(1))


def git_head_short(root: Path = ROOT) -> str:
    try:
        out = subprocess.check_output(
            ["git", "rev-parse", "--short=7", "HEAD"],
            cwd=root,
            stderr=subprocess.DEVNULL,
            text=True,
        ).strip()
        return out or "main"
    except Exception:
        return "main"


def git_head_date_iso(root: Path = ROOT) -> str:
    try:
        out = subprocess.check_output(
            ["git", "log", "-1", "--format=%cI"],
            cwd=root,
            stderr=subprocess.DEVNULL,
            text=True,
        ).strip()
        if out:
            return out
    except Exception:
        pass
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def parse_changelog_entries(changelog_text: str, mod_id: str, community_repo: str) -> list[dict[str, object]]:
    """Extracts structured version entries from `CHANGELOG.md` (`## \`vX.Y.Z\` — Label (Date)`)."""
    entries: list[dict[str, object]] = []
    pattern = re.compile(
        r"^##\s+`v(\d+\.\d+\.\d+)`\s*(?:—|-)\s*([^\n(]+?)(?:\s*\((\d{4}-\d{2}-\d{2})\))?\s*$\n(.*?)(?=^##\s+`v|\Z)",
        re.M | re.S,
    )
    for m in pattern.finditer(changelog_text):
        ver = m.group(1).strip()
        label = m.group(2).strip()
        date_str = (m.group(3) or "").strip() or None
        raw_body = re.sub(r"(?:\n---\s*)+\Z", "", m.group(4).strip()).strip()

        low_lbl = label.lower()
        if "major" in low_lbl:
            channel = "major"
        elif "minor" in low_lbl or "funcionalidades" in low_lbl or "feature" in low_lbl:
            channel = "minor"
        else:
            channel = "patch"

        release_tag = f"{mod_id}-v{ver}"
        entries.append(
            {
                "version": ver,
                "tag": f"v{ver}",
                "release_tag": release_tag,
                "label": label,
                "channel": channel,
                "date": date_str,
                "notes_markdown": raw_body,
                "download_url": (
                    f"https://github.com/{community_repo}/releases/download/{release_tag}/{mod_id}.hmod"
                ),
            }
        )
    return entries


def build_just_a_rifle_entry(
    community_repo: str,
    hmod_path: Path | None,
    include_timestamp: bool,
    root: Path = ROOT,
) -> dict[str, object]:
    validate_repo_slug(community_repo)
    cargo_txt = (root / "Cargo.toml").read_text(encoding="utf-8")
    hmod_txt = (root / "horizon-mod.toml").read_text(encoding="utf-8")
    changelog_txt = (root / "CHANGELOG.md").read_text(encoding="utf-8")

    version = parse_toml_str(cargo_txt, "version")
    mod_id = parse_toml_str(hmod_txt, "id")
    name = parse_toml_str(hmod_txt, "name")
    authors = parse_toml_list(hmod_txt, "authors") or ["celso-abreu"]
    license_name = parse_toml_str(hmod_txt, "license")
    api_line = parse_toml_str(hmod_txt, "api")
    side = parse_toml_str(hmod_txt, "side")
    capabilities = parse_toml_list(hmod_txt, "capabilities")

    sdk_match = re.search(r'^sdk\s*=\s*"([0-9a-f]{40})"', cargo_txt, re.M)
    if not sdk_match:
        raise ValueError("Missing sdk commit in Cargo.toml")
    sdk_commit = sdk_match.group(1)

    tag = f"v{version}"
    release_tag = f"{mod_id}-{tag}"
    hmod_filename = f"{mod_id}.hmod"

    size_bytes: int | None = None
    sha256_hex: str | None = None
    if hmod_path is not None and hmod_path.is_file():
        raw = hmod_path.read_bytes()
        size_bytes = len(raw)
        sha256_hex = hashlib.sha256(raw).hexdigest()

    updated_at = (
        datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        if include_timestamp
        else (parse_changelog_entries(changelog_txt, mod_id, community_repo)[0].get("date") or "2026-11-22")
    )
    changelog_versions = parse_changelog_entries(changelog_txt, mod_id, community_repo)

    return {
        "id": mod_id,
        "slug": "just-a-rifle",
        "name": name,
        "version": version,
        "tag": tag,
        "release_tag": release_tag,
        "runtime": "wasm",
        "runtime_label": "WASM .hmod",
        "side": side,
        "api": api_line,
        "capabilities": capabilities,
        "minecraft_version": "26.3",
        "minecraft_target": "Java Edition 26.3 (Horizon)",
        "sdk_commit": sdk_commit,
        "sdk_short": sdk_commit[:7],
        "authors": authors,
        "license": license_name,
        "featured": True,
        "updated_at": updated_at,
        "git_sha": git_head_short(root) if include_timestamp else None,
        "icon_url": f"./mods/{mod_id}/icon.png",
        "changelog_url": f"./mods/{mod_id}/CHANGELOG.md",
        "sound_credits_url": f"./mods/{mod_id}/SOUND-CREDITS.md",
        "hmod_filename": hmod_filename,
        "hmod_size_bytes": size_bytes,
        "hmod_sha256": sha256_hex,
        "download_url": (
            f"https://github.com/{community_repo}/releases/download/{release_tag}/{hmod_filename}"
        ),
        "releases_page_url": f"https://github.com/{community_repo}/releases",
        "issues_url": f"https://github.com/{community_repo}/issues",
        "repo": community_repo,
        "repo_url": f"https://github.com/{community_repo}",
        "categories": [
            "combat",
            "cavalry",
            "audio",
            "world",
            "storage",
        ],
        "tags": [
            "winchester-1873",
            ".44-40",
            "lever-action",
            "3d-audio",
            "cavalry",
            "ballistics",
            "wasm",
        ],
        "i18n": {
            "pt": {
                "tagline": "Uma única carabina de alavanca Winchester 1873 (.44-40 WCF) meticulosamente construída para o Horizon — leve, sem gunpacks inchados e 100% WebAssembly.",
                "summary_points": [
                    {
                        "title": "Rig 3D Articulado & Cinemática de Molas",
                        "body": "Alavanca, cão, gatilho, janela lateral King's (loading gate), cartucho .44-40 visível e ejeção física de estojos de latão em 1ª e 3ª pessoa (F5 e multiplayer), com braços adaptados automaticamente para skins wide e slim."
                    },
                    {
                        "title": "Balística .44-40 & Mundo Reativo",
                        "body": "Projéteis a 300 m/s com headshots 1.5× (14 base / 21 crítico via ray-AABB sub-tick), perfuração de folhagem/vidraça/teia, ricochetes rasantes com faíscas, alavancas, botões, lanternas pendentes, velas, sinos, TNT e aquecimento do cano com têmpera na água."
                    },
                    {
                        "title": "Cavalaria & Alforjes de Carga",
                        "body": "Coldre de sela 3D (tecla G ou Agachar + Botão Direito) em cavalos, mulas, burros e camelos selados, reabastecimento direto dos baús de mulas/lhamas próximas ao apertar R e cadência de galope em sela."
                    },
                    {
                        "title": "Acústica Espacial 3D (48 kHz CC0)",
                        "body": "Estalo supersônico N-wave, whiz Doppler na passagem próxima, ecos dinâmicos de caverna vs. vale com atraso real a 340 m/s e concussão interna configurável."
                    },
                    {
                        "title": "Exposição de Armaria & Configs",
                        "body": "Escala real em Molduras (~0.98 bloco), rack horizontal exclusivo nas 3 vagas das Estantes de Madeira, ponta do cano aparente em Vasos Decorados, 15 conquistas, loot em estruturas e 33 opções no menu Mods."
                    }
                ],
                "controls": [
                    {"action": "Mirar na alça e massa (ADS)", "keys": "Segurar Botão Direito"},
                    {"action": "Disparar .44-40 WCF", "keys": "Botão Esquerdo"},
                    {"action": "Recarregar pela janela lateral", "keys": "R (puxa também de mulas/lhamas com baú)"},
                    {"action": "Guardar / Sacar do Coldre da Sela", "keys": "G ou Agachar + Botão Direito na montaria"},
                    {"action": "Inspecionar a carabina", "keys": "I"},
                    {"action": "Bandoleira diagonal nas costas (3ª pessoa)", "keys": "F (trocar para mão secundária)"}
                ],
                "crafting_note": "Fabricada na bancada com barras de ferro, tábuas de carvalho, graveto e gancho de armadilha; cartuchos .44-40 usam pólvora, barra de cobre e pepita de ferro (também encontrados em minas abandonadas, postos pillager, mansões e templos)."
            },
            "en": {
                "tagline": "A single finely crafted Winchester 1873 (.44-40 WCF) lever-action carbine for Horizon — zero gunpack bloat, pure sandboxed WebAssembly.",
                "summary_points": [
                    {
                        "title": "Articulated 3D Rig & Second-Order Springs",
                        "body": "Animated lever, hammer, trigger, King's side loading gate, visible .44-40 cartridge, and 3D brass casing ejection across 1st-person, F5, and multiplayer with automatic wide/slim skin arms."
                    },
                    {
                        "title": ".44-40 Terminal Ballistics & Reactive World",
                        "body": "300 m/s projectiles with 1.5× sub-tick ray-AABB headshots (14 base / 21 crit), leaf/pane/cobweb perforation, shallow grazing ricochets, mechanical lever & button hits, hanging lanterns, candles, bells, TNT priming, and barrel heat water quenching."
                    },
                    {
                        "title": "3D Saddle Scabbards & Pack Resupply",
                        "body": "Stow or draw your rifle from a 3D leather saddle scabbard (G or Sneak + Right-Click) on saddled mounts, and resupply .44-40 rounds straight from nearby chested mules, donkeys, or llamas on R."
                    },
                    {
                        "title": "3D Spatial Acoustics (48 kHz CC0)",
                        "body": "Supersonic N-wave bullet cracks, closest-approach Doppler whizzes, sky-probed cave slapback vs. rolling valley echoes with 340 m/s arrival delay, and indoor blast concussion."
                    },
                    {
                        "title": "Armory Display, Loot & 33 Settings",
                        "body": "True carbine scale in Item Frames, exclusive 3-slot horizontal gun-rack on Wooden Shelves, subtle muzzle tip peeking out of Decorated Pots, 15 advancements, structure loot, and a 33-option Mod Config."
                    }
                ],
                "controls": [
                    {"action": "Aim Down Sights (ADS)", "keys": "Hold Right Click"},
                    {"action": "Fire .44-40 WCF round", "keys": "Left Click"},
                    {"action": "Reload via side loading gate", "keys": "R (also draws from nearby chested pack mounts)"},
                    {"action": "Stow / Draw from Saddle Scabbard", "keys": "G or Sneak + Right-Click saddled mount"},
                    {"action": "Weapon Inspection", "keys": "I"},
                    {"action": "Diagonal Back Sling (3rd-person)", "keys": "F (swap to off-hand)"}
                ],
                "crafting_note": "Crafted with iron ingots, oak planks, a stick, and a tripwire hook; .44-40 cartridges use gunpowder, a copper ingot, and an iron nugget (also found in mineshafts, outposts, mansions, dungeons, and desert pyramids)."
            }
        },
        "versions": changelog_versions,
    }


def build_legacy_build_info(mod_entry: dict[str, object]) -> dict[str, object]:
    """Keeps `docs/build-info.json` synchronized for scripts/tools inspecting the hub."""
    community_repo = str(mod_entry["repo"])
    mod_id = str(mod_entry["id"])
    tag = str(mod_entry["tag"])
    release_tag = str(mod_entry["release_tag"])
    hmod_filename = str(mod_entry["hmod_filename"])
    return {
        "mod_id": mod_id,
        "name": mod_entry["name"],
        "version": mod_entry["version"],
        "tag": tag,
        "release_tag": release_tag,
        "repo": community_repo,
        "pages_url": pages_url_for(community_repo),
        "sdk_commit": mod_entry["sdk_commit"],
        "sdk_short": mod_entry["sdk_short"],
        "minecraft_target": mod_entry["minecraft_target"],
        "git_sha": mod_entry.get("git_sha"),
        "built_at_utc": mod_entry.get("updated_at") if mod_entry.get("git_sha") else None,
        "hmod_filename": hmod_filename,
        "has_bundled_hmod": False,
        "bundled_download_url": None,
        "bundled_versioned_url": None,
        "release_latest_url": str(mod_entry["download_url"]),
        "release_tagged_url": str(mod_entry["download_url"]),
        "releases_page_url": f"https://github.com/{community_repo}/releases",
        "repo_url": f"https://github.com/{community_repo}",
        "hmod_size_bytes": mod_entry.get("hmod_size_bytes"),
        "hmod_sha256": mod_entry.get("hmod_sha256"),
    }


def rebuild_catalog_from_mods_dir(
    docs_dir: Path,
    community_repo: str,
    include_timestamp: bool,
) -> dict[str, object]:
    mods_root = docs_dir / "mods"
    mods_list: list[dict[str, object]] = []
    if mods_root.is_dir():
        for mod_json_path in sorted(mods_root.glob("*/mod.json")):
            data = json.loads(mod_json_path.read_text(encoding="utf-8"))
            mods_list.append(data)

    mods_list.sort(
        key=lambda m: (
            1 if m.get("featured") else 0,
            str(m.get("updated_at") or ""),
            str(m.get("name") or ""),
        ),
        reverse=True,
    )

    catalog = {
        "schema": 1,
        "hub_name": "Horizon Mods",
        "hub_repo": community_repo,
        "pages_url": pages_url_for(community_repo),
        "updated_at_utc": (
            datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
            if include_timestamp
            else None
        ),
        "mods": mods_list,
    }
    (docs_dir / "catalog.json").write_text(
        json.dumps(catalog, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    return catalog


def render_hub_readme(catalog: dict[str, object]) -> str:
    community_repo = str(catalog["hub_repo"])
    pages_url = str(catalog["pages_url"])
    mods: list[dict[str, object]] = list(catalog.get("mods") or [])

    rows: list[str] = []
    for m in mods:
        mod_id = str(m["id"])
        name = str(m["name"])
        ver = str(m["version"])
        mc = str(m.get("minecraft_version") or "26.3")
        runtime = str(m.get("runtime_label") or "WASM .hmod")
        tagline_pt = (
            m.get("i18n", {}).get("pt", {}).get("tagline")
            or m.get("tagline")
            or ""
        )
        dl_url = str(m["download_url"])
        portal_mod_url = f"{pages_url}#/mod/{mod_id}"
        rows.append(
            f"| **[`{name}`]({portal_mod_url})** | `v{ver}` | `{runtime}` · MC `{mc}` | {tagline_pt} | **[Baixar `.hmod`]({dl_url})** |"
        )

    table_md = (
        "| Mod | Versão | Ambiente | Resumo | Download Direto |\n"
        "| :--- | :--- | :--- | :--- | :--- |\n"
        + ("\n".join(rows) if rows else "| *(Em breve)* | — | — | Nenhum mod publicado ainda. | — |")
    )

    return f"""# Horizon Mods — Catálogo Oficial & Comunidade

**[🌐 Abrir Portal de Mods (Estilo Modrinth)]({pages_url})** · **[📦 Todas as Releases](https://github.com/{community_repo}/releases)** · **[🐛 Reportar Bug / Sugerir Ideia](https://github.com/{community_repo}/issues/new/choose)**

Central pública oficial de mods criados por **celso-abreu** para o **[Horizon](https://github.com/horizon-rust/horizon)** (*Minecraft: Java Edition em Rust*). Todos os pacotes WebAssembly (`.hmod`) são verificados automaticamente via CI com hash `SHA-256` e prontos para jogar sem exigir compilação ou permissão de código nativo.

---

## Mods Disponíveis ({len(mods)})

{table_md}

---

## Como Instalar Qualquer Mod `.hmod` no Horizon

1. Acesse o **[Portal Horizon Mods]({pages_url})** (ou clique em **Baixar `.hmod`** na tabela acima).
2. Abra o **Horizon Launcher**, selecione sua instância e clique em **Open the instance folder**.
3. Mova o arquivo `<mod>.hmod` baixado para dentro da pasta **`horizon-mods/`** *(crie a pasta caso ainda não exista)*.
4. Inicie o jogo normalmente.

> **Nota:** Não utilize o botão *"Add a native mod from GitHub"* do Launcher para pacotes `.hmod` WebAssembly — esse diálogo é exclusivo para mods em código nativo não empacotados.

---

## Suporte, Bugs e Sugestões

Use a aba **[Issues](https://github.com/{community_repo}/issues/new/choose)** deste repositório para relatar problemas ou sugerir melhorias para qualquer mod do catálogo (informando o nome e a versão do mod no formulário).

---

## Propriedade Intelectual & Licenças

Salvo indicação expressa em contrário na pasta individual do mod (`docs/mods/<id>/`), todos os mods, modelos 3D, texturas e binários distribuídos neste catálogo são protegidos por **Todos os Direitos Reservados (`All Rights Reserved` — veja [`LICENSE`](./LICENSE))**, sendo permitido o download gratuito dos arquivos `.hmod` oficiais exclusivamente para uso pessoal em jogo. Créditos de áudios em Domínio Público / CC0 constam em `docs/mods/<id>/SOUND-CREDITS.md`.
"""


def rewrite_portal_html_links(html: str, version: str, community_repo: str) -> str:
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
    return html


def write_mod_bundle_into_docs(
    docs_dir: Path,
    mod_entry: dict[str, object],
    root: Path = ROOT,
) -> None:
    mod_id = str(mod_entry["id"])
    mod_dir = docs_dir / "mods" / mod_id
    mod_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(root / "icon.png", mod_dir / "icon.png")
    shutil.copy2(root / "CHANGELOG.md", mod_dir / "CHANGELOG.md")
    shutil.copy2(root / "SOUND-CREDITS.md", mod_dir / "SOUND-CREDITS.md")
    (mod_dir / "mod.json").write_text(
        json.dumps(mod_entry, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )


def sync_manifest_urls(community_repo: str, root: Path = ROOT) -> None:
    validate_repo_slug(community_repo)
    pages_url = f"{pages_url_for(community_repo)}#/mod/just_a_rifle"
    issues_url = f"https://github.com/{community_repo}/issues"
    hmod_path = root / "horizon-mod.toml"
    txt = hmod_path.read_text(encoding="utf-8")
    txt = re.sub(r'^(homepage\s*=\s*)"[^"]+"', rf'\g<1>"{pages_url}"', txt, count=1, flags=re.M)
    txt = re.sub(r'^(issues\s*=\s*)"[^"]+"', rf'\g<1>"{issues_url}"', txt, count=1, flags=re.M)
    hmod_path.write_text(txt, encoding="utf-8")


def sync_template(community_repo: str, root: Path = ROOT) -> dict[str, object]:
    mod_entry = build_just_a_rifle_entry(
        community_repo=community_repo,
        hmod_path=None,
        include_timestamp=False,
        root=root,
    )
    version = str(mod_entry["version"])
    docs_dir = root / "community" / "docs"
    (docs_dir / "assets").mkdir(parents=True, exist_ok=True)
    shutil.copy2(root / "icon.png", docs_dir / "assets" / "icon.png")
    (docs_dir / ".nojekyll").write_text("", encoding="utf-8")

    write_mod_bundle_into_docs(docs_dir, mod_entry, root=root)
    catalog = rebuild_catalog_from_mods_dir(
        docs_dir=docs_dir,
        community_repo=community_repo,
        include_timestamp=False,
    )

    index_path = docs_dir / "index.html"
    if index_path.is_file():
        index_path.write_text(
            rewrite_portal_html_links(
                index_path.read_text(encoding="utf-8"),
                version=version,
                community_repo=community_repo,
            ),
            encoding="utf-8",
        )

    legacy_info = build_legacy_build_info(mod_entry)
    (docs_dir / "build-info.json").write_text(
        json.dumps(legacy_info, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )

    (root / "community" / "README.md").write_text(
        render_hub_readme(catalog),
        encoding="utf-8",
    )
    return mod_entry


def assert_no_private_files(export_dir: Path) -> None:
    """Fails immediately if any private source, model, manifest, or tool file is present."""
    for path in export_dir.rglob("*"):
        if not path.is_file():
            continue
        rel = path.relative_to(export_dir).as_posix()
        if rel.startswith(".git/"):
            continue
        if path.name in FORBIDDEN_FILENAMES:
            raise AssertionError(f"SECURITY BLOCK: private file {rel!r} found in Community Hub!")
        if path.suffix.lower() in FORBIDDEN_SUFFIXES:
            raise AssertionError(
                f"SECURITY BLOCK: private source/model file {rel!r} ({path.suffix}) found in Community Hub!"
            )
        if rel.startswith(("src/", "models/", "tools/", "data/", "assets/just_a_rifle/")):
            raise AssertionError(f"SECURITY BLOCK: internal directory {rel!r} found in Community Hub!")


def merge_into_hub_repo(
    hub_dir: Path,
    community_repo: str,
    hmod_path: Path | None = None,
    include_timestamp: bool = True,
    root: Path = ROOT,
) -> dict[str, object]:
    """Non-destructively updates the portal shell + `docs/mods/just_a_rifle/` inside `hub_dir`,
    preserving any other mods already present under `hub_dir/docs/mods/*/`!
    """
    validate_repo_slug(community_repo)
    hub_dir.mkdir(parents=True, exist_ok=True)

    mod_entry = build_just_a_rifle_entry(
        community_repo=community_repo,
        hmod_path=hmod_path,
        include_timestamp=include_timestamp,
        root=root,
    )
    version = str(mod_entry["version"])

    # 1. Copy Hub infrastructure (`.github/`, `.gitignore`, `LICENSE`) without deleting `docs/mods/*`
    shutil.copy2(root / "community" / ".gitignore", hub_dir / ".gitignore")
    shutil.copy2(root / "LICENSE", hub_dir / "LICENSE")
    shutil.copytree(root / "community" / ".github", hub_dir / ".github", dirs_exist_ok=True)

    # 2. Update Portal shell files in `docs/` (`index.html`, `styles.css`, `app.js`, `assets/`, `.nojekyll`)
    docs_src = root / "community" / "docs"
    docs_out = hub_dir / "docs"
    docs_out.mkdir(parents=True, exist_ok=True)
    for shell_file in ("index.html", "styles.css", "app.js", ".nojekyll"):
        src_f = docs_src / shell_file
        if src_f.is_file():
            shutil.copy2(src_f, docs_out / shell_file)
    if (docs_src / "assets").is_dir():
        shutil.copytree(docs_src / "assets", docs_out / "assets", dirs_exist_ok=True)
    (docs_out / "assets").mkdir(parents=True, exist_ok=True)
    shutil.copy2(root / "icon.png", docs_out / "assets" / "icon.png")

    # 3. Write/update ONLY this mod's directory (`docs/mods/just_a_rifle/`)
    target_mod_dir = docs_out / "mods" / str(mod_entry["id"])
    if target_mod_dir.exists():
        shutil.rmtree(target_mod_dir)
    write_mod_bundle_into_docs(docs_out, mod_entry, root=root)

    # 4. Rebuild `docs/catalog.json` across ALL `docs/mods/*/mod.json` present in `hub_dir`!
    catalog = rebuild_catalog_from_mods_dir(
        docs_dir=docs_out,
        community_repo=community_repo,
        include_timestamp=include_timestamp,
    )

    index_out = docs_out / "index.html"
    if index_out.is_file():
        index_out.write_text(
            rewrite_portal_html_links(
                index_out.read_text(encoding="utf-8"),
                version=version,
                community_repo=community_repo,
            ),
            encoding="utf-8",
        )

    legacy_info = build_legacy_build_info(mod_entry)
    (docs_out / "build-info.json").write_text(
        json.dumps(legacy_info, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )

    # 5. Regenerate multi-mod root `README.md` listing every mod in `catalog.json`
    (hub_dir / "README.md").write_text(
        render_hub_readme(catalog),
        encoding="utf-8",
    )

    # 6. Remove legacy single-mod root files if any existed from older schema
    for obsolete_root in ("CHANGELOG.md", "SOUND-CREDITS.md"):
        obs = hub_dir / obsolete_root
        if obs.is_file():
            obs.unlink()

    # 7. Mandatory security leak verification
    assert_no_private_files(hub_dir)
    return mod_entry


def export_community_repo(
    out_dir: Path,
    community_repo: str,
    hmod_path: Path | None = None,
    include_timestamp: bool = True,
    root: Path = ROOT,
) -> dict[str, object]:
    if out_dir.exists():
        shutil.rmtree(out_dir)
    return merge_into_hub_repo(
        hub_dir=out_dir,
        community_repo=community_repo,
        hmod_path=hmod_path,
        include_timestamp=include_timestamp,
        root=root,
    )


def run_self_tests() -> None:
    assert pages_url_for("celso-abreu/horizon-mods") == (
        "https://celso-abreu.github.io/horizon-mods/"
    )
    with tempfile.TemporaryDirectory() as tmp:
        hub_path = Path(tmp) / "horizon_mods_hub"

        # Simulate an ALREADY EXISTING second mod in `celso-abreu/horizon-mods`
        other_mod_dir = hub_path / "docs" / "mods" / "frontier_lantern"
        other_mod_dir.mkdir(parents=True, exist_ok=True)
        (other_mod_dir / "mod.json").write_text(
            json.dumps(
                {
                    "id": "frontier_lantern",
                    "slug": "frontier-lantern",
                    "name": "Frontier Lantern",
                    "version": "0.1.0",
                    "tag": "v0.1.0",
                    "release_tag": "frontier_lantern-v0.1.0",
                    "runtime": "wasm",
                    "runtime_label": "WASM .hmod",
                    "side": "both",
                    "minecraft_version": "26.3",
                    "featured": False,
                    "updated_at": "2026-11-01",
                    "download_url": "https://github.com/celso-abreu/horizon-mods/releases/download/frontier_lantern-v0.1.0/frontier_lantern.hmod",
                    "i18n": {"pt": {"tagline": "Lanterna de cinto para exploração."}},
                }
            ),
            encoding="utf-8",
        )

        meta = merge_into_hub_repo(
            hub_dir=hub_path,
            community_repo="celso-abreu/horizon-mods",
            hmod_path=None,
            include_timestamp=False,
        )
        assert str(meta["release_tag"]).startswith("just_a_rifle-v")
        assert (hub_path / "README.md").is_file()
        assert (hub_path / "LICENSE").is_file()
        assert (hub_path / "docs" / "index.html").is_file()
        assert (hub_path / "docs" / "catalog.json").is_file()
        assert (hub_path / "docs" / "mods" / "just_a_rifle" / "mod.json").is_file()
        assert (hub_path / "docs" / "mods" / "just_a_rifle" / "CHANGELOG.md").is_file()
        # Non-destructive guarantee: `frontier_lantern` MUST still exist and be in `catalog.json`!
        assert (hub_path / "docs" / "mods" / "frontier_lantern" / "mod.json").is_file()
        cat = json.loads((hub_path / "docs" / "catalog.json").read_text(encoding="utf-8"))
        mod_ids = {m["id"] for m in cat["mods"]}
        assert mod_ids == {"just_a_rifle", "frontier_lantern"}, f"Unexpected catalog mods: {mod_ids}"
        readme_md = (hub_path / "README.md").read_text(encoding="utf-8")
        assert "Just a Rifle" in readme_md and "Frontier Lantern" in readme_md

        # Security leak guard check
        leaked_rs = hub_path / "leaked.rs"
        leaked_rs.write_text("fn secret() {}", encoding="utf-8")
        try:
            assert_no_private_files(hub_path)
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
        help=f"Target public Multi-Mod Hub GitHub repo 'owner/name' (default: {default_slug})",
    )
    parser.add_argument(
        "--sync-template",
        action="store_true",
        help="Synchronize community/ template files with Cargo.toml, horizon-mod.toml & CHANGELOG.md",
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
        help="Export a clean standalone Multi-Mod Hub directory to this path",
    )
    parser.add_argument(
        "--merge-into",
        type=Path,
        default=None,
        help="Non-destructively update this mod inside an existing cloned Multi-Mod Hub repository",
    )
    parser.add_argument(
        "--hmod",
        type=Path,
        default=None,
        help="Optional compiled .hmod file to record size & SHA-256 in mod.json & catalog.json",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run built-in Multi-Mod merge & security-leak unit tests",
    )
    args = parser.parse_args()

    if args.self_test:
        run_self_tests()
        print("OK: build_community.py multi-mod merge & security leak guards passed.")
        return

    if args.sync_manifest_urls:
        sync_manifest_urls(args.community_repo)
        print(f"Synced horizon-mod.toml homepage/issues -> {args.community_repo}")

    if args.sync_template:
        meta = sync_template(args.community_repo)
        print(
            f"Synced community/ multi-mod template -> {meta['name']} {meta['tag']} "
            f"(hub={args.community_repo})"
        )

    if args.export is not None:
        meta = export_community_repo(
            out_dir=args.export,
            community_repo=args.community_repo,
            hmod_path=args.hmod,
            include_timestamp=True,
        )
        print(
            f"Exported sanitized Hub to {args.export} -> "
            f"{meta['name']} {meta['release_tag']} (hub={args.community_repo})"
        )

    if args.merge_into is not None:
        meta = merge_into_hub_repo(
            hub_dir=args.merge_into,
            community_repo=args.community_repo,
            hmod_path=args.hmod,
            include_timestamp=True,
        )
        print(
            f"Merged {meta['id']} ({meta['release_tag']}) non-destructively into {args.merge_into}"
        )


if __name__ == "__main__":
    main()
