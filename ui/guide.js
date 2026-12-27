/* STORM LIMITS - Interactive 16-Language Visual Guide (Laws 46 & 61, DOM-calibrated corner pins) */
(function () {
  "use strict";

  const CHAPTERS = [
    {
      id: "main",
      titleKey: "guide_ch_main",
      img: "/guide/main.png",
      jumpTab: "home",
      jumpKey: "guide_jump_main",
      pins: [
        { n: 1, x: 23.6, y: 15.4, bx: 24.2, by: 15.8, bw: 28.9, bh: 12.5, tKey: "guide_m1_t", dKey: "guide_m1_d" },
        { n: 2, x: 81.7, y: 5.7, bx: 54.7, by: 6.1, bw: 26.4, bh: 31.9, tKey: "guide_m2_t", dKey: "guide_m2_d" },
        { n: 3, x: 20.3, y: 25.8, bx: 1.2, by: 26.2, bw: 18.5, bh: 57.3, tKey: "guide_m3_t", dKey: "guide_m3_d" },
        { n: 4, x: 22.0, y: 54.8, bx: 22.6, by: 55.2, bw: 75.5, bh: 19.0, tKey: "guide_m4_t", dKey: "guide_m4_d" },
        { n: 5, x: 22.0, y: 75.0, bx: 22.6, by: 75.4, bw: 75.5, bh: 18.8, tKey: "guide_m5_t", dKey: "guide_m5_d" }
      ]
    },
    {
      id: "vault",
      titleKey: "guide_ch_vault",
      img: "/guide/vault.png",
      jumpTab: "accounts",
      jumpKey: "guide_jump_vault",
      pins: [
        { n: 1, x: 27.0, y: 9.6, bx: 27.6, by: 10.0, bw: 44.7, bh: 18.4, tKey: "guide_v1_t", dKey: "guide_v1_d" },
        { n: 2, x: 72.1, y: 28.0, bx: 27.6, by: 28.4, bw: 43.9, bh: 21.2, tKey: "guide_v2_t", dKey: "guide_v2_d" },
        { n: 3, x: 27.0, y: 50.5, bx: 27.6, by: 50.9, bw: 44.7, bh: 14.4, tKey: "guide_v3_t", dKey: "guide_v3_d" },
        { n: 4, x: 72.9, y: 64.5, bx: 27.6, by: 64.9, bw: 44.7, bh: 12.1, tKey: "guide_v4_t", dKey: "guide_v4_d" },
        { n: 5, x: 27.0, y: 76.2, bx: 27.6, by: 76.6, bw: 44.7, bh: 9.8, tKey: "guide_v5_t", dKey: "guide_v5_d" }
      ]
    },
    {
      id: "whenreset",
      titleKey: "guide_ch_whenreset",
      img: "/guide/whenreset.png",
      jumpTab: "whenreset",
      jumpKey: "guide_jump_whenreset",
      pins: [
        { n: 1, x: 22.0, y: 7.0, bx: 22.6, by: 7.4, bw: 75.5, bh: 8.7, tKey: "guide_w1_t", dKey: "guide_w1_d" },
        { n: 2, x: 23.6, y: 27.3, bx: 24.2, by: 27.7, bw: 72.2, bh: 7.4, tKey: "guide_w2_t", dKey: "guide_w2_d" },
        { n: 3, x: 23.6, y: 36.2, bx: 24.2, by: 36.6, bw: 72.2, bh: 23.1, tKey: "guide_w3_t", dKey: "guide_w3_d" },
        { n: 4, x: 70.8, y: 18.0, bx: 71.4, by: 18.4, bw: 26.6, bh: 4.8, tKey: "guide_w4_t", dKey: "guide_w4_d" }
      ]
    },
    {
      id: "settings",
      titleKey: "guide_ch_settings",
      img: "/guide/settings.png",
      jumpAction: "settings",
      jumpKey: "guide_jump_settings",
      pins: [
        { n: 1, x: 13.5, y: 9.1, bx: 14.1, by: 9.5, bw: 71.7, bh: 5.6, tKey: "guide_s1_t", dKey: "guide_s1_d" },
        { n: 2, x: 85.0, y: 17.0, bx: 15.5, by: 17.4, bw: 68.9, bh: 10.1, tKey: "guide_s2_t", dKey: "guide_s2_d" },
        { n: 3, x: 14.9, y: 28.2, bx: 15.5, by: 28.6, bw: 68.9, bh: 23.7, tKey: "guide_s3_t", dKey: "guide_s3_d" },
        { n: 4, x: 85.0, y: 53.1, bx: 15.5, by: 53.5, bw: 68.9, bh: 31.0, tKey: "guide_s4_t", dKey: "guide_s4_d" },
        { n: 5, x: 86.9, y: 96.5, bx: 83.1, by: 92.6, bw: 3.2, bh: 4.4, tKey: "guide_s5_t", dKey: "guide_s5_d" }
      ]
    }
  ];

  const Guide = {
    chapterIdx: 0,
    pinIdx: 0,
    lastRenderKey: "",

    render(root, app, force) {
      if (!root) return;
      const langKey = (document.documentElement.lang || "en") + ":" + this.chapterIdx + ":" + this.pinIdx;
      if (!force && this.lastRenderKey === langKey && root.childElementCount > 0) {
        return;
      }
      this.lastRenderKey = langKey;
      const ch = CHAPTERS[this.chapterIdx] || CHAPTERS[0];
      const activePin = ch.pins[this.pinIdx] || ch.pins[0];

      root.innerHTML = `<div class="guide-shell">
        <div class="page-head">
          <div>
            <h1 class="page-title">${app.esc(app.t("guide_title"))}</h1>
            <p class="page-sub">${app.esc(app.t("guide_sub"))}</p>
          </div>
          <button class="btn-3d btn-primary" id="btnGuideJump" type="button">${app.esc(app.t(ch.jumpKey))}</button>
        </div>

        <div class="guide-tabs">
          ${CHAPTERS.map((c, i) => `<button class="guide-tab ${i === this.chapterIdx ? "active" : ""}" data-gch="${i}" type="button">${app.esc(app.t(c.titleKey))}</button>`).join("")}
        </div>

        <div class="guide-grid">
          <div class="guide-left-col">
            <div class="guide-shot-wrap" dir="ltr">
              <img src="${ch.img}" alt="${app.esc(app.t(ch.titleKey))}" draggable="false"/>
              ${ch.pins.map((p, i) => {
                return `<div class="guide-box ${i === this.pinIdx ? "active" : ""}" style="left:${p.bx}%;top:${p.by}%;width:${p.bw}%;height:${p.bh}%"></div>
                  <button class="guide-pin ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}" type="button" style="left:${p.x}%;top:${p.y}%" aria-label="${app.esc(app.t(p.tKey))}">${p.n}</button>`;
              }).join("")}
            </div>
            <div class="guide-kb-strip">
              <strong class="guide-kb-title">${app.esc(app.t("kb_title"))}:</strong>
              <span><kbd>Ctrl+K</kbd> ${app.esc(app.t("kb_search"))}</span>
              <span><kbd>Ctrl+R</kbd> ${app.esc(app.t("kb_refresh"))}</span>
              <span><kbd>Ctrl+,</kbd> ${app.esc(app.t("tip_settings"))}</span>
              <span><kbd>1-4</kbd> ${app.esc(app.t("kb_tabs"))}</span>
              <span><kbd>F1</kbd> ${app.esc(app.t("kb_guide_f1"))}</span>
              <span><kbd>&larr;/&rarr;</kbd> ${app.esc(app.t("kb_guide_arrows"))}</span>
              <span><kbd>Esc</kbd> ${app.esc(app.t("kb_esc"))}</span>
            </div>
          </div>

          <div class="guide-steps">
            <div class="guide-steps-list">
              ${ch.pins.map((p, i) => `<div class="guide-step-card ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}">
                <div class="guide-card-num">${p.n}</div>
                <div style="min-width:0">
                  <h4>${app.esc(app.t(p.tKey))}</h4>
                  <p>${app.esc(app.t(p.dKey))}</p>
                </div>
              </div>`).join("")}
            </div>
            <div class="guide-nav-row">
              <button class="btn-3d btn-sm btn-ghost" id="btnGuidePrev" type="button">${app.esc(app.t("guide_prev"))}</button>
              <span class="guide-counter tabular">${activePin.n} / ${ch.pins.length}</span>
              <button class="btn-3d btn-sm btn-primary" id="btnGuideNext" type="button">${app.esc(app.t("guide_next"))}</button>
            </div>
          </div>
        </div>
      </div>`;

      root.querySelectorAll("[data-gch]").forEach((b) => {
        b.onclick = () => {
          this.chapterIdx = Number(b.dataset.gch);
          this.pinIdx = 0;
          this.render(root, app, true);
        };
      });
      root.querySelectorAll("[data-gpin]").forEach((el) => {
        el.onclick = () => {
          this.pinIdx = Number(el.dataset.gpin);
          this.render(root, app, true);
        };
      });
      const prev = document.getElementById("btnGuidePrev");
      if (prev) prev.onclick = () => {
        this.pinIdx = (this.pinIdx - 1 + ch.pins.length) % ch.pins.length;
        this.render(root, app, true);
      };
      const next = document.getElementById("btnGuideNext");
      if (next) next.onclick = () => {
        this.pinIdx = (this.pinIdx + 1) % ch.pins.length;
        this.render(root, app, true);
      };
      const jump = document.getElementById("btnGuideJump");
      if (jump) jump.onclick = () => {
        if (ch.jumpAction === "settings") {
          app.openSettings();
        } else {
          app.switchTab(ch.jumpTab || "home");
        }
      };
    },

    step(delta, app) {
      const ch = CHAPTERS[this.chapterIdx] || CHAPTERS[0];
      this.pinIdx = (this.pinIdx + delta + ch.pins.length) % ch.pins.length;
      const root = document.getElementById("guideViewRoot");
      if (root) this.render(root, app, true);
    }
  };

  window.STORM_GUIDE = Guide;
})();
