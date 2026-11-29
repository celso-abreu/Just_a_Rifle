# Just a Rifle — Repositório de Desenvolvimento (Privado)

> **USO INTERNO DE DESENVOLVIMENTO · TODOS OS DIREITOS RESERVADOS (`LICENSE`)**
> Este repositório contém o código-fonte Rust (`src/`), o modelo 3D editável do Blockbench (`models/winchester_1873.bbmodel`), os scripts internos de conversão/verificação (`tools/`) e a pipeline privada de compilação WebAssembly.
> Os jogadores e a comunidade acessam **exclusivamente** o **Repositório Público de Comunidade**, que recebe apenas o binário compilado `just_a_rifle.hmod`, o site de download e as notas de versão.

**v0.12.0 — Repositório de engenharia da carabina Winchester 1873 (`.44-40 WCF`) para Horizon (Minecraft: Java Edition 26.3, SDK `f1bb66f`).**

---

## Arquitetura de 2 Repositórios (`Desenvolvimento` ➔ `Comunidade`)

| Camada | Repositório de Desenvolvimento *(Este repo — Privado)* | Repositório de Comunidade *(Público)* |
| :--- | :--- | :--- |
| **Visibilidade** | **Privado** (`All Rights Reserved`) | **Público** |
| **Conteúdo** | `src/*.rs`, `models/*.bbmodel`, `assets/`, `data/`, `tools/*.py`, `Cargo.toml`, `horizon-mod.toml`, `NEXT.md` | `docs/` (GitHub Pages), `README.md` público, `CHANGELOG.md`, `LICENSE`, `SOUND-CREDITS.md`, templates de Issues e Releases `.hmod` |
| **Compilação** | GitHub Actions compila `mod.wasm` + `just_a_rifle.hmod` e roda testes | Nenhuma compilação Rust; apenas publica `docs/` no GitHub Pages em ~8s |
| **Proteção de IP** | `tools/build_community.py` bloqueia qualquer arquivo `.rs`, `.bbmodel`, `.py`, `.wasm` solto ou `Cargo.toml` antes da exportação | Comunidade vê somente o pacote final `.hmod` nas Releases + changelogs |

### Fluxo Automático de Publicação (`publish-community.yml`)
1. Durante o desenvolvimento, branches de trabalho rodam apenas `.github/workflows/build-mod.yml`, gerando artefatos internos de teste (`just_a_rifle-hmod`) sem tocar na comunidade.
2. Ao fazer merge/push na `main` (ou acionar **Actions > Release & Sync Community** manualmente):
   - `tools/semver_release.py` calcula a próxima versão SemVer (`MAJOR.MINOR.PATCH`) e sincroniza manifestos, `CHANGELOG.md` e o template `community/`;
   - `tools/verify_assets.py` audita manifestos, licença, JSONs, áudios `48 kHz`, PNGs e a trava anti-vazamento do pacote de comunidade;
   - `cargo horizon-mod build --wasm` + `cargo horizon-mod check` + `cargo test --lib` geram e validam `just_a_rifle.hmod`;
   - Se `COMMUNITY_REPO_TOKEN` estiver configurado nos Secrets deste repositório, o workflow mescla de forma **não-destrutiva** apenas `docs/mods/just_a_rifle/` no catálogo multi-mod configurado em `COMMUNITY_REPO` (padrão: `celso-abreu/horizon-mods`), reconstrói o `docs/catalog.json` preservando todos os outros mods e publica a **GitHub Release `just_a_rifle-vX.Y.Z`** (`just_a_rifle.hmod` + `.sha256`).

---

## Build, Verificação e Testes Locais

