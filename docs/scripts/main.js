// Core shell behavior: sticky nav, live status clock, mobile drawer with focus trap,
// fine-pointer phosphor crosshair trail, scroll reveals, counters, parallax, and accordions.
(() => {
  const prefersReduced = window.matchMedia("(prefers-reduced-motion: reduce)");

  // 1. Sticky header
  const nav = document.querySelector(".nav");
  if (nav) {
    const syncNav = () => nav.classList.toggle("is-stuck", window.scrollY > 18);
    syncNav();
    window.addEventListener("scroll", syncNav, { passive: true });
  }

  // 2. Live status clock
  const clockEl = document.querySelector("[data-clock]");
  if (clockEl) {
    const updateClock = () => {
      const now = new Date();
      const pad = (n) => String(n).padStart(2, "0");
      clockEl.textContent = `${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}`;
    };
    updateClock();
    setInterval(updateClock, 1000);
  }

  // 3. Mobile menu drawer with Escape, outside click, and focus restoration
  const burger = document.querySelector(".burger");
  const menu = document.querySelector("#menu");
  if (burger && menu) {
    const getFocusable = () =>
      Array.from(menu.querySelectorAll('a[href], button:not([disabled])'));

    const setMenuOpen = (open) => {
      burger.setAttribute("aria-expanded", String(open));
      burger.textContent = open ? "close" : "menu";
      if (open) {
        menu.hidden = false;
        requestAnimationFrame(() => menu.classList.add("is-open"));
        const first = getFocusable()[0];
        if (first) first.focus();
      } else {
        menu.classList.remove("is-open");
        menu.hidden = true;
        burger.focus();
      }
    };

    burger.addEventListener("click", () => {
      const isOpen = burger.getAttribute("aria-expanded") === "true";
      setMenuOpen(!isOpen);
    });

    menu.addEventListener("click", (e) => {
      if (e.target.closest("a[href]") || e.target === menu) {
        setMenuOpen(false);
      }
    });

    document.addEventListener("keydown", (e) => {
      const isOpen = burger.getAttribute("aria-expanded") === "true";
      if (!isOpen) return;
      if (e.key === "Escape") {
        e.preventDefault();
        setMenuOpen(false);
        return;
      }
      if (e.key === "Tab") {
        const items = getFocusable();
        if (!items.length) return;
        const first = items[0];
        const last = items[items.length - 1];
        if (e.shiftKey && document.activeElement === first) {
          e.preventDefault();
          last.focus();
        } else if (!e.shiftKey && document.activeElement === last) {
          e.preventDefault();
          first.focus();
        }
      }
    });
  }

  // 4. Desktop fine-pointer phosphor crosshair trail (pauses when idle)
  const crosshairs = Array.from(document.querySelectorAll(".xh"));
  const canCrosshair =
    crosshairs.length > 0 &&
    !prefersReduced.matches &&
    window.matchMedia("(hover: hover) and (pointer: fine)").matches;

  if (canCrosshair) {
    let mx = -100;
    let my = -100;
    let rafId = null;
    const pts = crosshairs.map(() => ({ x: -100, y: -100 }));

    const tick = () => {
      let moving = false;
      pts.forEach((pt, idx) => {
        const targetX = idx === 0 ? mx : pts[idx - 1].x;
        const targetY = idx === 0 ? my : pts[idx - 1].y;
        const speed = idx === 0 ? 0.55 : 0.34;
        const dx = targetX - pt.x;
        const dy = targetY - pt.y;
        pt.x += dx * speed;
        pt.y += dy * speed;
        if (Math.abs(dx) > 0.25 || Math.abs(dy) > 0.25) moving = true;
        crosshairs[idx].style.transform = `translate3d(${pt.x - 12}px, ${pt.y - 12}px, 0)`;
      });
      rafId = moving && !document.hidden ? requestAnimationFrame(tick) : null;
    };

    window.addEventListener(
      "pointermove",
      (e) => {
        mx = e.clientX;
        my = e.clientY;
        document.body.classList.add("has-xh");
        if (rafId === null) rafId = requestAnimationFrame(tick);
      },
      { passive: true }
    );

    document.addEventListener("pointerleave", () => {
      document.body.classList.remove("has-xh");
    });
  }

  // 5. Reveal-once observer + count-up stats
  const animateCounter = (el) => {
    const raw = el.getAttribute("data-count") || "";
    const num = parseFloat(raw);
    const suffix = el.getAttribute("data-suffix") || "";
    if (Number.isNaN(num)) return;
    if (prefersReduced.matches) {
      el.textContent = `${raw}${suffix}`;
      return;
    }
    const start = performance.now();
    const duration = 700;
    const step = (now) => {
      const t = Math.min((now - start) / duration, 1);
      const eased = 1 - Math.pow(1 - t, 3);
      const val = Math.round(num * eased);
      el.textContent = `${val}${suffix}`;
      if (t < 1) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  };

  const revealTargets = document.querySelectorAll("[data-reveal], .bars");
  if (prefersReduced.matches || !("IntersectionObserver" in window)) {
    revealTargets.forEach((el) => el.classList.add("is-in"));
  } else {
    const io = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (!entry.isIntersecting) return;
          entry.target.classList.add("is-in");
          entry.target.querySelectorAll("[data-count]").forEach(animateCounter);
          io.unobserve(entry.target);
        });
      },
      { threshold: 0.15 }
    );
    revealTargets.forEach((el) => io.observe(el));
  }

  // 6. Lightweight passive image parallax via CSS transform property
  const pxEls = Array.from(document.querySelectorAll("[data-px]"));
  if (pxEls.length > 0 && !prefersReduced.matches) {
    let pending = false;
    const syncParallax = () => {
      pending = false;
      const vh = window.innerHeight || 900;
      pxEls.forEach((el) => {
        const rect = el.getBoundingClientRect();
        if (rect.bottom < 0 || rect.top > vh) return;
        const speed = Number(el.getAttribute("data-px")) || 6;
        const norm = (rect.top + rect.height * 0.5 - vh * 0.5) / vh;
        el.style.setProperty("--px-scale", "1.08");
        el.style.setProperty("--px-y", `${(-norm * speed * 3).toFixed(1)}px`);
      });
    };
    window.addEventListener(
      "scroll",
      () => {
        if (!pending) {
          pending = true;
          requestAnimationFrame(syncParallax);
        }
      },
      { passive: true }
    );
  }

  // 7. Accordion toggles (05 / man)
  document.querySelectorAll("[data-acc]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const panelId = btn.getAttribute("aria-controls");
      const panel = panelId ? document.getElementById(panelId) : null;
      if (!panel) return;
      const next = btn.getAttribute("aria-expanded") !== "true";
      btn.setAttribute("aria-expanded", String(next));
      panel.hidden = !next;
      const pm = btn.querySelector(".acc__pm");
      if (pm) pm.textContent = next ? "−" : "+";
    });
  });
})();
