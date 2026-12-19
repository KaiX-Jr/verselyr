// Interactive controls across Home (#engine silent player & #showcase style filter),
// Styles Explorer (styles.html), and Install Terminal Wizard (install.html).
(() => {
  const data = window.VERSELYR_DATA;
  if (!data) return;

  // --- A. Home 02 / engine: Interactive silent Midnight Signals preview deck ---
  const lyricEl = document.querySelector("#demo-lyric");
  const playBtn = document.querySelector("#demo-play");
  const seekEl = document.querySelector("#demo-seek");
  const elapsedEl = document.querySelector("#demo-elapsed");

  if (lyricEl && playBtn && seekEl && elapsedEl) {
    const duration = Number(seekEl.max) || 20000;
    let pos = 0;
    let startT = 0;
    let raf = null;
    let shownLine = null;
    let activeSpan = null;

    const renderDemo = () => {
      seekEl.value = String(pos);
      const sec = Math.floor(pos / 1000);
      elapsedEl.textContent = `0:${String(sec).padStart(2, "0")}`;

      const line = data.demoLines.findLast((l) => l.words[0][1] <= pos) || data.demoLines[0];
      if (line !== shownLine) {
        lyricEl.replaceChildren();
        line.words.forEach(([txt], idx) => {
          if (idx > 0) lyricEl.appendChild(document.createTextNode(" "));
          const s = document.createElement("span");
          s.textContent = txt;
          lyricEl.appendChild(s);
        });
        shownLine = line;
        activeSpan = null;
      }

      const wIdx =
        pos === 0
          ? 0
          : pos < line.end
          ? line.words.findLastIndex(([, startMs]) => startMs <= pos)
          : -1;
      const span = wIdx >= 0 ? lyricEl.children[wIdx] : null;
      if (span !== activeSpan) {
        if (activeSpan) activeSpan.classList.remove("is-active");
        if (span) span.classList.add("is-active");
        activeSpan = span;
      }
    };

    const pause = () => {
      if (raf !== null) cancelAnimationFrame(raf);
      raf = null;
      playBtn.setAttribute("aria-pressed", "false");
      playBtn.textContent = pos >= duration ? "replay" : "play demo";
    };

    const tick = (now) => {
      pos = Math.min(Math.max(now - startT, 0), duration);
      renderDemo();
      if (pos < duration) {
        raf = requestAnimationFrame(tick);
      } else {
        pause();
      }
    };

    playBtn.addEventListener("click", () => {
      if (raf !== null) {
        pause();
        return;
      }
      if (pos >= duration) pos = 0;
      startT = performance.now() - pos;
      playBtn.setAttribute("aria-pressed", "true");
      playBtn.textContent = "pause";
      raf = requestAnimationFrame(tick);
    });

    seekEl.addEventListener("input", () => {
      pos = Number(seekEl.value);
      startT = performance.now() - pos;
      renderDemo();
    });

    renderDemo();
  }

  // --- B. Home 04 / showcase: Live filter buttons + style preview switcher ---
  const showcaseList = document.querySelector("#showcase-list");
  const showcaseImg = document.querySelector("#showcase-img");
  const showcaseName = document.querySelector("#showcase-name");
  const showcaseFamily = document.querySelector("#showcase-family");
  const filterBtns = Array.from(document.querySelectorAll("[data-filter]"));

  if (showcaseList && showcaseImg && filterBtns.length > 0) {
    const featuredIds = new Set([
      "DepthFocus",
      "PosterLockup",
      "SplitBoard",
      "WaveBaseline",
      "EchoTrail",
      "AudioStagger",
      "PianoRoll",
      "OrbitalRing",
      "NativeDesign",
      "NotificationStack",
    ]);
    let activeFamily = "all";
    let selectedId = "SplitBoard";

    const selectStyle = (item) => {
      selectedId = item.id;
      showcaseImg.src = item.img;
      showcaseImg.alt = `${item.name} lyric style rendered inside Verselyr`;
      if (showcaseName) showcaseName.textContent = item.name;
      if (showcaseFamily) showcaseFamily.textContent = `${item.label} · ${item.id}`;
      showcaseList.querySelectorAll(".mentor-list__row").forEach((r) => {
        r.classList.toggle("is-selected", r.getAttribute("data-id") === selectedId);
      });
    };

    const renderList = () => {
      const items = data.styles.filter((s) => {
        if (!featuredIds.has(s.id)) return false;
        return activeFamily === "all" || s.family === activeFamily;
      });
      showcaseList.replaceChildren();
      items.forEach((item) => {
        const li = document.createElement("li");
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "mentor-list__row";
        btn.setAttribute("data-id", item.id);
        if (item.id === selectedId) btn.classList.add("is-selected");

        const n = document.createElement("span");
        n.className = "mentor-list__name";
        n.textContent = item.name;
        const r = document.createElement("span");
        r.className = "mentor-list__role";
        r.textContent = item.label;
        const t = document.createElement("span");
        t.className = "mentor-list__tag";
        t.textContent = "[ preview ]";
        const d = document.createElement("span");
        d.className = "mentor-list__desc";
        d.textContent = item.desc;

        btn.append(n, r, t, d);
        btn.addEventListener("click", () => selectStyle(item));
        li.appendChild(btn);
        showcaseList.appendChild(li);
      });

      if (items.length > 0 && !items.some((s) => s.id === selectedId)) {
        selectStyle(items[0]);
      }
    };

    filterBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        activeFamily = btn.getAttribute("data-filter") || "all";
        filterBtns.forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
        renderList();
      });
    });

    renderList();
  }

  // --- C. styles.html: Interactive 26-Style Explorer + CLI/JSON Config Generator ---
  const styleGrid = document.querySelector("#all-styles-grid");
  const detailImg = document.querySelector("#detail-img");
  const detailName = document.querySelector("#detail-name");
  const detailFamily = document.querySelector("#detail-family");
  const detailDesc = document.querySelector("#detail-desc");
  const tabBtns = Array.from(document.querySelectorAll("[data-style-tab]"));
  const cfgOut = document.querySelector("#cfg-quote");
  const copyCfgBtn = document.querySelector("#copy-cfg");

  if (styleGrid && detailImg) {
    let tab = "all";
    let curStyle = data.styles[0];
    let curShader = data.shaders[0].id;
    let curFont = "SfPro";
    let curCycle = true;

    const updateConfigPreview = () => {
      if (!cfgOut) return;
      const snippet = {
        style: curStyle.id,
        intra_song_switch: curCycle,
        font: curFont,
        background: curShader,
        edge_aura: true,
        radial_streaks: true,
        word_bloom: true,
      };
      cfgOut.textContent =
        `# ~/.config/verselyr/settings.json\n` + JSON.stringify(snippet, null, 2);
    };

    const setSelectedStyle = (item) => {
      curStyle = item;
      detailImg.src = item.img;
      detailImg.alt = `${item.name} screenshot`;
      if (detailName) detailName.textContent = item.name;
      if (detailFamily) detailFamily.textContent = `${item.label} · ${item.id}`;
      if (detailDesc) detailDesc.textContent = item.desc;
      styleGrid.querySelectorAll(".style-cell").forEach((c) => {
        c.setAttribute("aria-pressed", String(c.getAttribute("data-id") === item.id));
      });
      updateConfigPreview();
    };

    const renderGrid = () => {
      const list = data.styles.filter((s) => tab === "all" || s.family === tab);
      styleGrid.replaceChildren();
      list.forEach((item, idx) => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "style-cell";
        btn.setAttribute("data-id", item.id);
        btn.setAttribute("aria-pressed", String(item.id === curStyle.id));

        const num = document.createElement("span");
        num.className = "style-cell__idx";
        num.textContent = String(idx + 1).padStart(2, "0");

        const name = document.createElement("span");
        name.className = "style-cell__name";
        name.textContent = item.name;

        btn.append(num, name);
        btn.addEventListener("click", () => setSelectedStyle(item));
        styleGrid.appendChild(btn);
      });
      if (list.length > 0 && !list.some((s) => s.id === curStyle.id)) {
        setSelectedStyle(list[0]);
      }
    };

    tabBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        tab = btn.getAttribute("data-style-tab") || "all";
        tabBtns.forEach((b) => b.setAttribute("aria-selected", String(b === btn)));
        renderGrid();
      });
    });

    document.querySelectorAll("[data-shader-opt]").forEach((btn) => {
      btn.addEventListener("click", () => {
        curShader = btn.getAttribute("data-shader-opt") || "AlbumAura";
        document.querySelectorAll("[data-shader-opt]").forEach((b) =>
          b.setAttribute("aria-pressed", String(b === btn))
        );
        updateConfigPreview();
      });
    });

    document.querySelectorAll("[data-font-opt]").forEach((btn) => {
      btn.addEventListener("click", () => {
        curFont = btn.getAttribute("data-font-opt") || "SfPro";
        document.querySelectorAll("[data-font-opt]").forEach((b) =>
          b.setAttribute("aria-pressed", String(b === btn))
        );
        updateConfigPreview();
      });
    });

    document.querySelectorAll("[data-cycle-opt]").forEach((btn) => {
      btn.addEventListener("click", () => {
        curCycle = btn.getAttribute("data-cycle-opt") === "true";
        document.querySelectorAll("[data-cycle-opt]").forEach((b) =>
          b.setAttribute("aria-pressed", String(b === btn))
        );
        updateConfigPreview();
      });
    });

    if (copyCfgBtn && cfgOut) {
      copyCfgBtn.addEventListener("click", async () => {
        try {
          await navigator.clipboard.writeText(cfgOut.textContent || "");
          copyCfgBtn.textContent = "copied to clipboard ✓";
          setTimeout(() => {
            copyCfgBtn.textContent = "copy settings snippet";
          }, 1800);
        } catch {
          copyCfgBtn.textContent = "select & copy above";
        }
      });
    }

    renderGrid();
    updateConfigPreview();
  }

  // --- D. install.html: 4-Step Interactive Install & Verification Wizard ---
  const wizard = document.querySelector("#install-wizard");
  if (wizard) {
    const panels = Array.from(wizard.querySelectorAll("[data-step-panel]"));
    const rail = Array.from(document.querySelectorAll("[data-step-rail]"));
    const liveStatus = document.querySelector("#wizard-status");
    const backBtn = wizard.querySelector("[data-wiz-back]");
    const nextBtn = wizard.querySelector("[data-wiz-next]");
    const form = wizard.querySelector("form");
    const outputBox = document.querySelector("#wizard-complete");
    const outCmd = document.querySelector("#wizard-cmd");
    const copyCmdBtn = document.querySelector("#wizard-copy");
    const runWrap = document.querySelector("#wizard-run-wrap");
    const outRunCmd = document.querySelector("#wizard-run-cmd");
    const copyRunBtn = document.querySelector("#wizard-copy-run");
    const directLink = document.querySelector("#wizard-direct");
    let step = 0;

    const pkgSelect = wizard.querySelector("#wiz-pkg");
    const playerInput = wizard.querySelector("#wiz-player");
    const emailCheckInput = wizard.querySelector("#wiz-lrc-dir");

    const params = new URLSearchParams(window.location.search);
    const reqPkg = params.get("pkg");
    if (reqPkg && pkgSelect && data.packages[reqPkg]) {
      pkgSelect.value = reqPkg;
    }

    const validateStep = (idx) => {
      let valid = true;
      let firstInvalid = null;

      if (idx === 1 && playerInput) {
        const err = wizard.querySelector("#err-player");
        const val = playerInput.value.trim();
        if (val.length < 2) {
          playerInput.setAttribute("aria-invalid", "true");
          if (err) err.textContent = "Enter your player name (e.g. Spotify, Apple Music, Edge, VLC).";
          valid = false;
          firstInvalid = firstInvalid || playerInput;
        } else {
          playerInput.removeAttribute("aria-invalid");
          if (err) err.textContent = "";
        }
      }

      if (idx === 2 && emailCheckInput) {
        const err = wizard.querySelector("#err-lrc-dir");
        const val = emailCheckInput.value.trim();
        const isWinAbs = /^[A-Za-z]:[\\/]/.test(val);
        if (val.length > 0 && !val.startsWith("/") && !val.startsWith("~") && !isWinAbs) {
          emailCheckInput.setAttribute("aria-invalid", "true");
          if (err) err.textContent = "Cache/LRC path must start with ~/, /, or a Windows drive path like C:\\ (or leave blank).";
          valid = false;
          firstInvalid = firstInvalid || emailCheckInput;
        } else {
          emailCheckInput.removeAttribute("aria-invalid");
          if (err) err.textContent = "";
        }
      }

      if (firstInvalid) firstInvalid.focus();
      return valid;
    };

    const syncWizard = () => {
      panels.forEach((p, i) => {
        p.hidden = i !== step;
      });
      rail.forEach((r, i) => {
        r.classList.toggle("is-active", i === step);
        r.classList.toggle("is-done", i < step);
      });
      if (backBtn) backBtn.disabled = step === 0;
      if (nextBtn) {
        nextBtn.textContent = step === panels.length - 1 ? "generate verified script █" : "next step →";
      }
      if (liveStatus) {
        liveStatus.textContent = `Step ${step + 1} of ${panels.length}`;
      }
    };

    if (playerInput) {
      playerInput.addEventListener("blur", () => validateStep(1));
    }
    if (emailCheckInput) {
      emailCheckInput.addEventListener("blur", () => validateStep(2));
    }

    if (backBtn) {
      backBtn.addEventListener("click", () => {
        if (step > 0) {
          step -= 1;
          syncWizard();
        }
      });
    }

    if (nextBtn && form) {
      form.addEventListener("submit", (e) => {
        e.preventDefault();
        if (!validateStep(step)) return;
        if (step < panels.length - 1) {
          step += 1;
          syncWizard();
          return;
        }
        const pkgKey = pkgSelect ? pkgSelect.value : "appimage";
        const pkg = data.packages[pkgKey] || data.packages.appimage;
        const player = playerInput ? playerInput.value.trim() : "spotify";
        const audio = (wizard.querySelector("#wiz-audio") || {}).value || "pipewire";
        const isWindows = pkgKey === "windows";
        const isAppImage = pkgKey === "appimage";
        const verifyLine =
          pkgKey === "arch" || isWindows
            ? pkg.cmd
            : `curl -fLO ${data.downloadBase}/${pkg.file} && \\\ncurl -fLO ${data.downloadBase}/SHA256SUMS.txt && \\\ngrep -F '${pkg.file}' SHA256SUMS.txt | sha256sum -c -`;

        const runCmd =
          isAppImage || isWindows
            ? verifyLine
            : pkgKey === "arch"
            ? `${verifyLine} && verselyr`
            : `${verifyLine} && \\\n${pkg.cmd.split("&& ").slice(-1)[0]}`;

        if (outCmd) {
          outCmd.textContent =
            `# Target: ${pkg.title} · Player: ${player} · Monitor: ${audio}\n` + runCmd;
        }
        const runNote = document.querySelector("#wizard-run-note");
        if (runWrap && outRunCmd && copyRunBtn) {
          const splitSteps = isAppImage || isWindows;
          runWrap.hidden = !splitSteps;
          copyRunBtn.hidden = !splitSteps;
          if (isAppImage) {
            if (runNote) {
              runNote.textContent = "Once SHA-256 prints OK, mark executable & launch:";
            }
            outRunCmd.textContent = `chmod +x ${pkg.file} && ./${pkg.file}`;
          } else if (isWindows) {
            if (runNote) {
              runNote.textContent = "Once the SHA-256 hash matches, extract & launch:";
            }
            const dirName = pkg.file.replace(/\.zip$/i, "");
            outRunCmd.textContent = `Expand-Archive .\\${pkg.file} -DestinationPath .\\verselyr\n.\\verselyr\\${dirName}\\verselyr.exe`;
          }
        }
        if (directLink) {
          directLink.href =
            pkgKey === "arch"
              ? `https://github.com/KaiX-Jr/verselyr/tree/main/${pkg.file}`
              : `${data.downloadBase}/${pkg.file}`;
          directLink.textContent =
            pkgKey === "arch" ? "View PKGBUILD ↗" : `Download ${pkg.file} ↗`;
        }
        if (copyCmdBtn) {
          const nextLabel = isAppImage || isWindows ? "copy verify command" : "copy install script";
          copyCmdBtn.textContent = nextLabel;
          copyCmdBtn.setAttribute("data-label", nextLabel);
        }
        if (copyRunBtn) {
          copyRunBtn.setAttribute("data-label", "copy launch command");
        }
        if (form) form.hidden = true;
        if (outputBox) outputBox.hidden = false;
        if (liveStatus) liveStatus.textContent = "Verified install script generated. EXIT 0.";
      });
    }

    const bindCopy = (btn, src, defaultLabel) => {
      if (!btn || !src) return;
      btn.addEventListener("click", async () => {
        const label = btn.getAttribute("data-label") || defaultLabel;
        try {
          await navigator.clipboard.writeText(src.textContent || "");
          btn.textContent = "copied ✓";
          setTimeout(() => {
            btn.textContent = btn.getAttribute("data-label") || label;
          }, 1800);
        } catch {
          btn.textContent = "select & copy block";
        }
      });
    };

    bindCopy(copyCmdBtn, outCmd, "copy install script");
    bindCopy(copyRunBtn, outRunCmd, "copy launch command");

    const resetBtn = document.querySelector("#wizard-reset");
    if (resetBtn && form && outputBox) {
      resetBtn.addEventListener("click", () => {
        outputBox.hidden = true;
        form.hidden = false;
        step = 0;
        syncWizard();
      });
    }

    syncWizard();
  }
})();
