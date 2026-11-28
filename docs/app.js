(() => {
  "use strict";

  const REPO = "celso-abreu/Just_a_Rifle";
  const CACHE_KEY = "jar_gh_releases_v2";
  const CACHE_TTL_MS = 180_000;

  const I18N = {
    pt: {
      "top.status": "Sempre atualizado",
      "hero.subtitle":
        "Uma única carabina de alavanca para o Horizon — leve, precisa e sempre na última versão.",
      "dl.cta": "Baixar",
      "dl.sha": "Copiar SHA-256",
      "dl.copied": "SHA-256 copiado ✓",
      "install.heading": "Instalação",
      "install.s1": "Baixe o arquivo <code>just_a_rifle.hmod</code> acima.",
      "install.s2":
        "Mova para a pasta <code>horizon-mods/</code> da instância <em>(não use “Add native mod”)</em>.",
      "install.s3": "Abra o mundo e jogue.",
      "foot.notes": "Notas da versão"
    },
    en: {
      "top.status": "Always up to date",
      "hero.subtitle":
        "A single lever-action rifle for Horizon — lightweight, precise, and always on the latest build.",
      "dl.cta": "Download",
      "dl.sha": "Copy SHA-256",
      "dl.copied": "SHA-256 copied ✓",
      "install.heading": "Installation",
      "install.s1": "Download <code>just_a_rifle.hmod</code> above.",
      "install.s2":
        "Drop it into your instance's <code>horizon-mods/</code> folder <em>(do not use “Add native mod”)</em>.",
      "install.s3": "Launch your world and play.",
      "foot.notes": "Release notes"
    }
  };

  let currentLang = detectInitialLang();
  let cachedBuildInfo = null;
  let cachedReleases = [];
  let activeSha = null;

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
      const res = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=5`, {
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

  function renderDynamicState() {
    const info = cachedBuildInfo;
    const releases = cachedReleases;
    const latestRel = (releases || []).find((r) => !r.draft && findHmodAsset(r));
    const latestAsset = latestRel ? findHmodAsset(latestRel) : null;

    let chosenTag = (info && info.tag) || "v0.11.0";
    let chosenUrl =
      (info && info.release_tagged_url) ||
      `https://github.com/${REPO}/releases/latest/download/just_a_rifle.hmod`;
    let chosenFilename = (info && info.hmod_filename) || "just_a_rifle.hmod";
    let chosenSize = info ? info.hmod_size_bytes : null;
    let chosenDate = info ? info.built_at_utc : null;
    let chosenSha = info ? info.hmod_sha256 : null;
    let releaseNotesUrl = `https://github.com/${REPO}/releases/tag/${chosenTag}`;

    if (info && info.has_bundled_hmod && info.bundled_download_url) {
      chosenUrl = info.bundled_download_url;
      if (latestRel && latestAsset && compareSemver(latestRel.tag_name, info.tag) > 0) {
        chosenTag = latestRel.tag_name;
        chosenUrl = latestAsset.browser_download_url;
        chosenFilename = latestAsset.name;
        chosenSize = latestAsset.size;
        chosenDate = latestRel.published_at;
        chosenSha = null;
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
        chosenUrl = info.release_latest_url;
      }
    }

    activeSha = chosenSha;

    const dlBtn = document.getElementById("primary-download-btn");
    const dlBadge = document.getElementById("dl-badge");
    const metaSize = document.getElementById("meta-size");
    const metaDate = document.getElementById("meta-date");
    const shaSep = document.getElementById("sha-sep");
    const shaBtn = document.getElementById("copy-sha-btn");
    const footVer = document.getElementById("foot-version");
    const relLink = document.getElementById("release-link");

    if (dlBtn) {
      dlBtn.href = chosenUrl;
      dlBtn.setAttribute("download", chosenFilename);
    }
    if (dlBadge) dlBadge.textContent = chosenTag;
    if (metaSize) metaSize.textContent = formatBytes(chosenSize);
    if (metaDate) metaDate.textContent = chosenDate ? formatShortDate(chosenDate) : "main";
    if (footVer) footVer.textContent = chosenTag;
    if (relLink) relLink.href = releaseNotesUrl;

    if (shaBtn && shaSep) {
      if (chosenSha) {
        shaBtn.hidden = false;
        shaSep.hidden = false;
        shaBtn.textContent = t("dl.sha");
        shaBtn.title = chosenSha;
      } else {
        shaBtn.hidden = true;
        shaSep.hidden = true;
      }
    }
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

    const shaBtn = document.getElementById("copy-sha-btn");
    if (shaBtn) {
      shaBtn.addEventListener("click", async () => {
        if (!activeSha || !navigator.clipboard) return;
        try {
          await navigator.clipboard.writeText(activeSha);
          shaBtn.textContent = t("dl.copied");
          setTimeout(() => {
            shaBtn.textContent = t("dl.sha");
          }, 1800);
        } catch (_) {}
      });
    }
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
