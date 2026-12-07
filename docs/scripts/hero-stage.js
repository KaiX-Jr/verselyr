// Interactive CRT Radar & Audio Spectrum Canvas for the Home Hero.
// Automatically pauses RAF when scrolled out of view or when tab is hidden.
(() => {
  const hero = document.querySelector(".hero");
  const canvas = document.querySelector(".hero__stage");
  if (!hero || !canvas) return;

  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  const brgEl = document.querySelector("[data-brg]");
  const lensEl = document.querySelector(".lens-ring");
  const blips = Array.from(document.querySelectorAll(".blip"));

  let width = 0;
  let height = 0;
  let visible = true;
  let rafId = null;
  let angle = 0;
  let lensX = 0.68;
  let lensY = 0.44;
  let targetLensX = 0.68;
  let targetLensY = 0.44;

  const blipAngles = blips.map((el) => Number(el.getAttribute("data-angle")) || 0);

  const resize = () => {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const rect = hero.getBoundingClientRect();
    width = Math.max(rect.width, 320);
    height = Math.max(rect.height, 480);
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  };

  resize();
  window.addEventListener("resize", resize, { passive: true });
  hero.classList.add("is-live");

  hero.addEventListener(
    "pointermove",
    (e) => {
      const rect = hero.getBoundingClientRect();
      targetLensX = Math.min(Math.max((e.clientX - rect.left) / Math.max(rect.width, 1), 0.15), 0.9);
      targetLensY = Math.min(Math.max((e.clientY - rect.top) / Math.max(rect.height, 1), 0.15), 0.85);
    },
    { passive: true }
  );

  const drawFrame = (ts) => {
    const cx = width > 760 ? width * 0.66 : width * 0.5;
    const cy = width > 760 ? height * 0.49 : height * 0.32;
    const rad = Math.min(width, height) * (width > 760 ? 0.36 : 0.34);

    ctx.clearRect(0, 0, width, height);

    // Subtle polar grid + concentric spectrum rings
    ctx.strokeStyle = "rgba(51, 255, 102, 0.22)";
    ctx.lineWidth = 1;
    [0.32, 0.58, 0.82, 1.0].forEach((r, idx) => {
      const pulse = reduced.matches ? 0 : Math.sin(ts * 0.002 + idx * 1.1) * 3.5;
      ctx.beginPath();
      ctx.arc(cx, cy, Math.max(rad * r + pulse, 12), 0, Math.PI * 2);
      ctx.stroke();
    });

    // Crosshairs
    ctx.strokeStyle = "rgba(51, 255, 102, 0.14)";
    ctx.beginPath();
    ctx.moveTo(cx - rad * 1.08, cy);
    ctx.lineTo(cx + rad * 1.08, cy);
    ctx.moveTo(cx, cy - rad * 1.08);
    ctx.lineTo(cx, cy + rad * 1.08);
    ctx.stroke();

    // Waveform spectrum ticks around outer circle
    const bars = 64;
    ctx.strokeStyle = "rgba(51, 255, 102, 0.45)";
    ctx.lineWidth = 1.6;
    for (let i = 0; i < bars; i++) {
      const a = (i / bars) * Math.PI * 2;
      const amp = reduced.matches
        ? 8
        : 6 + Math.abs(Math.sin(a * 4 + ts * 0.0032)) * 18 + Math.abs(Math.cos(a * 7 - ts * 0.002)) * 10;
      const r0 = rad * 0.84;
      const r1 = r0 + amp;
      ctx.beginPath();
      ctx.moveTo(cx + Math.cos(a) * r0, cy + Math.sin(a) * r0);
      ctx.lineTo(cx + Math.cos(a) * r1, cy + Math.sin(a) * r1);
      ctx.stroke();
    }

    // Sweep wedge (phosphor trail)
    const sweep = reduced.matches ? 0.55 : angle;
    const grad = ctx.createRadialGradient(cx, cy, 4, cx, cy, rad);
    grad.addColorStop(0, "rgba(51, 255, 102, 0.32)");
    grad.addColorStop(1, "rgba(51, 255, 102, 0.0)");
    ctx.fillStyle = grad;
    ctx.beginPath();
    ctx.moveTo(cx, cy);
    ctx.arc(cx, cy, rad, sweep - 0.55, sweep);
    ctx.closePath();
    ctx.fill();

    // Sharp leading sweep needle
    ctx.strokeStyle = "rgba(51, 255, 102, 0.88)";
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(cx, cy);
    ctx.lineTo(cx + Math.cos(sweep) * rad, cy + Math.sin(sweep) * rad);
    ctx.stroke();

    // Center amber focus core
    ctx.fillStyle = "#FFB000";
    ctx.beginPath();
    ctx.arc(cx, cy, 3.5, 0, Math.PI * 2);
    ctx.fill();

    // Update blip illumination & bearing HUD
    const deg = (((sweep * 180) / Math.PI + 90) % 360 + 360) % 360;
    if (brgEl) {
      brgEl.textContent = `BRG ${String(Math.round(deg)).padStart(3, "0")}° · 60 FPS`;
    }
    blips.forEach((el, idx) => {
      const delta = Math.abs((((deg - blipAngles[idx] + 540) % 360) - 180));
      const lit = Math.max(0, 1 - delta / 75);
      el.style.setProperty("--lit", lit.toFixed(2));
    });

    if (lensEl && !reduced.matches) {
      lensX += (targetLensX - lensX) * 0.08;
      lensY += (targetLensY - lensY) * 0.08;
      hero.style.setProperty("--lens-x", `${(lensX * 100).toFixed(2)}%`);
      hero.style.setProperty("--lens-y", `${(lensY * 100).toFixed(2)}%`);
    }
  };

  let last = performance.now();
  const loop = (now) => {
    const dt = Math.min((now - last) / 1000, 0.1);
    last = now;
    angle = (angle + dt * 1.15) % (Math.PI * 2);
    drawFrame(now);
    if (visible && !document.hidden && !reduced.matches) {
      rafId = requestAnimationFrame(loop);
    } else {
      rafId = null;
    }
  };

  const start = () => {
    if (reduced.matches) {
      drawFrame(0);
      return;
    }
    if (rafId === null && visible && !document.hidden) {
      last = performance.now();
      rafId = requestAnimationFrame(loop);
    }
  };

  if ("IntersectionObserver" in window) {
    new IntersectionObserver(
      (entries) => {
        visible = entries[0].isIntersecting;
        if (visible) start();
      },
      { threshold: 0.02 }
    ).observe(hero);
  }

  document.addEventListener("visibilitychange", () => {
    if (!document.hidden && visible) start();
  });

  start();
})();
