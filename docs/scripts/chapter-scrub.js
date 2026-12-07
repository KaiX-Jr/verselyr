// Scroll-scrubbed pinned architecture stage (#build).
// Redraws procedural CRT wireframe audio/shader stage strictly in response to scroll progress.
(() => {
  const chapter = document.querySelector(".chapter#build");
  const canvas = document.querySelector(".chapter__canvas");
  if (!chapter || !canvas) return;

  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  const progEl = chapter.querySelector(".chapter__prog > i");
  const pctEl = chapter.querySelector("[data-chapter-pct]");
  const stepEl = chapter.querySelector("[data-chapter-step]");
  const beats = Array.from(chapter.querySelectorAll(".beat"));
  const railItems = Array.from(chapter.querySelectorAll(".chapter__rail li"));

  let cw = 0;
  let ch = 0;

  const resize = () => {
    const dpr = Math.min(window.devicePixelRatio || 1, 1.75);
    const rect = canvas.getBoundingClientRect();
    cw = Math.max(rect.width, 320);
    ch = Math.max(rect.height, 420);
    canvas.width = Math.round(cw * dpr);
    canvas.height = Math.round(ch * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  };

  const drawScene = (p) => {
    if (reduced.matches) return;
    ctx.clearRect(0, 0, cw, ch);

    const horizonY = ch * (0.58 - p * 0.06);
    const vanishX = cw * (cw > 900 ? 0.65 : 0.5);

    // 1. Wireframe CRT horizon perspective grid
    ctx.strokeStyle = "rgba(51, 255, 102, 0.22)";
    ctx.lineWidth = 1;
    for (let i = -8; i <= 8; i++) {
      ctx.beginPath();
      ctx.moveTo(vanishX + i * 24, horizonY);
      ctx.lineTo(vanishX + i * 190, ch);
      ctx.stroke();
    }
    for (let r = 0; r < 7; r++) {
      const t = Math.pow((r + ((p * 6) % 1)) / 7, 1.8);
      const y = horizonY + t * (ch - horizonY);
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(cw, y);
      ctx.stroke();
    }

    // 2. Wireframe skyline / equalizer monoliths rising with p
    const buildRatio = Math.min(p / 0.45, 1);
    const cols = 13;
    const baseW = Math.min(cw * 0.64, 760);
    const startX = vanishX - baseW * 0.5;
    for (let i = 0; i < cols; i++) {
      const hFrac = 0.25 + 0.55 * Math.abs(Math.sin(i * 1.45 + p * 6.2));
      const bh = ch * 0.26 * hFrac * buildRatio;
      const bw = baseW / (cols * 1.35);
      const bx = startX + i * (baseW / cols);
      const by = horizonY - bh;
      ctx.strokeStyle = i % 4 === 2 ? "rgba(255, 176, 0, 0.72)" : "rgba(51, 255, 102, 0.58)";
      ctx.lineWidth = 1.2;
      ctx.strokeRect(bx, by, bw, bh);
    }

    // 3. Orbital wireframe globe + lyric timing nodes (phases 2..4)
    const sphereT = Math.max(0, Math.min((p - 0.35) / 0.45, 1));
    if (sphereT > 0) {
      const rad = Math.min(cw, ch) * 0.24 * sphereT;
      const cy = ch * 0.36;
      ctx.strokeStyle = "rgba(51, 255, 102, 0.42)";
      [1, 0.65, 0.32].forEach((rx) => {
        ctx.beginPath();
        ctx.ellipse(vanishX, cy, rad * rx, rad, p * Math.PI, 0, Math.PI * 2);
        ctx.stroke();
      });
      // Amber orbital ring
      ctx.strokeStyle = "rgba(255, 176, 0, 0.78)";
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.ellipse(vanishX, cy, rad * 1.42, rad * 0.32, -0.22 + p * 0.3, 0, Math.PI * 2);
      ctx.stroke();
    }

    // 4. Launch telemetry core (phase 4)
    const launchT = Math.max(0, (p - 0.75) / 0.25);
    if (launchT > 0) {
      const py = horizonY - launchT * ch * 0.38;
      ctx.strokeStyle = "#FFB000";
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(vanishX, horizonY);
      ctx.lineTo(vanishX, py);
      ctx.stroke();
      ctx.fillStyle = "#33FF66";
      ctx.fillRect(vanishX - 4, py - 4, 8, 8);
    }
  };

  let scrollPending = false;
  const update = () => {
    scrollPending = false;
    if (reduced.matches) return;
    const rect = chapter.getBoundingClientRect();
    const total = Math.max(rect.height - window.innerHeight, 1);
    const p = Math.min(Math.max(-rect.top / total, 0), 1);

    if (progEl) progEl.style.setProperty("--prog", p.toFixed(4));
    if (pctEl) pctEl.textContent = `${Math.round(p * 100)} %`;

    const activeIdx = p < 0.28 ? 0 : p < 0.56 ? 1 : p < 0.80 ? 2 : 3;
    if (stepEl) stepEl.textContent = `stage 0${activeIdx + 1}/04`;

    beats.forEach((b, i) => b.classList.toggle("is-on", i === activeIdx));
    railItems.forEach((li, i) => {
      li.classList.toggle("is-active", i === activeIdx);
      li.classList.toggle("is-past", i < activeIdx);
    });

    drawScene(p);
  };

  resize();
  update();

  window.addEventListener("resize", () => {
    resize();
    update();
  }, { passive: true });

  window.addEventListener(
    "scroll",
    () => {
      if (!scrollPending) {
        scrollPending = true;
        requestAnimationFrame(update);
      }
    },
    { passive: true }
  );
})();
