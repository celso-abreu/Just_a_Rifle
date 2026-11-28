(() => {
  "use strict";

  const REPO = "celso-abreu/Just_a_Rifle";
  const CACHE_KEY = "jar_gh_releases_v1";
  const CACHE_TTL_MS = 180_000;

  const I18N = {
    pt: {
      "nav.install": "Instalação",
      "nav.features": "Recursos",
      "nav.releases": "Versões",
      "hero.title": "Apenas um rifle. Feito com precisão.",
      "hero.lead":
        "Uma única carabina de alavanca artesanal para o <strong>Horizon</strong> (Minecraft: Java Edition 26.3 em Rust) — sem pacotes inchados de armas, distribuída como um único arquivo <code>.hmod</code> WebAssembly leve, seguro e sempre sincronizado com a branch principal.",
      "dl.cta": "Baixar",
      "dl.releases_btn": "Releases no GitHub ↗",
      "dl.sync_ready": "Sempre atualizado · Sincronizado automaticamente com main",
      "dl.copy_sha": "Copiar SHA-256",
      "dl.copied_sha": "Copiado! ✓",
      "meta.version": "Versão Atual",
      "meta.format": "Pacote",
      "meta.updated": "Atualizado",
      "stat.damage": "Dano / Headshot",
      "stat.speed": "Velocidade",
      "stat.tube": "Tubo",
      "stat.config": "Opções Config",
      "audio.label": "Prévia de Áudio CC0 (48 kHz)",
      "audio.fire": "Disparo",
      "audio.lever": "Alavanca",
      "audio.whiz": "Ricochete",
      "install.title": "Como Instalar em 30 Segundos",
      "install.subtitle":
        "Pacote WebAssembly puro (<code>.hmod</code>) — sem compilação manual e sem aviso de código nativo.",
      "install.s1_title": "Baixe o pacote .hmod",
      "install.s1_desc":
        "Clique em <strong>Baixar <code>just_a_rifle.hmod</code></strong> acima para obter o arquivo mais recente já verificado pelo CI.",
      "install.s2_title": "Coloque em horizon-mods/",
      "install.s2_desc":
        "No launcher do Horizon, abra a instância, clique em <strong>Abrir a pasta da instância</strong> e solte o arquivo dentro da pasta <code>horizon-mods/</code> (crie-a se não existir).",
      "install.s3_title": "Entre no mundo e jogue",
      "install.s3_desc":
        "Pronto! Personalize mira, HUD, volume por canal e efeitos em <strong>Opções &gt; Mods &gt; Just a Rifle &gt; Config</strong>.",
      "install.note":
        "<strong>Dica:</strong> Não use o botão <em>\"Add a native mod from GitHub\"</em> do launcher — essa opção aceita apenas mods nativos (<code>.dll</code>/<code>.so</code>) e recusa pacotes seguros WebAssembly (<code>.hmod</code>). Basta copiar o arquivo <code>just_a_rifle.hmod</code> para <code>horizon-mods/</code>.",
      "feat.title": "Destaques do Mod",
      "feat.subtitle":
        "Engenharia focada em uma única arma icônica com física, acústica e integração completa ao Survival.",
      "feat.c1_title": "Balística .44-40 & Física Direcional",
      "feat.c1_b1": "14 de dano base e 21 (1,5×) em headshots sub-tick 3D raio-AABB com queda suave acima de 40 m.",
      "feat.c1_b2": "Atravessa folhas, vidraças e teias de aranha, e ricocheteia em ângulos rasantes (<= 25°) em metal e pedra.",
      "feat.c1_b3": "Alavancas obedecem ao ponto e direção do tiro; botões de madeira quebram enquanto os de pedra acionam no impacto frontal.",
      "feat.c1_b4": "Apaga pavios de velas de raspão, derruba lanternas pela corrente, empurra vagões nos trilhos e acende TNT.",
      "feat.c2_title": "Áudio Espacial 3D (48 kHz)",
      "feat.c2_b1": "23 arquivos Vorbis .ogg CC0 padronizados em 48 kHz (21 Mono 3D espaciais + 2 Stereo locais).",
      "feat.c2_b2": "Estalo supersônico (bullet crack) e assobio Doppler (whiz) na passagem próxima do projétil.",
      "feat.c2_b3": "Ecos reais de caverna vs. vale aberto com atraso acústico (340 m/s) e concussão interna opcional.",
      "feat.c2_b4": "Foley 3D completo em multiplayer: recarga, ciclo da alavanca e cápsulas deslizando no gelo ou amortecendo na neve.",
      "feat.c3_title": "Animação 3D, HUD & Sobrevivência",
      "feat.c3_b1": "Conjunto articulado em 5 peças + malhas 3D LOD leves para inventário sem quedas de FPS.",
      "feat.c3_b2": "5 posturas em 3ª pessoa (F5/multiplayer) e bandoleira diagonal nas costas ao equipar na mão secundária (F).",
      "feat.c3_b3": "14 conquistas, espólio em minas/postos/mansões/pirâmides e cartuchos .44-40 largados por Illagers.",
      "feat.c3_b4": "Proteção contra corrupção de munição em Bigorna/Rebolo/Mending e tradução em PT-BR, PT-PT e EN-US.",
      "recipe.rifle":
        "Bancada 3×3: 1× Gancho de Armadilha, 4× Barras de Ferro, 1× Tábua de Carvalho e 1× Graveto.",
      "recipe.ammo_title": "Cartuchos .44-40 (×6)",
      "recipe.ammo":
        "Receita sem forma (Shapeless): 1× Pólvora + 1× Barra de Cobre + 1× Pepita de Ferro → 6 cartuchos.",
      "rel.title": "Notas da Versão & Histórico",
      "rel.subtitle":
        "Gerado automaticamente a partir do CHANGELOG.md e da API de Releases do GitHub a cada atualização na branch main.",
      "rel.changelog_heading": "Últimas Alterações",
      "rel.builds_heading": "Downloads Diretos (Releases)",
      "rel.downloads_word": "downloads",
      "rel.latest_cdn": "Build Atual (Pages CDN)",
      "rel.no_releases": "Ver todas as versões no GitHub Releases ↗"
    },
    en: {
      "nav.install": "Install",
      "nav.features": "Features",
      "nav.releases": "Releases",
      "hero.title": "Just one rifle. Finely crafted.",
      "hero.lead":
        "One handcrafted lever-action rifle for <strong>Horizon</strong> (Minecraft: Java Edition 26.3 in Rust) — zero gunpack bloat, packaged as a single lightweight, sandboxed WebAssembly <code>.hmod</code> kept automatically in sync with <code>main</code>.",
      "dl.cta": "Download",
      "dl.releases_btn": "GitHub Releases ↗",
      "dl.sync_ready": "Always up to date · Automatically synced with main",
      "dl.copy_sha": "Copy SHA-256",
      "dl.copied_sha": "Copied! ✓",
      "meta.version": "Latest Version",
      "meta.format": "Package",
      "meta.updated": "Updated",
      "stat.damage": "Base / Headshot",
      "stat.speed": "Muzzle Speed",
      "stat.tube": "Magazine",
      "stat.config": "Config Options",
      "audio.label": "CC0 Audio Preview (48 kHz)",
      "audio.fire": "Gunshot",
      "audio.lever": "Lever Cycle",
      "audio.whiz": "Ricochet",
      "install.title": "Install in 30 Seconds",
      "install.subtitle":
        "Pure WebAssembly package (<code>.hmod</code>) — no manual compilation and no native-code prompt.",
      "install.s1_title": "Download the .hmod file",
      "install.s1_desc":
        "Click <strong>Download <code>just_a_rifle.hmod</code></strong> above to grab the latest CI-verified package.",
      "install.s2_title": "Drop into horizon-mods/",
      "install.s2_desc":
        "In the Horizon launcher, open your instance, click <strong>Open the instance folder</strong>, and place the file inside <code>horizon-mods/</code> (create the folder if needed).",
      "install.s3_title": "Launch and play",
      "install.s3_desc":
        "Done! Tune ADS mode, HUD counter, per-channel audio, and world FX under <strong>Options &gt; Mods &gt; Just a Rifle &gt; Config</strong>.",
      "install.note":
        "<strong>Tip:</strong> Do not use the launcher's <em>\"Add a native mod from GitHub\"</em> dialog — that dialog is strictly for native mods and rejects sandboxed WebAssembly (<code>.hmod</code>) packages. Simply drop <code>just_a_rifle.hmod</code> into <code>horizon-mods/</code>.",
      "feat.title": "Mod Highlights",
      "feat.subtitle":
        "Focused engineering around one iconic firearm with realistic ballistics, 3D acoustics, and deep Survival integration.",
      "feat.c1_title": ".44-40 Ballistics & Directional Physics",
      "feat.c1_b1": "14 base damage and 21 (1.5×) sub-tick 3D ray-AABB headshots with smooth falloff past 40 m.",
      "feat.c1_b2": "Shoots through leaves, glass panes, and cobwebs, and skips once on shallow (<= 25°) metal/stone grazes.",
      "feat.c1_b3": "Levers obey exact hit zone & shot vector; wooden buttons shatter while stone buttons depress on inward hits.",
      "feat.c1_b4": "Snuffs candle wicks on top grazes, drops hanging lanterns by their chain, shoves iron minecarts, and primes TNT.",
      "feat.c2_title": "3D Spatial Audio (48 kHz)",
      "feat.c2_b1": "23 CC0 48 kHz Vorbis .ogg assets (21 Mono 3D attenuated + 2 local 1st-person Stereo foleys).",
      "feat.c2_b2": "Supersonic N-wave bullet cracks and subsonic Doppler whizzes at closest point of approach.",
      "feat.c2_b3": "Sky-probed cave slapback vs. open-valley echoes with 340 m/s acoustic travel delay and optional indoor concussion.",
      "feat.c2_b4": "Full multiplayer 3D foley: remote reload, lever cycle, and brass casings sliding on ice or muffling in snow.",
      "feat.c3_title": "3D Rig, HUD & Survival",
      "feat.c3_b1": "Articulated 5-part receiver assembly + compact 3D LOD meshes for zero-lag inventory rendering.",
      "feat.c3_b2": "5 dynamic two-handed 3rd-person stances (F5/multiplayer) plus 44° diagonal back-sling in off-hand (F).",
      "feat.c3_b3": "14 advancements, dungeon/mineshaft/outpost/mansion/pyramid loot, and Looting-scaled Illager .44-40 drops.",
      "feat.c3_b4": "Anvil/Grindstone/Mending ammo-integrity guards and full EN-US, PT-BR, and PT-PT localization.",
      "recipe.rifle":
        "3×3 Crafting: 1× Tripwire Hook, 4× Iron Ingots, 1× Oak Planks, and 1× Stick.",
      "recipe.ammo_title": ".44-40 Cartridges (×6)",
      "recipe.ammo":
        "Shapeless Crafting: 1× Gunpowder + 1× Copper Ingot + 1× Iron Nugget → 6 cartridges.",
      "rel.title": "Release Notes & Version History",
      "rel.subtitle":
        "Automatically generated from CHANGELOG.md and the GitHub Releases API on every main branch update.",
      "rel.changelog_heading": "Recent Changes",
      "rel.builds_heading": "Direct Downloads (Releases)",
      "rel.downloads_word": "downloads",
      "rel.latest_cdn": "Latest Build (Pages CDN)",
      "rel.no_releases": "View all versions on GitHub Releases ↗"
    }
  };

  let currentLang = detectInitialLang();
  let cachedBuildInfo = null;
  let cachedReleases = [];
  let activeAudio = null;
  let activeAudioBtn = null;

  function detectInitialLang() {
    try {
      const saved = localStorage.getItem("jar_lang");
      if (saved === "pt" || saved === "en") return saved;
    } catch (_) {}
    const nav = (navigator.language || "en").toLowerCase();
    return nav.startsWith("pt") ? "pt" : "en";
  }

  function t(key) {
    return (I18N[currentLang] && I18N[currentLang][key]) || I18N.pt[key] || key;
  }

  function formatBytes(bytes) {
    if (typeof bytes !== "number" || !Number.isFinite(bytes) || bytes <= 0) {
      return ".hmod (WASM)";
    }
    if (bytes >= 1024 * 1024) {
      return `${(bytes / (1024 * 1024)).toFixed(2)} MB (.hmod)`;
    }
    return `${Math.round(bytes / 1024)} KB (.hmod)`;
  }

  function formatShortDate(iso) {
    if (!iso) return "main";
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return "main";
    return d.toLocaleDateString(currentLang === "pt" ? "pt-BR" : "en-US", {
      year: "numeric",
      month: "short",
      day: "2-digit"
    });
  }

  function parseSemver(tag) {
    const m = String(tag || "").match(/(\d+)\.(\d+)\.(\d+)/);
    if (!m) return [0, 0, 0];
    return [Number(m[1]), Number(m[2]), Number(m[3])];
  }

  function compareSemver(a, b) {
    const pa = parseSemver(a);
    const pb = parseSemver(b);
    for (let i = 0; i < 3; i++) {
      if (pa[i] !== pb[i]) return pa[i] - pb[i];
    }
    return 0;
  }

  function applyTranslations() {
    document.documentElement.lang = currentLang === "pt" ? "pt-BR" : "en";
    const toggle = document.getElementById("lang-toggle");
    if (toggle) toggle.textContent = currentLang === "pt" ? "EN" : "PT";

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key && I18N[currentLang][key]) {
        el.innerHTML = I18N[currentLang][key];
      }
    });

    renderDynamicState();
  }

  async function fetchBuildInfo() {
    try {
      const res = await fetch("./build-info.json", { cache: "no-cache" });
      if (!res.ok) return null;
      return await res.json();
    } catch (_) {
      return null;
    }
  }

  async function fetchGitHubReleases() {
    try {
      const cachedRaw = sessionStorage.getItem(CACHE_KEY);
      if (cachedRaw) {
        const parsed = JSON.parse(cachedRaw);
        if (Date.now() - parsed.ts < CACHE_TTL_MS && Array.isArray(parsed.data)) {
          return parsed.data;
        }
      }
    } catch (_) {}

    try {
      const res = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=10`, {
        headers: { Accept: "application/vnd.github+json" }
      });
      if (!res.ok) return [];
      const data = await res.json();
      if (!Array.isArray(data)) return [];
      try {
        sessionStorage.setItem(CACHE_KEY, JSON.stringify({ ts: Date.now(), data }));
      } catch (_) {}
      return data;
    } catch (_) {
      return [];
    }
  }

  function findHmodAsset(release) {
    if (!release || !Array.isArray(release.assets)) return null;
    return (
      release.assets.find((a) => a.name === "just_a_rifle.hmod") ||
      release.assets.find((a) => String(a.name || "").endsWith(".hmod")) ||
      null
    );
  }

  function renderChangelog(entries) {
    const container = document.getElementById("changelog-container");
    if (!container) return;
    container.textContent = "";

    if (!Array.isArray(entries) || entries.length === 0) {
      const link = document.createElement("a");
      link.href = `https://github.com/${REPO}/blob/main/CHANGELOG.md`;
      link.target = "_blank";
      link.rel = "noopener";
      link.textContent = "CHANGELOG.md ↗";
      container.appendChild(link);
      return;
    }

    entries.slice(0, 3).forEach((sec) => {
      const wrap = document.createElement("div");
      wrap.className = "changelog-entry";

      const title = document.createElement("div");
      title.className = "changelog-title";
      title.textContent = sec.title ? `${sec.tag} — ${sec.title}` : String(sec.tag);
      wrap.appendChild(title);

      if (Array.isArray(sec.highlights) && sec.highlights.length > 0) {
        const ul = document.createElement("ul");
        ul.className = "changelog-list";
        sec.highlights.slice(0, 5).forEach((item) => {
          const li = document.createElement("li");
          li.textContent = item;
          ul.appendChild(li);
        });
        wrap.appendChild(ul);
      }

      container.appendChild(wrap);
    });
  }

  function renderReleasesList(buildInfo, releases) {
    const listEl = document.getElementById("releases-list");
    if (!listEl) return;
    listEl.textContent = "";

    let added = 0;

    if (buildInfo && buildInfo.has_bundled_hmod && buildInfo.bundled_download_url) {
      const row = document.createElement("div");
      row.className = "release-row";

      const left = document.createElement("div");
      const strong = document.createElement("strong");
      strong.className = "mono";
      strong.textContent = buildInfo.tag;
      const sub = document.createElement("div");
      sub.style.fontSize = "0.76rem";
      sub.style.color = "var(--text-dim)";
      sub.textContent = `${t("rel.latest_cdn")} · ${formatBytes(buildInfo.hmod_size_bytes)}`;
      left.appendChild(strong);
      left.appendChild(sub);

      const dl = document.createElement("a");
      dl.className = "release-dl-link mono";
      dl.href = buildInfo.bundled_download_url;
      dl.setAttribute("download", buildInfo.hmod_filename || "just_a_rifle.hmod");
      dl.textContent = "⬇ .hmod";

      row.appendChild(left);
      row.appendChild(dl);
      listEl.appendChild(row);
      added++;
    }

    (releases || []).forEach((rel) => {
      const asset = findHmodAsset(rel);
      if (!asset) return;

      const row = document.createElement("div");
      row.className = "release-row";

      const left = document.createElement("div");
      const strong = document.createElement("strong");
      strong.className = "mono";
      strong.textContent = rel.tag_name || rel.name || "release";

      const sub = document.createElement("div");
      sub.style.fontSize = "0.76rem";
      sub.style.color = "var(--text-dim)";
      const dlCount = typeof asset.download_count === "number" ? ` · ${asset.download_count} ${t("rel.downloads_word")}` : "";
      sub.textContent = `${formatShortDate(rel.published_at)} · ${formatBytes(asset.size)}${dlCount}`;

      left.appendChild(strong);
      left.appendChild(sub);

      const dl = document.createElement("a");
      dl.className = "release-dl-link mono";
      dl.href = asset.browser_download_url;
      dl.textContent = `⬇ ${asset.name}`;

      row.appendChild(left);
      row.appendChild(dl);
      listEl.appendChild(row);
      added++;
    });

    if (added === 0) {
      const fallback = document.createElement("a");
      fallback.href = `https://github.com/${REPO}/releases`;
      fallback.target = "_blank";
      fallback.rel = "noopener";
      fallback.textContent = t("rel.no_releases");
      listEl.appendChild(fallback);
    }
  }

  function renderDynamicState() {
    const info = cachedBuildInfo;
    const releases = cachedReleases;

    const latestReleaseWithAsset = (releases || []).find((r) => !r.draft && findHmodAsset(r));
    const latestAsset = latestReleaseWithAsset ? findHmodAsset(latestReleaseWithAsset) : null;

    let totalDownloads = 0;
    (releases || []).forEach((r) => {
      (r.assets || []).forEach((a) => {
        if (String(a.name || "").endsWith(".hmod") && typeof a.download_count === "number") {
          totalDownloads += a.download_count;
        }
      });
    });

    let chosenTag = (info && info.tag) || "v0.11.0";
    let chosenUrl =
      (info && info.release_tagged_url) ||
      `https://github.com/${REPO}/releases/latest/download/just_a_rifle.hmod`;
    let chosenFilename = (info && info.hmod_filename) || "just_a_rifle.hmod";
    let chosenSize = info ? info.hmod_size_bytes : null;
    let chosenDate = info ? info.built_at_utc : null;
    let chosenSha = info ? info.hmod_sha256 : null;

    if (info && info.has_bundled_hmod && info.bundled_download_url) {
      chosenUrl = info.bundled_download_url;
      if (
        latestReleaseWithAsset &&
        latestAsset &&
        compareSemver(latestReleaseWithAsset.tag_name, info.tag) > 0
      ) {
        chosenTag = latestReleaseWithAsset.tag_name;
        chosenUrl = latestAsset.browser_download_url;
        chosenFilename = latestAsset.name;
        chosenSize = latestAsset.size;
        chosenDate = latestReleaseWithAsset.published_at;
        chosenSha = null;
      }
    } else if (latestReleaseWithAsset && latestAsset) {
      if (!info || compareSemver(latestReleaseWithAsset.tag_name, info.tag) >= 0) {
        chosenTag = latestReleaseWithAsset.tag_name;
        chosenUrl = latestAsset.browser_download_url;
        chosenFilename = latestAsset.name;
        chosenSize = latestAsset.size;
        chosenDate = latestReleaseWithAsset.published_at;
      } else {
        chosenUrl = info.release_latest_url;
      }
    }

    const navVer = document.getElementById("nav-version");
    const dlBtn = document.getElementById("primary-download-btn");
    const dlBadge = document.getElementById("dl-badge");
    const metaVer = document.getElementById("meta-version");
    const metaSize = document.getElementById("meta-size");
    const metaSdk = document.getElementById("meta-sdk");
    const metaDate = document.getElementById("meta-date");
    const dlCounter = document.getElementById("download-counter");
    const shaRow = document.getElementById("sha-row");
    const shaVal = document.getElementById("sha-value");
    const statOpts = document.getElementById("stat-options");
    const footerStamp = document.getElementById("footer-build-stamp");

    if (navVer) navVer.textContent = chosenTag;
    if (dlBadge) dlBadge.textContent = chosenTag;
    if (metaVer) metaVer.textContent = chosenTag;
    if (metaSize) metaSize.textContent = formatBytes(chosenSize);
    if (metaSdk && info && info.sdk_short) {
      metaSdk.textContent = `${info.sdk_short} (MC 26.3)`;
    }
    if (metaDate) {
      metaDate.textContent = chosenDate ? formatShortDate(chosenDate) : "main";
    }
    if (dlBtn) {
      dlBtn.href = chosenUrl;
      dlBtn.setAttribute("download", chosenFilename);
    }
    if (dlCounter) {
      dlCounter.textContent =
        totalDownloads > 0 ? `${totalDownloads.toLocaleString()} ${t("rel.downloads_word")}` : "";
    }
    if (shaRow && shaVal) {
      if (chosenSha) {
        shaVal.textContent = chosenSha;
        shaRow.hidden = false;
      } else {
        shaRow.hidden = true;
      }
    }
    if (statOpts && info && info.stats && info.stats.config_options) {
      statOpts.textContent = String(info.stats.config_options);
    }
    if (footerStamp && info) {
      const shaPart = info.git_sha ? ` · commit ${info.git_sha}` : "";
      footerStamp.textContent = `${chosenTag} · SDK ${info.sdk_short}${shaPart}`;
    }

    if (info && Array.isArray(info.changelog)) {
      renderChangelog(info.changelog);
    }
    renderReleasesList(info, releases);
  }

  function setupInteractions() {
    const langBtn = document.getElementById("lang-toggle");
    if (langBtn) {
      langBtn.addEventListener("click", () => {
        currentLang = currentLang === "pt" ? "en" : "pt";
        try {
          localStorage.setItem("jar_lang", currentLang);
        } catch (_) {}
        applyTranslations();
      });
    }

    const copyBtn = document.getElementById("copy-sha-btn");
    if (copyBtn) {
      copyBtn.addEventListener("click", async () => {
        const sha = cachedBuildInfo && cachedBuildInfo.hmod_sha256;
        if (!sha || !navigator.clipboard) return;
        try {
          await navigator.clipboard.writeText(sha);
          copyBtn.textContent = t("dl.copied_sha");
          setTimeout(() => {
            copyBtn.textContent = t("dl.copy_sha");
          }, 1800);
        } catch (_) {}
      });
    }

    document.querySelectorAll(".sound-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        const src = btn.getAttribute("data-sound");
        if (!src) return;
        if (activeAudio) {
          activeAudio.pause();
          activeAudio.currentTime = 0;
          if (activeAudioBtn) activeAudioBtn.classList.remove("playing");
        }
        const audio = new Audio(src);
        audio.volume = 0.75;
        activeAudio = audio;
        activeAudioBtn = btn;
        btn.classList.add("playing");
        audio.addEventListener("ended", () => {
          btn.classList.remove("playing");
        });
        audio.play().catch(() => {
          btn.classList.remove("playing");
        });
      });
    });
  }

  async function init() {
    setupInteractions();
    applyTranslations();
    const [info, releases] = await Promise.all([fetchBuildInfo(), fetchGitHubReleases()]);
    cachedBuildInfo = info;
    cachedReleases = releases;
    renderDynamicState();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
