# Verselyr Launch Film — SPEC

GOAL:    Viewer installs Verselyr AppImage; sees word-by-word sync is real and beautiful
OUTPUT:  HyperFrames, 1920×1080, 30fps
TIME:    35s × 30 = 1050 frames; no audio
LOOK:    Ground #090a0d; ink #f5f6f8; accent #FB6E90 (rose-pink — one highlighted word or payoff only);
         secondary amber #E88B5A; Inter Display 700 for titles; Inter 400 for sub;
         title size 76px (7% frame height); sub 28px min;
         shadow: 0 24px 64px rgba(0,0,0,0.6); no grain; vignette 0
MOTION:  enter: power4.out; camera/flood: power2.inOut; exit: power3.in;
         spring damping 0.78 (premium); stagger: words 70ms apart;
         fast moves 0.35s; standard 0.5s; slow/camera 0.65s
SHOTS:
  [0–6s]   Intro: hero-dark.png fills frame; app window scales 0.9→1 as overlay text fades in
  [5.5–9s] Reveal: "Verselyr" title blurs in word-by-word over dark ground + hero screenshot
  [8.5–25s] Proof: 8-style montage, each screenshot cross-dissolves every 2s
  [24.5–30s] Payoff: Vinyl Spin fills frame, lyrics animate word-by-word in accent color
  [29.5–35s] End card: deep dark, logo, rose URL pill, Download CTA
BANNED:   dark void + floating particles, purple gradients, logo docked corner,
          three cards in a row, glow orbs, everything fading-sliding-up
QA:       t=0: hero-dark.png readable; t=6: "Verselyr" legible at 76px;
          t=25: lyrics readable; t=30: URL legible at any size

