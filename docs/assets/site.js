// Word starts and line ends from the app's bundled assets/demo_track.json.
const demoLines = [
  {
    end: 4800,
    words: [["Neon", 500], ["lights", 1100], ["across", 1900], ["the", 2700], ["city", 3100], ["sky", 3900]],
  },
  {
    end: 9800,
    words: [["Every", 5200], ["star", 5900], ["is", 6700], ["beating", 7200], ["right", 8200], ["on", 8900], ["time", 9300]],
  },
  {
    end: 15200,
    words: [["Wait", 10200], ["another", 10900], ["minute", 12000], ["by", 13100], ["the", 13700], ["rain", 14200]],
  },
  {
    end: 19500,
    words: [["Music", 15600], ["carries", 16500], ["us", 17500], ["home", 18100], ["tonight", 18800]],
  },
];

const hero = document.querySelector(".hero");
const lyric = document.querySelector("#lyric");
const play = document.querySelector("#play");
const seek = document.querySelector("#seek");
const elapsed = document.querySelector("#elapsed");
const duration = Number(seek.max);
let position = 0;
let startTime = 0;
let frame = null;
let lineShown;
let activeWord;
let displayedSeconds;

function renderLyric() {
  const line = demoLines.findLast(({ words }) => words[0][1] <= position) ?? demoLines[0];
  if (line !== lineShown) {
    const words = line.words.flatMap(([text], index) => {
      const word = document.createElement("span");
      word.textContent = text;
      return index === 0 ? [word] : [" ", word];
    });
    lyric.replaceChildren(...words);
    lyric.dataset.timed = "";
    lineShown = line;
    activeWord = undefined;
  }

  const index = position === 0 ? 0 : position < line.end
    ? line.words.findLastIndex(([, start]) => start <= position)
    : -1;
  const word = lyric.children[index];
  if (word === activeWord) return;

  activeWord?.classList.remove("is-active");
  word?.classList.add("is-active");
  activeWord = word;
  if (word && frame !== null) hero.dispatchEvent(new Event("lyriccue"));
}

function renderPosition() {
  seek.value = position;
  const seconds = Math.floor(position / 1000);
  if (seconds !== displayedSeconds) {
    elapsed.textContent = `0:${String(seconds).padStart(2, "0")}`;
    seek.setAttribute("aria-valuetext", `${seconds} seconds of ${duration / 1000}`);
    displayedSeconds = seconds;
  }
  renderLyric();
}

function pause() {
  window.cancelAnimationFrame(frame);
  frame = null;
  hero.removeAttribute("data-playing");
  play.setAttribute("aria-label", position === duration ? "Replay lyric demo" : "Play lyric demo");
}

function tick(timestamp) {
  position = Math.max(0, Math.min(timestamp - startTime, duration));
  renderPosition();
  if (position < duration) {
    frame = window.requestAnimationFrame(tick);
  } else {
    pause();
  }
}

play.addEventListener("click", () => {
  if (frame !== null) {
    pause();
    return;
  }

  if (position === duration) position = 0;
  startTime = performance.now() - position;
  hero.dataset.playing = "";
  play.setAttribute("aria-label", "Pause lyric demo");
  frame = window.requestAnimationFrame(tick);
});

seek.addEventListener("input", () => {
  position = seek.valueAsNumber;
  startTime = performance.now() - position;
  renderPosition();
  if (position === duration || frame === null) pause();
});

renderPosition();
document.querySelector("#transport").hidden = false;

const gallery = document.querySelector(".style-list");
const image = document.querySelector("#style-image");
const styleName = document.querySelector("#style-name");
const caption = document.querySelector("#style-caption");

gallery.addEventListener("click", (event) => {
  const link = event.target.closest("a[data-style]");
  if (!link || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;

  event.preventDefault();
  if (link.hasAttribute("aria-current")) return;
  gallery.querySelector("[aria-current]").removeAttribute("aria-current");
  link.setAttribute("aria-current", "true");
  image.src = link.href;
  image.alt = link.dataset.alt;
  styleName.textContent = link.firstElementChild.textContent;
  caption.textContent = link.dataset.caption;
});
