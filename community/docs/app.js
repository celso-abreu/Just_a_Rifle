(() => {
  "use strict";

  const FALLBACK_HUB_REPO = "celso-abreu/horizon-mods";
  const RELEASE_CACHE_PREFIX = "hmods_gh_releases_v1_";
  const RELEASE_CACHE_TTL_MS = 180_000;

  const UI = {
    pt: {
      "nav.browse": "Explorar Mods",
      "nav.guide": "Como Instalar .hmod",
      "nav.issues": "Suporte & Bugs",
      "state.loading": "Carregando catálogo de mods Horizon…",
      "foot.tagline": "Catálogo dedicado ao ecossistema Minecraft Horizon (.hmod)",
      "foot.latest_pkg": "Último pacote:",
      "foot.license": "Todos os direitos reservados",

      "hero.title": "Mods para Minecraft Horizon",
      "hero.sub":
        "Explore pacotes WebAssembly (.hmod) leves, verificados com SHA-256 e prontos para jogar no Horizon sem avisos de código nativo.",
      "stat.mods": "Mods no Catálogo",
      "stat.downloads": "Downloads Totais",
      "stat.target": "Target Horizon",

      "facets.title": "Filtros",
      "facets.clear": "Limpar",
      "facets.runtime": "Formato Horizon",
      "facets.categories": "Categorias",
      "facets.side": "Ambiente",
      "facets.mc": "Versão do Minecraft",

      "runtime.wasm": "WebAssembly (.hmod)",
      "runtime.native": "Código Nativo",
      "runtime.content": "Pacote de Conteúdo",

      "cat.combat": "Combate & Armas",
      "cat.cavalry": "Cavalaria & Montarias",
      "cat.audio": "Áudio & Imersão",
      "cat.world": "Mundo & Física",
      "cat.storage": "Armazenamento & Decoração",
      "cat.utility": "Utilitários",

      "side.both": "Cliente & Servidor",
      "side.client": "Somente Cliente",
      "side.server": "Somente Servidor",

      "search.placeholder": "Buscar mods para Horizon por nome, tag, calibre, mecânica…",
      "sort.featured": "Ordenar: Relevância",
      "sort.downloads": "Ordenar: Mais baixados",
      "sort.updated": "Ordenar: Atualizados recentemente",
      "sort.name": "Ordenar: Nome (A–Z)",

      "results.showing": "Mostrando {n} {label}",
      "results.mod_one": "mod",
      "results.mod_many": "mods",
      "results.empty_title": "Nenhum mod corresponde aos filtros selecionados.",
      "results.empty_cta": "Limpar todos os filtros",

      "card.by": "por",
      "card.downloads": "downloads",
      "card.updated": "Atualizado",
      "card.download": "Baixar .hmod",

      "crumb.back": "← Explorar Mods",
      "proj.download": "Baixar",
      "proj.report": "Reportar Bug",
      "tab.description": "Descrição",
      "tab.versions": "Versões",
      "tab.changelog": "Changelog",
      "tab.install": "Instalação",

      "sec.highlights": "Destaques & Mecânicas",
      "sec.crafting": "Obtenção & Progressão no Jogo",
      "sec.controls": "Controles Padrão (Remapeáveis)",
      "tbl.action": "Ação",
      "tbl.keys": "Atalho Padrão",

      "ver.heading": "Arquivos & Releases Verificadas (.hmod)",
      "ver.col_ver": "Versão",
      "ver.col_compat": "Compatibilidade",
      "ver.col_stats": "Tamanho / Downloads",
      "ver.col_date": "Data",
      "ver.col_dl": "Arquivo",
      "ver.copy_sha": "Copiar SHA-256",
      "ver.download_btn": "Baixar",

      "side.compat": "Compatibilidade Horizon",
      "side.engine": "Engine",
      "side.mc": "Minecraft",
      "side.runtime": "Execução",
      "side.runtime_val": "WASM Sandboxed",
      "side.env": "Ambiente",
      "side.sdk": "SDK Pin",
      "side.api": "API de Conteúdo",
      "side.links": "Links do Projeto",
      "side.link_bug": "Relatar um Bug",
      "side.link_idea": "Sugerir Funcionalidade",
      "side.link_audio": "Créditos de Áudio (CC0)",
      "side.link_releases": " GitHub Releases",
      "side.creator": "Criador",
      "side.role": "Autor Oficial",
      "side.details": "Detalhes Técnicos",
      "side.mod_id": "Namespace ID",
      "side.license": "Licença",

      "guide.title": "Como instalar mods .hmod no Horizon Launcher",
      "guide.intro":
        "Todos os mods WebAssembly (.hmod) deste catálogo já vêm pré-compilados: não exigem Rust instalado nem permissão de código nativo.",
      "guide.s1_t": "Baixe o arquivo .hmod desejado",
      "guide.s1_d":
        "Clique no botão verde Baixar no card do mod ou escolha uma versão específica na aba Versões.",
      "guide.s2_t": "Abra a pasta horizon-mods/ da instância",
      "guide.s2_d":
        "No Horizon Launcher, abra sua instância, clique em “Open the instance folder” e coloque o arquivo dentro da pasta horizon-mods/ (crie-a caso ainda não exista).",
      "guide.s3_t": "Inicie o mundo e jogue",
      "guide.s3_d":
        "O Horizon valida o manifesto e carrega o módulo WebAssembly automaticamente na inicialização. Para atualizar no futuro, basta substituir o arquivo .hmod antigo pelo novo.",
      "guide.warn":
        "Atenção: não use o botão “Add a native mod from GitHub” do Launcher — essa opção serve apenas para código nativo não empacotado e recusa arquivos WebAssembly (.hmod).",
      "guide.mp_title": "Multiplayer (Cliente + Servidor)",
      "guide.mp_desc":
        "Mods marcados como Cliente & Servidor precisam do mesmo arquivo .hmod na pasta horizon-mods/ do servidor dedicado e dos jogadores conectados para sincronizar itens, balística e sons 3D.",

      "toast.copied": "Copiado para a área de transferência!"
    },
    en: {
      "nav.browse": "Browse Mods",
      "nav.guide": "How to Install .hmod",
      "nav.issues": "Support & Bugs",
      "state.loading": "Loading Horizon mods catalog…",
      "foot.tagline": "Dedicated catalog for the Minecraft Horizon (.hmod) ecosystem",
      "foot.latest_pkg": "Latest package:",
      "foot.license": "All Rights Reserved",

      "hero.title": "Mods for Minecraft Horizon",
      "hero.sub":
        "Discover lightweight, SHA-256 verified WebAssembly (.hmod) mods built natively for the Horizon Rust engine — zero native-code warnings.",
      "stat.mods": "Published Mods",
      "stat.downloads": "Total Downloads",
      "stat.target": "Horizon Target",

      "facets.title": "Filters",
      "facets.clear": "Reset",
      "facets.runtime": "Horizon Format",
      "facets.categories": "Categories",
      "facets.side": "Environment",
      "facets.mc": "Minecraft Version",

      "runtime.wasm": "WebAssembly (.hmod)",
      "runtime.native": "Native Code",
      "runtime.content": "Content Pack",

      "cat.combat": "Combat & Weapons",
      "cat.cavalry": "Cavalry & Mounts",
      "cat.audio": "Audio & Immersion",
      "cat.world": "World & Physics",
      "cat.storage": "Storage & Decor",
      "cat.utility": "Utility",

      "side.both": "Client & Server",
      "side.client": "Client Only",
      "side.server": "Server Only",

      "search.placeholder": "Search Horizon mods by name, tag, caliber, mechanic…",
      "sort.featured": "Sort: Relevance",
      "sort.downloads": "Sort: Most downloaded",
      "sort.updated": "Sort: Recently updated",
      "sort.name": "Sort: Name (A–Z)",

      "results.showing": "Showing {n} {label}",
      "results.mod_one": "mod",
      "results.mod_many": "mods",
      "results.empty_title": "No mods match the active filters.",
      "results.empty_cta": "Clear all filters",

      "card.by": "by",
      "card.downloads": "downloads",
      "card.updated": "Updated",
      "card.download": "Download .hmod",

      "crumb.back": "← Browse Mods",
      "proj.download": "Download",
      "proj.report": "Report Issue",
      "tab.description": "Description",
      "tab.versions": "Versions",
      "tab.changelog": "Changelog",
      "tab.install": "Installation",

      "sec.highlights": "Key Mechanics & Highlights",
      "sec.crafting": "Crafting & In-Game Progression",
      "sec.controls": "Default Controls (Remappable)",
      "tbl.action": "Action",
      "tbl.keys": "Default Binding",

      "ver.heading": "Verified Packages & Releases (.hmod)",
      "ver.col_ver": "Version",
      "ver.col_compat": "Compatibility",
      "ver.col_stats": "Size / Downloads",
      "ver.col_date": "Published",
      "ver.col_dl": "Package",
      "ver.copy_sha": "Copy SHA-256",
      "ver.download_btn": "Download",

      "side.compat": "Horizon Compatibility",
      "side.engine": "Engine",
      "side.mc": "Minecraft",
      "side.runtime": "Runtime",
      "side.runtime_val": "Sandboxed WASM",
      "side.env": "Environment",
      "side.sdk": "SDK Pin",
      "side.api": "Content API",
      "side.links": "Project Links",
      "side.link_bug": "Report a Bug",
      "side.link_idea": "Request a Feature",
      "side.link_audio": "Audio Credits (CC0)",
      "side.link_releases": "GitHub Releases",
      "side.creator": "Creator",
      "side.role": "Official Author",
      "side.details": "Technical Details",
      "side.mod_id": "Namespace ID",
      "side.license": "License",

      "guide.title": "How to install .hmod packages in Horizon Launcher",
      "guide.intro":
        "Every WebAssembly (.hmod) package in this hub is pre-compiled: no local Rust toolchain or native-code security prompt is needed.",
      "guide.s1_t": "Download the .hmod package",
      "guide.s1_d":
        "Click the green Download button on any mod card or pick a specific build from its Versions tab.",
      "guide.s2_t": "Drop it into your instance's horizon-mods/ folder",
      "guide.s2_d":
        "In Horizon Launcher, select your instance, click “Open the instance folder”, and place the .hmod file inside horizon-mods/ (create the folder if missing).",
      "guide.s3_t": "Launch your world and play",
      "guide.s3_d":
        "Horizon verifies the manifest and loads the WebAssembly module at startup. To update later, simply replace the old .hmod file with the newer one.",
      "guide.warn":
        "Important: do not use the Launcher's “Add a native mod from GitHub” dialog — that tool is strictly for unbundled native source mods and rejects .hmod packages.",
      "guide.mp_title": "Multiplayer (Client + Server)",
      "guide.mp_desc":
        "Mods marked Client & Server require the same .hmod file inside horizon-mods/ on both the dedicated server and connected clients.",

      "toast.copied": "Copied to clipboard!"
    }
  };

  const CATEGORY_KEYS = ["combat", "cavalry", "audio", "world", "storage", "utility"];
  const RUNTIME_KEYS = ["wasm", "native", "content"];
  const SIDE_KEYS = ["both", "client", "server"];

  const state = {
    lang: detectInitialLang(),
    viewMode: detectInitialViewMode(),
    search: "",
    sort: "featured",
    runtimes: new Set(),
    categories: new Set(),
    sides: new Set(),
    mcVersions: new Set(),
    catalog: null,
    releases: [],
    route: { page: "browse", modId: null, tab: "description" }
  };

  function detectInitialLang() {
    try {
      const saved = localStorage.getItem("hmods_lang");
      if (saved === "pt" || saved === "en") return saved;
    } catch (_) {}
    return String(navigator.language || "pt").toLowerCase().startsWith("pt") ? "pt" : "en";
  }

  function detectInitialViewMode() {
    try {
      const v = localStorage.getItem("hmods_view");
      if (v === "grid" || v === "list") return v;
    } catch (_) {}
    return "list";
  }

  function t(key, vars) {
    let str = (UI[state.lang] && UI[state.lang][key]) || UI.pt[key] || key;
    if (vars) {
      Object.keys(vars).forEach((k) => {
        str = str.replace(`{${k}}`, String(vars[k]));
      });
    }
    return str;
  }

  function esc(val) {
    return String(val == null ? "" : val)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function resolveHubRepo() {
    if (state.catalog && typeof state.catalog.hub_repo === "string" && state.catalog.hub_repo.includes("/")) {
      return state.catalog.hub_repo;
    }
    try {
      const host = String(window.location.hostname || "").toLowerCase();
      if (host.endsWith(".github.io")) {
        const owner = host.slice(0, -".github.io".length);
        const seg = String(window.location.pathname || "")
          .split("/")
          .filter(Boolean)[0];
        if (owner && seg) return `${owner}/${seg}`;
      }
    } catch (_) {}
    return FALLBACK_HUB_REPO;
  }

  function formatBytes(bytes) {
    if (typeof bytes !== "number" || !Number.isFinite(bytes) || bytes <= 0) {
      return "WASM .hmod";
    }
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    return `${Math.max(1, Math.round(bytes / 1024))} KB`;
  }

  function formatNumber(n) {
    return new Intl.NumberFormat(state.lang === "pt" ? "pt-BR" : "en-US").format(n || 0);
  }

  function formatShortDate(iso) {
    if (!iso) return "2026";
    const d = new Date(iso.length === 10 ? `${iso}T12:00:00Z` : iso);
    if (Number.isNaN(d.getTime())) return iso;
    return d.toLocaleDateString(state.lang === "pt" ? "pt-BR" : "en-US", {
      year: "numeric",
      month: "short",
      day: "2-digit"
    });
  }

  function parseSemver(raw) {
    const m = String(raw || "").match(/(\d+)\.(\d+)\.(\d+)/);
    return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : [0, 0, 0];
  }

  function compareSemver(a, b) {
    const pa = parseSemver(a);
    const pb = parseSemver(b);
    for (let i = 0; i < 3; i++) {
      if (pa[i] !== pb[i]) return pa[i] - pb[i];
    }
    return 0;
  }

  function renderNotesHtml(md) {
    if (!md) return "";
    const lines = String(md).split(/\r?\n/);
    let html = "";
    let inList = false;
    for (const rawLine of lines) {
      const line = rawLine.trim();
      if (!line) {
        if (inList) {
          html += "</ul>";
          inList = false;
        }
        continue;
      }
      if (line.startsWith("### ")) {
        if (inList) {
          html += "</ul>";
          inList = false;
        }
        html += `<h4>${formatInlineMd(line.slice(4))}</h4>`;
      } else if (line.startsWith("- ")) {
        if (!inList) {
          html += "<ul>";
          inList = true;
        }
        html += `<li>${formatInlineMd(line.slice(2))}</li>`;
      } else {
        if (inList) {
          html += "</ul>";
          inList = false;
        }
        html += `<p>${formatInlineMd(line)}</p>`;
      }
    }
    if (inList) html += "</ul>";
    return html;
  }

  function formatInlineMd(txt) {
    return esc(txt)
      .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
      .replace(/`([^`]+)`/g, '<code class="mono">$1</code>');
  }

  function showToast(msg) {
    const el = document.getElementById("toast");
    if (!el) return;
    el.textContent = msg;
    el.hidden = false;
    clearTimeout(showToast._timer);
    showToast._timer = setTimeout(() => {
      el.hidden = true;
    }, 2200);
  }

  async function copyText(val) {
    if (!val) return;
    try {
      await navigator.clipboard.writeText(val);
      showToast(t("toast.copied"));
    } catch (_) {}
  }

  async function fetchCatalog() {
    try {
      const res = await fetch("./catalog.json", { cache: "no-cache" });
      if (!res.ok) return null;
      return await res.json();
    } catch (_) {
      return null;
    }
  }

  async function fetchGitHubReleases(repoSlug) {
    const key = `${RELEASE_CACHE_PREFIX}${repoSlug}`;
    try {
      const raw = sessionStorage.getItem(key);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Date.now() - parsed.ts < RELEASE_CACHE_TTL_MS && Array.isArray(parsed.data)) {
          return parsed.data;
        }
      }
    } catch (_) {}

    try {
      const res = await fetch(`https://api.github.com/repos/${repoSlug}/releases?per_page=100`, {
        headers: { Accept: "application/vnd.github+json" }
      });
      if (!res.ok) return [];
      const data = await res.json();
      if (!Array.isArray(data)) return [];
      try {
        sessionStorage.setItem(key, JSON.stringify({ ts: Date.now(), data }));
      } catch (_) {}
      return data;
    } catch (_) {
      return [];
    }
  }

  function enrichModWithLiveReleases(mod) {
    const modId = mod.id;
    const modSlug = mod.slug || modId;
    const hmodName = mod.hmod_filename || `${modId}.hmod`;

    const matchingReleases = (state.releases || []).filter((r) => {
      if (!r || r.draft) return false;
      const tag = String(r.tag_name || "");
      if (tag.startsWith(`${modId}-v`) || tag.startsWith(`${modSlug}-v`)) return true;
      if (/^v\d+\.\d+\.\d+$/.test(tag) && Array.isArray(r.assets)) {
        return r.assets.some((a) => a.name === hmodName);
      }
      return false;
    });

    let liveDownloads = 0;
    const liveByVer = new Map();

    for (const rel of matchingReleases) {
      const asset = (rel.assets || []).find((a) => a.name === hmodName) ||
        (rel.assets || []).find((a) => String(a.name || "").endsWith(".hmod"));
      if (!asset) continue;
      const dlCount = Number(asset.download_count || 0);
      liveDownloads += dlCount;
      const verMatch = String(rel.tag_name || "").match(/(\d+\.\d+\.\d+)/);
      if (verMatch) {
        liveByVer.set(verMatch[1], {
          download_url: asset.browser_download_url,
          size_bytes: asset.size,
          download_count: dlCount,
          published_at: rel.published_at,
          notes_md: rel.body || ""
        });
      }
    }

    const baseVersions = Array.isArray(mod.versions) ? mod.versions : [];
    const mergedVersions = baseVersions.map((v) => {
      const live = liveByVer.get(v.version);
      return {
        ...v,
        download_url: (live && live.download_url) || v.download_url || mod.download_url,
        size_bytes: (live && live.size_bytes) || (v.version === mod.version ? mod.hmod_size_bytes : null),
        download_count: live ? live.download_count : 0,
        date: (live && live.published_at) || v.date || mod.updated_at,
        sha256: v.version === mod.version ? mod.hmod_sha256 : null,
        notes_markdown: v.notes_markdown || (live ? live.notes_md : "")
      };
    });

    for (const [ver, live] of liveByVer.entries()) {
      if (!mergedVersions.some((v) => v.version === ver)) {
        mergedVersions.unshift({
          version: ver,
          tag: `v${ver}`,
          release_tag: `${modId}-v${ver}`,
          label: "Release",
          channel: "minor",
          date: live.published_at,
          download_url: live.download_url,
          size_bytes: live.size_bytes,
          download_count: live.download_count,
          sha256: null,
          notes_markdown: live.notes_md
        });
      }
    }

    mergedVersions.sort((a, b) => compareSemver(b.version, a.version));
    const newest = mergedVersions[0] || null;

    return {
      ...mod,
      total_downloads: liveDownloads,
      latest_version: newest ? newest.version : mod.version,
      latest_tag: newest ? `v${newest.version}` : mod.tag,
      latest_download_url: (newest && newest.download_url) || mod.download_url,
      latest_size_bytes: (newest && newest.size_bytes) || mod.hmod_size_bytes,
      latest_updated_at: (newest && newest.date) || mod.updated_at,
      merged_versions: mergedVersions
    };
  }

  function getEnrichedMods() {
    const rawMods = (state.catalog && Array.isArray(state.catalog.mods)) ? state.catalog.mods : [];
    return rawMods.map(enrichModWithLiveReleases);
  }

  function parseHashRoute() {
    const raw = String(window.location.hash || "#/").replace(/^#\/?/, "");
    const parts = raw.split("/").filter(Boolean);
    if (parts[0] === "guide") {
      return { page: "guide", modId: null, tab: "description" };
    }
    if (parts[0] === "mod" && parts[1]) {
      const tab = ["description", "versions", "changelog", "install"].includes(parts[2])
        ? parts[2]
        : "description";
      return { page: "mod", modId: decodeURIComponent(parts[1]), tab };
    }
    return { page: "browse", modId: null, tab: "description" };
  }

  function syncShellLinksAndChrome(mods) {
    document.documentElement.lang = state.lang === "pt" ? "pt-BR" : "en";
    const toggle = document.getElementById("lang-toggle");
    if (toggle) toggle.textContent = state.lang === "pt" ? "EN" : "PT";

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key) el.textContent = t(key);
    });

    const hubRepo = resolveHubRepo();
    const ghLink = document.getElementById("github-repo-link");
    const issuesLink = document.getElementById("nav-issues-link");
    const relLink = document.getElementById("foot-releases-link");
    if (ghLink) ghLink.href = `https://github.com/${hubRepo}`;
    if (issuesLink) issuesLink.href = `https://github.com/${hubRepo}/issues`;
    if (relLink) relLink.href = `https://github.com/${hubRepo}/releases`;

    if (mods.length > 0) {
      const lead = mods[0];
      const dlBadge = document.getElementById("dl-badge");
      const footVer = document.getElementById("foot-version");
      if (dlBadge) dlBadge.textContent = lead.latest_tag;
      if (footVer) footVer.textContent = lead.latest_tag;
    }

    document.querySelectorAll("[data-nav]").forEach((el) => {
      const navTarget = el.getAttribute("data-nav");
      const isAct =
        (navTarget === "browse" && (state.route.page === "browse" || state.route.page === "mod")) ||
        (navTarget === "guide" && state.route.page === "guide");
      el.classList.toggle("is-active", isAct);
    });
  }

  function filterAndSortMods(mods) {
    const q = state.search.trim().toLowerCase();
    const filtered = mods.filter((m) => {
      if (state.runtimes.size > 0 && !state.runtimes.has(m.runtime)) return false;
      if (state.sides.size > 0 && !state.sides.has(m.side)) return false;
      if (state.mcVersions.size > 0 && !state.mcVersions.has(m.minecraft_version)) return false;
      if (state.categories.size > 0) {
        const cats = Array.isArray(m.categories) ? m.categories : [];
        const hasAny = Array.from(state.categories).some((c) => cats.includes(c));
        if (!hasAny) return false;
      }
      if (q) {
        const loc = (m.i18n && m.i18n[state.lang]) || (m.i18n && m.i18n.pt) || {};
        const haystack = [
          m.name,
          m.id,
          m.slug,
          loc.tagline || "",
          ...(m.tags || []),
          ...(m.categories || []),
          m.minecraft_version
        ]
          .join(" ")
          .toLowerCase();
        if (!haystack.includes(q)) return false;
      }
      return true;
    });

    filtered.sort((a, b) => {
      if (state.sort === "downloads") {
        return (b.total_downloads || 0) - (a.total_downloads || 0);
      }
      if (state.sort === "updated") {
        return String(b.latest_updated_at || "").localeCompare(String(a.latest_updated_at || ""));
      }
      if (state.sort === "name") {
        return String(a.name || "").localeCompare(String(b.name || ""));
      }
      return (b.featured ? 1 : 0) - (a.featured ? 1 : 0) ||
        (b.total_downloads || 0) - (a.total_downloads || 0);
    });
    return filtered;
  }

  function renderBrowsePage(root, allMods) {
    const filtered = filterAndSortMods(allMods);
    const totalDownloads = allMods.reduce((acc, m) => acc + (m.total_downloads || 0), 0);
    const mcSet = Array.from(new Set(allMods.map((m) => m.minecraft_version || "26.3")));
    const hasActiveFilters =
      state.search.trim() !== "" ||
      state.runtimes.size > 0 ||
      state.categories.size > 0 ||
      state.sides.size > 0 ||
      state.mcVersions.size > 0;

    const countBy = (pred) => allMods.filter(pred).length;

    const activeChipsHtml = [];
    state.runtimes.forEach((rk) => {
      activeChipsHtml.push(
        `<button type="button" class="filter-chip" data-remove-runtime="${esc(rk)}">${esc(t(`runtime.${rk}`))} &times;</button>`
      );
    });
    state.categories.forEach((ck) => {
      activeChipsHtml.push(
        `<button type="button" class="filter-chip" data-remove-cat="${esc(ck)}">${esc(t(`cat.${ck}`))} &times;</button>`
      );
    });
    state.sides.forEach((sk) => {
      activeChipsHtml.push(
        `<button type="button" class="filter-chip" data-remove-side="${esc(sk)}">${esc(t(`side.${sk}`))} &times;</button>`
      );
    });
    state.mcVersions.forEach((mv) => {
      activeChipsHtml.push(
        `<button type="button" class="filter-chip" data-remove-mc="${esc(mv)}">MC ${esc(mv)} &times;</button>`
      );
    });

    const cardsHtml = filtered.length === 0
      ? `<div class="empty-box">
           <p>${esc(t("results.empty_title"))}</p>
           <button type="button" class="btn-secondary" id="empty-reset-btn">${esc(t("results.empty_cta"))}</button>
         </div>`
      : `<div class="mods-list ${state.viewMode === "grid" ? "is-grid" : ""}">
           ${filtered.map(renderModCardHtml).join("")}
         </div>`;

    root.innerHTML = `
      <section class="browse-hero">
        <div class="hero-copy">
          <h1>${esc(t("hero.title"))}</h1>
          <p>${esc(t("hero.sub"))}</p>
        </div>
        <div class="hero-stats">
          <div class="stat-chip">
            <span class="stat-chip-val mono">${formatNumber(allMods.length)}</span>
            <span class="stat-chip-lbl">${esc(t("stat.mods"))}</span>
          </div>
          <div class="stat-chip">
            <span class="stat-chip-val mono">${formatNumber(totalDownloads)}</span>
            <span class="stat-chip-lbl">${esc(t("stat.downloads"))}</span>
          </div>
          <div class="stat-chip">
            <span class="stat-chip-val mono">MC 26.3</span>
            <span class="stat-chip-lbl">${esc(t("stat.target"))}</span>
          </div>
        </div>
      </section>

      <div class="browse-grid">
        <aside class="facets-panel" aria-label="${esc(t("facets.title"))}">
          <div class="facets-head">
            <h2 class="facets-title">${esc(t("facets.title"))}</h2>
            ${hasActiveFilters ? `<button type="button" class="clear-btn" id="clear-facets-btn">${esc(t("facets.clear"))}</button>` : ""}
          </div>

          <div class="facet-group">
            <h3 class="facet-group-label">${esc(t("facets.runtime"))}</h3>
            <div class="facet-list">
              ${RUNTIME_KEYS.map((rk) => {
                const checked = state.runtimes.has(rk);
                const cnt = countBy((m) => m.runtime === rk);
                return `
                  <label class="facet-option ${checked ? "is-checked" : ""}">
                    <span class="facet-left">
                      <input type="checkbox" data-facet-runtime="${esc(rk)}" ${checked ? "checked" : ""} />
                      <span>${esc(t(`runtime.${rk}`))}</span>
                    </span>
                    <span class="facet-count mono">${cnt}</span>
                  </label>`;
              }).join("")}
            </div>
          </div>

          <div class="facet-group">
            <h3 class="facet-group-label">${esc(t("facets.categories"))}</h3>
            <div class="facet-list">
              ${CATEGORY_KEYS.map((ck) => {
                const checked = state.categories.has(ck);
                const cnt = countBy((m) => (m.categories || []).includes(ck));
                return `
                  <label class="facet-option ${checked ? "is-checked" : ""}">
                    <span class="facet-left">
                      <input type="checkbox" data-facet-cat="${esc(ck)}" ${checked ? "checked" : ""} />
                      <span>${esc(t(`cat.${ck}`))}</span>
                    </span>
                    <span class="facet-count mono">${cnt}</span>
                  </label>`;
              }).join("")}
            </div>
          </div>

          <div class="facet-group">
            <h3 class="facet-group-label">${esc(t("facets.side"))}</h3>
            <div class="facet-list">
              ${SIDE_KEYS.map((sk) => {
                const checked = state.sides.has(sk);
                const cnt = countBy((m) => m.side === sk);
                return `
                  <label class="facet-option ${checked ? "is-checked" : ""}">
                    <span class="facet-left">
                      <input type="checkbox" data-facet-side="${esc(sk)}" ${checked ? "checked" : ""} />
                      <span>${esc(t(`side.${sk}`))}</span>
                    </span>
                    <span class="facet-count mono">${cnt}</span>
                  </label>`;
              }).join("")}
            </div>
          </div>

          <div class="facet-group">
            <h3 class="facet-group-label">${esc(t("facets.mc"))}</h3>
            <div class="facet-list">
              ${mcSet.map((mv) => {
                const checked = state.mcVersions.has(mv);
                const cnt = countBy((m) => m.minecraft_version === mv);
                return `
                  <label class="facet-option ${checked ? "is-checked" : ""}">
                    <span class="facet-left">
                      <input type="checkbox" data-facet-mc="${esc(mv)}" ${checked ? "checked" : ""} />
                      <span class="mono">MC ${esc(mv)}</span>
                    </span>
                    <span class="facet-count mono">${cnt}</span>
                  </label>`;
              }).join("")}
            </div>
          </div>
        </aside>

        <section class="results-col">
          <div class="search-toolbar">
            <div class="search-box">
              <svg class="search-icon" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                <circle cx="11" cy="11" r="7.5"/><path d="m20 20-3.6-3.6"/>
              </svg>
              <input
                type="search"
                id="mod-search-input"
                class="search-input"
                value="${esc(state.search)}"
                placeholder="${esc(t("search.placeholder"))}"
                autocomplete="off"
              />
              <span class="search-kbd mono">/</span>
            </div>

            <div class="toolbar-controls">
              <select id="mod-sort-select" class="sort-select" aria-label="Sort">
                <option value="featured" ${state.sort === "featured" ? "selected" : ""}>${esc(t("sort.featured"))}</option>
                <option value="downloads" ${state.sort === "downloads" ? "selected" : ""}>${esc(t("sort.downloads"))}</option>
                <option value="updated" ${state.sort === "updated" ? "selected" : ""}>${esc(t("sort.updated"))}</option>
                <option value="name" ${state.sort === "name" ? "selected" : ""}>${esc(t("sort.name"))}</option>
              </select>

              <div class="view-toggle" role="group" aria-label="Layout">
                <button type="button" class="view-btn ${state.viewMode === "list" ? "is-active" : ""}" data-set-view="list" title="List">
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><path d="M4 7h16M4 12h16M4 17h16"/></svg>
                </button>
                <button type="button" class="view-btn ${state.viewMode === "grid" ? "is-active" : ""}" data-set-view="grid" title="Grid">
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><rect x="4" y="4" width="6.5" height="6.5" rx="1"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1"/></svg>
                </button>
              </div>
            </div>
          </div>

          <div class="results-meta-bar">
            <span>${esc(
              t("results.showing", {
                n: filtered.length,
                label: filtered.length === 1 ? t("results.mod_one") : t("results.mod_many")
              })
            )}</span>
            <div class="active-chips">${activeChipsHtml.join("")}</div>
          </div>

          ${cardsHtml}
        </section>
      </div>
    `;

    bindBrowseEvents(root, allMods);
  }

  function renderModCardHtml(mod) {
    const loc = (mod.i18n && mod.i18n[state.lang]) || (mod.i18n && mod.i18n.pt) || {};
    const author = (mod.authors && mod.authors[0]) || "celso-abreu";
    const cats = (mod.categories || []).slice(0, 3);
    const sideLabel = t(`side.${mod.side || "both"}`);

    if (state.viewMode === "grid") {
      return `
        <article class="mod-card" data-open-mod="${esc(mod.id)}" tabindex="0" role="link">
          <div class="mod-card-top">
            <div class="mod-card-icon-wrap">
              <img src="${esc(mod.icon_url)}" alt="${esc(mod.name)}" class="mod-card-icon pixel-art" />
            </div>
            <div>
              <h3 class="mod-card-title">${esc(mod.name)}</h3>
              <div class="mod-card-author">${esc(t("card.by"))} <strong>${esc(author)}</strong></div>
              <span class="pill pill-wasm mono" style="margin-top:0.35rem">${esc(mod.runtime_label || "WASM .hmod")} · ${esc(mod.latest_tag)}</span>
            </div>
          </div>
          <div class="mod-card-body">
            <p class="mod-card-desc">${esc(loc.tagline || "")}</p>
            <div class="pill-row">
              <span class="pill pill-mc mono">MC ${esc(mod.minecraft_version || "26.3")}</span>
              <span class="pill pill-side">${esc(sideLabel)}</span>
              ${cats.map((c) => `<span class="pill">${esc(t(`cat.${c}`))}</span>`).join("")}
            </div>
          </div>
          <div class="mod-card-aside">
            <div class="card-stats">
              <span class="card-stat-line"><strong class="mono">${formatNumber(mod.total_downloads)}</strong> ${esc(t("card.downloads"))}</span>
              <span class="card-stat-line">${esc(formatShortDate(mod.latest_updated_at))}</span>
            </div>
            <a
              href="${esc(mod.latest_download_url)}"
              download="${esc(mod.hmod_filename || `${mod.id}.hmod`)}"
              class="btn-brand"
              data-direct-dl="1"
            >
              ⬇ ${esc(t("card.download"))}
            </a>
          </div>
        </article>`;
    }

    return `
      <article class="mod-card" data-open-mod="${esc(mod.id)}" tabindex="0" role="link">
        <div class="mod-card-icon-wrap">
          <img src="${esc(mod.icon_url)}" alt="${esc(mod.name)}" class="mod-card-icon pixel-art" />
        </div>

        <div class="mod-card-body">
          <div class="mod-card-title-row">
            <h3 class="mod-card-title">${esc(mod.name)}</h3>
            <span class="mod-card-author">${esc(t("card.by"))} <strong>${esc(author)}</strong></span>
            <span class="pill pill-wasm mono">${esc(mod.runtime_label || "WASM .hmod")} · ${esc(mod.latest_tag)}</span>
          </div>
          <p class="mod-card-desc">${esc(loc.tagline || "")}</p>
          <div class="pill-row">
            <span class="pill pill-mc mono">MC ${esc(mod.minecraft_version || "26.3")}</span>
            <span class="pill pill-side">${esc(sideLabel)}</span>
            ${cats.map((c) => `<span class="pill">${esc(t(`cat.${c}`))}</span>`).join("")}
          </div>
        </div>

        <div class="mod-card-aside">
          <div class="card-stats">
            <span class="card-stat-line">
              <strong class="mono">${formatNumber(mod.total_downloads)}</strong> ${esc(t("card.downloads"))}
            </span>
            <span class="card-stat-line">
              ${esc(t("card.updated"))} ${esc(formatShortDate(mod.latest_updated_at))}
            </span>
          </div>
          <a
            href="${esc(mod.latest_download_url)}"
            download="${esc(mod.hmod_filename || `${mod.id}.hmod`)}"
            class="btn-brand"
            data-direct-dl="1"
          >
            ⬇ ${esc(t("card.download"))}
          </a>
        </div>
      </article>
    `;
  }

  function bindBrowseEvents(root, allMods) {
    const searchInput = root.querySelector("#mod-search-input");
    if (searchInput) {
      searchInput.addEventListener("input", (e) => {
        state.search = e.target.value;
        const pos = e.target.selectionStart;
        renderBrowsePage(root, allMods);
        const next = root.querySelector("#mod-search-input");
        if (next) {
          next.focus();
          try {
            next.setSelectionRange(pos, pos);
          } catch (_) {}
        }
      });
    }

    const sortSel = root.querySelector("#mod-sort-select");
    if (sortSel) {
      sortSel.addEventListener("change", (e) => {
        state.sort = e.target.value;
        renderBrowsePage(root, allMods);
      });
    }

    root.querySelectorAll("[data-set-view]").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.viewMode = btn.getAttribute("data-set-view") || "list";
        try {
          localStorage.setItem("hmods_view", state.viewMode);
        } catch (_) {}
        renderBrowsePage(root, allMods);
      });
    });

    const toggleSet = (setObj, val) => {
      if (setObj.has(val)) setObj.delete(val);
      else setObj.add(val);
      renderBrowsePage(root, allMods);
    };

    root.querySelectorAll("[data-facet-runtime]").forEach((el) => {
      el.addEventListener("change", () => toggleSet(state.runtimes, el.getAttribute("data-facet-runtime")));
    });
    root.querySelectorAll("[data-facet-cat]").forEach((el) => {
      el.addEventListener("change", () => toggleSet(state.categories, el.getAttribute("data-facet-cat")));
    });
    root.querySelectorAll("[data-facet-side]").forEach((el) => {
      el.addEventListener("change", () => toggleSet(state.sides, el.getAttribute("data-facet-side")));
    });
    root.querySelectorAll("[data-facet-mc]").forEach((el) => {
      el.addEventListener("change", () => toggleSet(state.mcVersions, el.getAttribute("data-facet-mc")));
    });

    root.querySelectorAll("[data-remove-runtime]").forEach((el) => {
      el.addEventListener("click", () => toggleSet(state.runtimes, el.getAttribute("data-remove-runtime")));
    });
    root.querySelectorAll("[data-remove-cat]").forEach((el) => {
      el.addEventListener("click", () => toggleSet(state.categories, el.getAttribute("data-remove-cat")));
    });
    root.querySelectorAll("[data-remove-side]").forEach((el) => {
      el.addEventListener("click", () => toggleSet(state.sides, el.getAttribute("data-remove-side")));
    });
    root.querySelectorAll("[data-remove-mc]").forEach((el) => {
      el.addEventListener("click", () => toggleSet(state.mcVersions, el.getAttribute("data-remove-mc")));
    });

    const resetAll = () => {
      state.search = "";
      state.runtimes.clear();
      state.categories.clear();
      state.sides.clear();
      state.mcVersions.clear();
      renderBrowsePage(root, allMods);
    };

    const clearBtn = root.querySelector("#clear-facets-btn");
    if (clearBtn) clearBtn.addEventListener("click", resetAll);
    const emptyReset = root.querySelector("#empty-reset-btn");
    if (emptyReset) emptyReset.addEventListener("click", resetAll);

    root.querySelectorAll("[data-direct-dl]").forEach((a) => {
      a.addEventListener("click", (e) => e.stopPropagation());
    });

    root.querySelectorAll("[data-open-mod]").forEach((card) => {
      const id = card.getAttribute("data-open-mod");
      card.addEventListener("click", () => {
        window.location.hash = `#/mod/${encodeURIComponent(id)}`;
      });
      card.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          window.location.hash = `#/mod/${encodeURIComponent(id)}`;
        }
      });
    });
  }

  function renderModDetailPage(root, mod) {
    const loc = (mod.i18n && mod.i18n[state.lang]) || (mod.i18n && mod.i18n.pt) || {};
    const hubRepo = resolveHubRepo();
    const author = (mod.authors && mod.authors[0]) || "celso-abreu";
    const tab = state.route.tab || "description";
    const hmodFile = mod.hmod_filename || `${mod.id}.hmod`;

    let tabContentHtml = "";
    if (tab === "description") {
      const points = Array.isArray(loc.summary_points) ? loc.summary_points : [];
      const controls = Array.isArray(loc.controls) ? loc.controls : [];
      tabContentHtml = `
        <div class="content-card">
          <h2 class="section-h2">${esc(t("sec.highlights"))}</h2>
          <div class="features-grid">
            ${points
              .map(
                (pt) => `
              <div class="feature-box">
                <h3>${esc(pt.title)}</h3>
                <p>${esc(pt.body)}</p>
              </div>`
              )
              .join("")}
          </div>

          ${
            loc.crafting_note
              ? `<h2 class="section-h2">${esc(t("sec.crafting"))}</h2>
                 <div class="callout-box">${esc(loc.crafting_note)}</div>`
              : ""
          }

          ${
            controls.length > 0
              ? `<h2 class="section-h2">${esc(t("sec.controls"))}</h2>
                 <table class="controls-table">
                   <thead>
                     <tr>
                       <th>${esc(t("tbl.action"))}</th>
                       <th>${esc(t("tbl.keys"))}</th>
                     </tr>
                   </thead>
                   <tbody>
                     ${controls
                       .map(
                         (c) => `
                       <tr>
                         <td><strong>${esc(c.action)}</strong></td>
                         <td><span class="kbd-badge">${esc(c.keys)}</span></td>
                       </tr>`
                       )
                       .join("")}
                   </tbody>
                 </table>`
              : ""
          }
        </div>
      `;
    } else if (tab === "versions") {
      const vers = mod.merged_versions || [];
      tabContentHtml = `
        <div class="content-card">
          <h2 class="section-h2">${esc(t("ver.heading"))}</h2>
          <div style="overflow-x:auto">
            <table class="versions-table">
              <thead>
                <tr>
                  <th>${esc(t("ver.col_ver"))}</th>
                  <th>${esc(t("ver.col_compat"))}</th>
                  <th>${esc(t("ver.col_stats"))}</th>
                  <th>${esc(t("ver.col_date"))}</th>
                  <th>${esc(t("ver.col_dl"))}</th>
                </tr>
              </thead>
              <tbody>
                ${vers
                  .map((v) => {
                    const ch = v.channel || "patch";
                    return `
                      <tr>
                        <td>
                          <div style="display:flex;align-items:center;gap:0.45rem;flex-wrap:wrap">
                            <strong class="mono">${esc(v.tag || `v${v.version}`)}</strong>
                            <span class="ch-badge ch-${esc(ch)}">${esc(ch)}</span>
                          </div>
                          ${
                            v.sha256
                              ? `<button type="button" class="copy-chip mono" style="margin-top:0.35rem" data-copy="${esc(v.sha256)}">
                                   SHA-256: ${esc(v.sha256.slice(0, 10))}…
                                 </button>`
                              : ""
                          }
                        </td>
                        <td>
                          <span class="pill pill-mc mono">MC ${esc(mod.minecraft_version || "26.3")}</span>
                          <span class="pill pill-wasm mono">WASM</span>
                        </td>
                        <td class="mono" style="font-size:0.8rem;color:var(--text-secondary)">
                          ${esc(formatBytes(v.size_bytes))}
                          ${v.download_count ? ` · ${formatNumber(v.download_count)} dl` : ""}
                        </td>
                        <td style="color:var(--text-muted);font-size:0.82rem">${esc(formatShortDate(v.date))}</td>
                        <td>
                          <a href="${esc(v.download_url)}" download="${esc(hmodFile)}" class="btn-brand" style="padding:0.38rem 0.72rem;font-size:0.8rem">
                            ⬇ ${esc(t("ver.download_btn"))}
                          </a>
                        </td>
                      </tr>`;
                  })
                  .join("")}
              </tbody>
            </table>
          </div>
        </div>
      `;
    } else if (tab === "changelog") {
      const vers = mod.merged_versions || [];
      tabContentHtml = `
        <div class="content-card">
          <h2 class="section-h2">Changelog — ${esc(mod.name)}</h2>
          <div class="changelog-list">
            ${vers
              .map(
                (v) => `
              <article class="changelog-item">
                <div class="changelog-item-head">
                  <div style="display:flex;align-items:center;gap:0.5rem">
                    <strong class="mono" style="font-size:1rem">${esc(v.tag || `v${v.version}`)}</strong>
                    <span class="ch-badge ch-${esc(v.channel || "patch")}">${esc(v.label || v.channel || "Release")}</span>
                  </div>
                  <span class="mono" style="font-size:0.78rem;color:var(--text-muted)">${esc(formatShortDate(v.date))}</span>
                </div>
                <div class="changelog-body">
                  ${renderNotesHtml(v.notes_markdown)}
                </div>
              </article>`
              )
              .join("")}
          </div>
        </div>
      `;
    } else {
      tabContentHtml = renderInstallGuideCardHtml(mod);
    }

    root.innerHTML = `
      <nav class="breadcrumb" aria-label="Breadcrumb">
        <a href="#/">${esc(t("crumb.back"))}</a>
        <span>/</span>
        <strong style="color:var(--text)">${esc(mod.name)}</strong>
      </nav>

      <header class="project-header-card">
        <div class="project-header-main">
          <div class="project-icon-box">
            <img src="${esc(mod.icon_url)}" alt="${esc(mod.name)}" class="pixel-art" />
          </div>
          <div class="project-title-wrap">
            <h1>${esc(mod.name)}</h1>
            <p class="project-tagline">${esc(loc.tagline || "")}</p>
            <div class="pill-row">
              <span class="pill pill-wasm mono">${esc(mod.runtime_label || "WASM .hmod")} · ${esc(mod.latest_tag)}</span>
              <span class="pill pill-mc mono">Horizon · MC ${esc(mod.minecraft_version || "26.3")}</span>
              <span class="pill pill-side">${esc(t(`side.${mod.side || "both"}`))}</span>
              <span class="pill mono">${formatNumber(mod.total_downloads)} ${esc(t("card.downloads"))}</span>
            </div>
          </div>
        </div>

        <div class="project-header-actions">
          <a
            href="${esc(mod.latest_download_url)}"
            download="${esc(hmodFile)}"
            class="btn-brand btn-brand-lg"
          >
            ⬇ ${esc(t("proj.download"))} <code class="mono" style="font-weight:800">${esc(hmodFile)}</code>
          </a>
          <a
            href="https://github.com/${esc(hubRepo)}/issues/new/choose"
            target="_blank"
            rel="noopener"
            class="btn-secondary"
          >
            ${esc(t("proj.report"))} &#8599;
          </a>
        </div>
      </header>

      <div class="tabs-bar" role="tablist">
        ${["description", "versions", "changelog", "install"]
          .map(
            (tk) => `
          <button
            type="button"
            role="tab"
            class="tab-btn ${tab === tk ? "is-active" : ""}"
            data-switch-tab="${tk}"
          >
            ${esc(t(`tab.${tk}`))}
          </button>`
          )
          .join("")}
      </div>

      <div class="project-layout">
        <div>${tabContentHtml}</div>

        <aside class="project-sidebar">
          <div class="side-card">
            <h3>${esc(t("side.compat"))}</h3>
            <div class="kv-list">
              <div class="kv-row"><span>${esc(t("side.engine"))}</span><strong>Horizon (Rust)</strong></div>
              <div class="kv-row"><span>${esc(t("side.mc"))}</span><strong class="mono">Java ${esc(mod.minecraft_version || "26.3")}</strong></div>
              <div class="kv-row"><span>${esc(t("side.runtime"))}</span><strong style="color:var(--brand)">${esc(t("side.runtime_val"))}</strong></div>
              <div class="kv-row"><span>${esc(t("side.env"))}</span><strong>${esc(t(`side.${mod.side || "both"}`))}</strong></div>
              <div class="kv-row">
                <span>${esc(t("side.sdk"))}</span>
                <button type="button" class="copy-chip mono" data-copy="${esc(mod.sdk_commit || "")}">
                  ${esc(mod.sdk_short || "f1bb66f")}
                </button>
              </div>
              <div class="kv-row"><span>${esc(t("side.api"))}</span><strong class="mono">${esc(mod.api || "0.2")}</strong></div>
            </div>
          </div>

          <div class="side-card">
            <h3>${esc(t("side.links"))}</h3>
            <div class="side-links">
              <a href="https://github.com/${esc(hubRepo)}/issues/new?template=bug_report.yml" target="_blank" rel="noopener" class="side-link">
                <span>${esc(t("side.link_bug"))}</span><span>&#8599;</span>
              </a>
              <a href="https://github.com/${esc(hubRepo)}/issues/new?template=suggestion.yml" target="_blank" rel="noopener" class="side-link">
                <span>${esc(t("side.link_idea"))}</span><span>&#8599;</span>
              </a>
              <a href="https://github.com/${esc(hubRepo)}/releases" target="_blank" rel="noopener" class="side-link">
                <span>${esc(t("side.link_releases"))}</span><span>&#8599;</span>
              </a>
              ${
                mod.sound_credits_url
                  ? `<a href="${esc(mod.sound_credits_url)}" target="_blank" rel="noopener" class="side-link">
                       <span>${esc(t("side.link_audio"))}</span><span>&#8599;</span>
                     </a>`
                  : ""
              }
            </div>
          </div>

          <div class="side-card">
            <h3>${esc(t("side.creator"))}</h3>
            <div class="creator-row">
              <div class="creator-avatar">${esc(author.slice(0, 2).toUpperCase())}</div>
              <div>
                <div style="font-weight:750">${esc(author)}</div>
                <div style="font-size:0.77rem;color:var(--text-muted)">${esc(t("side.role"))}</div>
              </div>
            </div>
          </div>

          <div class="side-card">
            <h3>${esc(t("side.details"))}</h3>
            <div class="kv-list">
              <div class="kv-row"><span>${esc(t("side.mod_id"))}</span><strong class="mono">${esc(mod.id)}</strong></div>
              <div class="kv-row"><span>${esc(t("side.license"))}</span><strong>${esc(mod.license || "All Rights Reserved")}</strong></div>
            </div>
          </div>
        </aside>
      </div>
    `;

    root.querySelectorAll("[data-switch-tab]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const nextTab = btn.getAttribute("data-switch-tab");
        window.location.hash = `#/mod/${encodeURIComponent(mod.id)}/${nextTab}`;
      });
    });

    root.querySelectorAll("[data-copy]").forEach((btn) => {
      btn.addEventListener("click", () => copyText(btn.getAttribute("data-copy")));
    });
  }

  function renderInstallGuideCardHtml(mod) {
    const fileLabel = mod ? mod.hmod_filename || `${mod.id}.hmod` : "<mod>.hmod";
    return `
      <div class="content-card">
        <h2 class="section-h2">${esc(t("guide.title"))}</h2>
        <p style="color:var(--text-secondary);font-size:0.9rem;margin-top:0">${esc(t("guide.intro"))}</p>

        <div class="steps-grid">
          <div class="step-card">
            <div class="step-num mono">01</div>
            <div>
              <h4>${esc(t("guide.s1_t"))} (<code class="mono">${esc(fileLabel)}</code>)</h4>
              <p>${esc(t("guide.s1_d"))}</p>
            </div>
          </div>
          <div class="step-card">
            <div class="step-num mono">02</div>
            <div>
              <h4>${esc(t("guide.s2_t"))}</h4>
              <p>${esc(t("guide.s2_d"))}</p>
            </div>
          </div>
          <div class="step-card">
            <div class="step-num mono">03</div>
            <div>
              <h4>${esc(t("guide.s3_t"))}</h4>
              <p>${esc(t("guide.s3_d"))}</p>
            </div>
          </div>
        </div>

        <div class="callout-box callout-warn">
          ${esc(t("guide.warn"))}
        </div>

        <h3 class="section-h2" style="font-size:1rem">${esc(t("guide.mp_title"))}</h3>
        <p style="color:var(--text-secondary);font-size:0.87rem;margin:0">${esc(t("guide.mp_desc"))}</p>
      </div>
    `;
  }

  function renderGuidePage(root) {
    root.innerHTML = `
      <nav class="breadcrumb" aria-label="Breadcrumb">
        <a href="#/">${esc(t("crumb.back"))}</a>
        <span>/</span>
        <strong style="color:var(--text)">${esc(t("nav.guide"))}</strong>
      </nav>
      <div style="max-width:820px">
        ${renderInstallGuideCardHtml(null)}
      </div>
    `;
  }

  function renderApp() {
    const root = document.getElementById("app-root");
    if (!root) return;
    state.route = parseHashRoute();
    const mods = getEnrichedMods();
    syncShellLinksAndChrome(mods);

    if (state.route.page === "guide") {
      renderGuidePage(root);
      return;
    }

    if (state.route.page === "mod") {
      const found = mods.find((m) => m.id === state.route.modId || m.slug === state.route.modId);
      if (found) {
        renderModDetailPage(root, found);
        return;
      }
    }

    renderBrowsePage(root, mods);
  }

  function setupGlobalListeners() {
    const langBtn = document.getElementById("lang-toggle");
    if (langBtn) {
      langBtn.addEventListener("click", () => {
        state.lang = state.lang === "pt" ? "en" : "pt";
        try {
          localStorage.setItem("hmods_lang", state.lang);
        } catch (_) {}
        renderApp();
      });
    }

    window.addEventListener("hashchange", () => {
      window.scrollTo({ top: 0, behavior: "instant" });
      renderApp();
    });

    window.addEventListener("keydown", (e) => {
      if (e.key === "/" && document.activeElement && !["INPUT", "TEXTAREA", "SELECT"].includes(document.activeElement.tagName)) {
        const input = document.getElementById("mod-search-input");
        if (input) {
          e.preventDefault();
          input.focus();
        }
      }
    });
  }

  async function init() {
    setupGlobalListeners();
    state.catalog = await fetchCatalog();
    renderApp();
    const hubRepo = resolveHubRepo();
    state.releases = await fetchGitHubReleases(hubRepo);
    renderApp();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
