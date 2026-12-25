/* STORM LIMITS - Interactive 16-Language Visual Guide (Law #46, STORM READER parity) */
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
        { n: 1, x: 35, y: 18, bx: 21.5, by: 5, bw: 32, bh: 28, tKey: "guide_m1_t", dKey: "guide_m1_d" },
        { n: 2, x: 68, y: 19, bx: 54, by: 7, bw: 28, bh: 25, tKey: "guide_m2_t", dKey: "guide_m2_d" },
        { n: 3, x: 10, y: 39, bx: 1, by: 24, bw: 19, bh: 34, tKey: "guide_m3_t", dKey: "guide_m3_d" },
        { n: 4, x: 59, y: 63, bx: 21.5, by: 54, bw: 76.5, bh: 18.5, tKey: "guide_m4_t", dKey: "guide_m4_d" },
        { n: 5, x: 59, y: 84, bx: 21.5, by: 74, bw: 76.5, bh: 19, tKey: "guide_m5_t", dKey: "guide_m5_d" }
      ]
    },
    {
      id: "vault",
      titleKey: "guide_ch_vault",
      img: "/guide/vault.png",
      jumpTab: "accounts",
      jumpKey: "guide_jump_vault",
      pins: [
        { n: 1, x: 50, y: 22, bx: 29, by: 14.5, bw: 42, bh: 16, tKey: "guide_v1_t", dKey: "guide_v1_d" },
        { n: 2, x: 50, y: 42, bx: 29, by: 31.5, bw: 42, bh: 21, tKey: "guide_v2_t", dKey: "guide_v2_d" },
        { n: 3, x: 50, y: 63, bx: 29, by: 53.5, bw: 42, bh: 18, tKey: "guide_v3_t", dKey: "guide_v3_d" },
        { n: 4, x: 50, y: 79, bx: 29, by: 72.5, bw: 42, bh: 13.5, tKey: "guide_v4_t", dKey: "guide_v4_d" }
      ]
    },
    {
      id: "whenreset",
      titleKey: "guide_ch_whenreset",
      img: "/guide/whenreset.png",
      jumpTab: "whenreset",
      jumpKey: "guide_jump_whenreset",
      pins: [
        { n: 1, x: 56, y: 12, bx: 21.5, by: 6.5, bw: 76.5, bh: 12, tKey: "guide_w1_t", dKey: "guide_w1_d" },
        { n: 2, x: 58, y: 34, bx: 21.5, by: 29, bw: 76.5, bh: 10.5, tKey: "guide_w2_t", dKey: "guide_w2_d" },
        { n: 3, x: 58, y: 54, bx: 21.5, by: 41.5, bw: 76.5, bh: 27, tKey: "guide_w3_t", dKey: "guide_w3_d" },
        { n: 4, x: 86, y: 23.5, bx: 73, by: 20, bw: 25, bh: 7, tKey: "guide_w4_t", dKey: "guide_w4_d" }
      ]
    },
    {
      id: "settings",
      titleKey: "guide_ch_settings",
      img: "/guide/settings.png",
      jumpAction: "settings",
      jumpKey: "guide_jump_settings",
      pins: [
        { n: 1, x: 50, y: 32, bx: 21, by: 25.5, bw: 58, bh: 12, tKey: "guide_s1_t", dKey: "guide_s1_d" },
        { n: 2, x: 50, y: 55, bx: 21, by: 38.5, bw: 58, bh: 35, tKey: "guide_s2_t", dKey: "guide_s2_d" },
        { n: 3, x: 42, y: 21.5, bx: 21, by: 18, bw: 58, bh: 7, tKey: "guide_s3_t", dKey: "guide_s3_d" },
        { n: 4, x: 77, y: 83, bx: 72, by: 76, bw: 8.5, bh: 10.5, tKey: "guide_s4_t", dKey: "guide_s4_d" }
      ]
    }
  ];

  const Guide = {
    chapterIdx: 0,
    pinIdx: 0,

    render(root, app) {
      if (!root) return;
      const ch = CHAPTERS[this.chapterIdx] || CHAPTERS[0];
      const activePin = ch.pins[this.pinIdx] || ch.pins[0];
      const isRtl = document.documentElement.dir === "rtl";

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
          <div class="guide-shot-wrap">
            <img src="${ch.img}" alt="${app.esc(app.t(ch.titleKey))}" draggable="false"/>
            ${ch.pins.map((p, i) => {
              const bx = isRtl ? 100 - p.bx - p.bw : p.bx;
              const px = isRtl ? 100 - p.x : p.x;
              return `<div class="guide-box ${i === this.pinIdx ? "active" : ""}" style="left:${bx}%;top:${p.by}%;width:${p.bw}%;height:${p.bh}%"></div>
                <button class="guide-pin ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}" type="button" style="left:${px}%;top:${p.y}%" aria-label="${app.esc(app.t(p.tKey))}">${p.n}</button>`;
            }).join("")}
          </div>

          <div class="guide-steps">
            ${ch.pins.map((p, i) => `<div class="guide-step-card ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}">
              <div class="guide-card-num">${p.n}</div>
              <div>
                <h4>${app.esc(app.t(p.tKey))}</h4>
                <p>${app.esc(app.t(p.dKey))}</p>
              </div>
            </div>`).join("")}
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
          this.render(root, app);
        };
      });
      root.querySelectorAll("[data-gpin]").forEach((el) => {
        el.onclick = () => {
          this.pinIdx = Number(el.dataset.gpin);
          this.render(root, app);
        };
      });
      const prev = document.getElementById("btnGuidePrev");
      if (prev) prev.onclick = () => {
        this.pinIdx = (this.pinIdx - 1 + ch.pins.length) % ch.pins.length;
        this.render(root, app);
      };
      const next = document.getElementById("btnGuideNext");
      if (next) next.onclick = () => {
        this.pinIdx = (this.pinIdx + 1) % ch.pins.length;
        this.render(root, app);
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
      if (root) this.render(root, app);
    }
  };

  window.STORM_GUIDE = Guide;
})();