Requisitos: Rust `1.95+`, Horizon Launcher e `cargo-horizon-mod` no commit pinado do SDK:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon --rev f1bb66f353cf67f2aa4665293fc75c8d91186fc7 cargo-horizon-mod
python3 tools/verify_assets.py                        # valida licença, manifestos, JSONs, áudios 48 kHz, idiomas e trava anti-vazamento
cargo horizon-mod build --wasm                        # baixa o SDK em .horizon/, compila mod.wasm e empacota target/horizon-mod/just_a_rifle.hmod
cargo horizon-mod check target/horizon-mod/just_a_rifle.hmod
cargo test --lib                                      # executa a suíte de testes unitários em Rust
python3 tools/build_community.py --export _community_dist --hmod target/horizon-mod/just_a_rifle.hmod
cargo horizon-mod run                                 # compila e abre o Horizon com o mod ativo para teste local
```

### Ferramentas de Asset & Modelo 3D
```sh
python3 tools/bbmodel_convert.py                      # reconverte models/winchester_1873.bbmodel -> JSONs item/special + rifle_texture.png
python3 tools/make_textures.py                        # regenera icon.png, cartridge_44.png, bullet.png e bullet_hole.png
python3 tools/semver_release.py analyze               # inspeciona commits desde a última tag v* e prevê o próximo bump SemVer
```

---

## Versionamento Semântico (`MAJOR.MINOR.PATCH`)

- **1º dígito — `MAJOR` (`X.0.0`, mudança estrutural / marco principal):** `<type>!:` (ex.: `feat!:`), `BREAKING CHANGE:` ou `[major]`.
- **2º dígito — `MINOR` (`X.Y.0`, nova funcionalidade):** `feat:` / `feat(escopo):` alterando arquivos do mod, ou `[minor]`.
- **3º dígito — `PATCH` (`X.Y.Z`, correção, ajuste fino, pose, áudio, performance):** `fix:`, `perf:`, `refactor:`, `[patch]` ou qualquer outro commit que toque em `src/`, `assets/`, `data/` ou `models/`.

---

## Layout

```text
horizon-mod.toml            # manifest: id = "just_a_rifle", version 0.12.0, All Rights Reserved
icon.png                    # ícone 256x256 de pacote com alpha binário
Cargo.toml                  # crate Wasm + SDK Horizon pinado (f1bb66f)
LICENSE                     # licença proprietária (Todos os Direitos Reservados + uso pessoal .hmod)
CHANGELOG.md                # version history (v0.5.0 -> v0.12.0)
NEXT.md                     # roadmap interno para v1.0.0 (armeiro & recarga de latão .44-40)
SOUND-CREDITS.md            # créditos CC0 / Domínio Público dos 23 arquivos .ogg 48 kHz
src/
  lib.rs                    # entry point, payloads de rede, shared keys, poses 3ª pessoa & Hooks
  constants.rs              # IDs, constantes balísticas & pivôs exatos [0..16] do Blockbench
  ballistics.rs             # headshots 3D sub-tick ray-AABB, desgaste de escudo, folhagem & falloff
  cavalry.rs                # coldre de sela 3D, reabastecimento em animais de carga & tiro montado
  settings.rs               # registro das 33 opções em Options > Mods > Config & mixer de áudio
  skin.rs                   # decodificador Mojang Base64 + SHA-1 UTF-16LE & fallback de 18 skins
  arms.rs                   # malhas de braço e manga 1ª pessoa slim (3x12x4) / wide (4x12x4)
  pose.rs                   # molas de 2ª ordem, máquina de estados TAC, cinemática de mãos e mira
  client_audio.rs           # cancelamento de foley rastreado, concussão interna & handlers de sync
  hud.rs                    # contador western de munição, hitmarker de headshot, vinheta ADS & tooltips
  storage.rs                # estante horizontal exclusiva de 3 slots & ponta do cano em Vaso Decorado
  world_fx.rs               # alvos reativos, física de velas/TNT/botões/lanternas, decalques & estojos
  exploration.rs            # loot em estruturas, drops de Illagers & 15 conquistas
  server.rs                 # disparo autoritativo, acústica 3D, aquecimento/têmpera & loop de recarga
data/just_a_rifle/          # conquistas, itens, entidade de projétil, aba criativa & receitas
assets/just_a_rifle/        # modelos 3D + LODs, submodelos special/, texturas, sons 48 kHz & idiomas
models/
  winchester_1873.bbmodel   # fonte 3D editável original do Blockbench (exclusiva do repo de Dev)
community/                  # template sanitizado exportado para o Repositório Público de Comunidade
  README.md                 # README público voltado aos jogadores (download, instalação, controles)
  docs/                     # site minimalista de download (GitHub Pages do repo de Comunidade)
  .github/                  # workflow estático de Pages + formulários de Bug Report e Sugestão
tools/
  verify_assets.py          # verificador de licença, manifestos, JSONs, Vorbis 48 kHz, PNGs e anti-leak
  semver_release.py         # analisador SemVer + Conventional Commits & sincronizador de versão
  build_community.py        # sincroniza community/ e exporta pacote público auditado sem código-fonte
  make_textures.py          # gerador determinístico em Python puro para texturas de item, decal & ícone
  bbmodel_convert.py        # converte o .bbmodel em JSONs item/special e rifle_texture.png
```
