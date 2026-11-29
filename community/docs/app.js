(() => {
  "use strict";

  const FALLBACK_REPO = "celso-abreu/Just_a_Rifle-Community";
  const CACHE_PREFIX = "jar_gh_releases_v3_";
  const CACHE_TTL_MS = 180_000;

  const I18N = {
    pt: {
      "top.status": "Sempre atualizado",
      "hero.subtitle":
        "Uma única carabina de alavanca para o Horizon — leve, precisa e sempre na última versão.",
      "dl.cta": "Baixar",
      "install.heading": "Instalação",
      "install.s1": "Baixe o arquivo <code>just_a_rifle.hmod</code> acima.",
      "install.s2":
        "Mova para a pasta <code>horizon-mods/</code> da instância <em>(não use “Add native mod”)</em>.",
      "install.s3": "Abra o mundo e jogue.",
      "foot.notes": "Notas da versão",
      "foot.license": "Todos os direitos reservados"
    },
    en: {
      "top.status": "Always up to date",
      "hero.subtitle":
        "A single lever-action rifle for Horizon — lightweight, precise, and always on the latest build.",
      "dl.cta": "Download",
      "install.heading": "Installation",
      "install.s1": "Download <code>just_a_rifle.hmod</code> above.",
      "install.s2":
        "Drop it into your instance's <code>horizon-mods/</code> folder <em>(do not use “Add native mod”)</em>.",
      "install.s3": "Launch your world and play.",
      "foot.notes": "Release notes",
      "foot.license": "All Rights Reserved"
    }
  };

  let currentLang = detectInitialLang();
  let cachedBuildInfo = null;
  let cachedReleases = [];

  function detectInitialLang() {
    try {
      const saved = localStorage.getItem("jar_lang");
      if (saved === "pt" || saved === "en") return saved;
    } catch (_) {}
    const nav = (navigator.language || "en").toLowerCase();
    return nav.startsWith("pt") ? "pt" : "en";
  }

  function resolveCommunityRepo(info) {
    if (info && typeof info.repo === "string" && info.repo.includes("/")) {
      return info.repo;
    }
    try {
      const host = String(window.location.hostname || "").toLowerCase();
      if (host.endsWith(".github.io")) {
        const owner = host.slice(0, -".github.io".length);
        const seg = String(window.location.pathname || "")
          .split("/")
          .filter(Boolean)[0];
        if (owner && seg) {
          return `${owner}/${seg}`;
        }
      }
    } catch (_) {}
    return FALLBACK_REPO;
  }

  function formatBytes(bytes) {
    if (typeof bytes !== "number" || !Number.isFinite(bytes) || bytes <= 0) {
      return "WASM .hmod";
    }
    if (bytes >= 1024 * 1024) {
      return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    }
    return `${Math.round(bytes / 1024)} KB`;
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

  function findHmodAsset(release) {
    if (!release || !Array.isArray(release.assets)) return null;
    return (
      release.assets.find((a) => a.name === "just_a_rifle.hmod") ||
      release.assets.find((a) => String(a.name || "").endsWith(".hmod")) ||
      null
    );
  }

  async function fetchBuildInfo() {
    try {
      const res = await fetch("./build-info.json", { cache: "no-cache" });
      return res.ok ? await res.json() : null;
    } catch (_) {
      return null;
    }
  }

  async function fetchGitHubReleases(repoSlug) {
    const cacheKey = `${CACHE_PREFIX}${repoSlug}`;
    try {
      const cachedRaw = sessionStorage.getItem(cacheKey);
      if (cachedRaw) {
        const parsed = JSON.parse(cachedRaw);
        if (Date.now() - parsed.ts < CACHE_TTL_MS && Array.isArray(parsed.data)) {
          return parsed.data;
        }
      }
    } catch (_) {}

    try {
      const res = await fetch(`https://api.github.com/repos/${repoSlug}/releases?per_page=5`, {
        headers: { Accept: "application/vnd.github+json" }
      });
      if (!res.ok) return [];
      const data = await res.json();
      if (!Array.isArray(data)) return [];
      try {
        sessionStorage.setItem(cacheKey, JSON.stringify({ ts: Date.now(), data }));
      } catch (_) {}
      return data;
    } catch (_) {
      return [];
    }
  }

  function renderDynamicState() {
    const info = cachedBuildInfo;
    const repoSlug = resolveCommunityRepo(info);
    const releases = cachedReleases;
    const latestRel = (releases || []).find((r) => !r.draft && findHmodAsset(r));
    const latestAsset = latestRel ? findHmodAsset(latestRel) : null;

    let chosenTag = (info && info.tag) || "v0.12.0";
    let chosenUrl =
      (info && info.release_tagged_url) ||
      `https://github.com/${repoSlug}/releases/latest/download/just_a_rifle.hmod`;
    let chosenFilename = (info && info.hmod_filename) || "just_a_rifle.hmod";
    let chosenSize = info ? info.hmod_size_bytes : null;
    let chosenDate = info ? info.built_at_utc : null;
    let releaseNotesUrl = `https://github.com/${repoSlug}/releases/tag/${chosenTag}`;

    if (info && info.has_bundled_hmod && info.bundled_download_url) {
      chosenUrl = info.bundled_download_url;
      if (latestRel && latestAsset && compareSemver(latestRel.tag_name, info.tag) > 0) {
        chosenTag = latestRel.tag_name;
        chosenUrl = latestAsset.browser_download_url;
        chosenFilename = latestAsset.name;
        chosenSize = latestAsset.size;
        chosenDate = latestRel.published_at;
        releaseNotesUrl = latestRel.html_url || releaseNotesUrl;
      }
    } else if (latestRel && latestAsset) {
      if (!info || compareSemver(latestRel.tag_name, info.tag) >= 0) {
        chosenTag = latestRel.tag_name;
        chosenUrl = latestAsset.browser_download_url;
        chosenFilename = latestAsset.name;
        chosenSize = latestAsset.size;
        chosenDate = latestRel.published_at;
        releaseNotesUrl = latestRel.html_url || releaseNotesUrl;
      } else {
        chosenUrl = info.release_latest_url || chosenUrl;
      }
    }

    const repoLink = document.getElementById("github-repo-link");
    const dlBtn = document.getElementById("primary-download-btn");
    const dlBadge = document.getElementById("dl-badge");
    const metaSize = document.getElementById("meta-size");
    const metaDate = document.getElementById("meta-date");
    const footVer = document.getElementById("foot-version");
    const relLink = document.getElementById("release-link");

    if (repoLink) {
      repoLink.href = (info && info.repo_url) || `https://github.com/${repoSlug}`;
      repoLink.textContent = currentLang === "pt" ? "Comunidade" : "Community";
    }
    if (dlBtn) {
      dlBtn.href = chosenUrl;
      dlBtn.setAttribute("download", chosenFilename);
    }
    if (dlBadge) dlBadge.textContent = chosenTag;
    if (metaSize) metaSize.textContent = formatBytes(chosenSize);
    if (metaDate) metaDate.textContent = chosenDate ? formatShortDate(chosenDate) : "main";
    if (footVer) footVer.textContent = chosenTag;
    if (relLink) relLink.href = releaseNotesUrl;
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
  }

  async function init() {
    setupInteractions();
    applyTranslations();
    const info = await fetchBuildInfo();
    cachedBuildInfo = info;
    const repoSlug = resolveCommunityRepo(info);
    cachedReleases = await fetchGitHubReleases(repoSlug);
    renderDynamicState();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
