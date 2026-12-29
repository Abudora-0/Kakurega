const $ = (id) => document.getElementById(id);
const nav = $("nav");
const curtain = $("curtain");
const hero = $("window");
const wipe = $("wipe");

function setLook(look) {
  document.documentElement.dataset.look = look;
  document.querySelector("[data-shot]").src = look === "ink" ? "img/night.png" : "img/day.png";
  $("theme").textContent = look === "ink" ? "Day" : "Night";
}

$("theme").addEventListener("click", () => setLook(document.documentElement.dataset.look === "ink" ? "paper" : "ink"));
if (matchMedia("(prefers-color-scheme: dark)").matches) setLook("ink");

function setCurtain(drawn) {
  hero.classList.toggle("drawn", drawn);
  curtain.setAttribute("aria-pressed", drawn);
  curtain.textContent = drawn ? "Open it" : "Draw the curtain";
}

const toggleCurtain = () => setCurtain(!hero.classList.contains("drawn"));

curtain.addEventListener("click", toggleCurtain);

addEventListener("keydown", (event) => {
  if (!event.altKey || event.code !== "KeyQ") return;
  event.preventDefault();
  toggleCurtain();
});

// drawn from here, not from the HTML, so the screenshot still shows without scripts
setCurtain(true);
new IntersectionObserver(
  ([entry], observer) => {
    if (!entry.isIntersecting) return;
    observer.disconnect();
    setTimeout(() => setCurtain(false), 500);
  },
  { threshold: 0.4 },
).observe(hero);

wipe.querySelector("input").addEventListener("input", (event) => {
  wipe.style.setProperty("--split", `${event.target.value}%`);
});

$("menu").addEventListener("click", () => {
  const open = nav.classList.toggle("open");
  $("menu").setAttribute("aria-expanded", open);
});

nav.addEventListener("click", (event) => {
  if (!event.target.closest("a")) return;
  nav.classList.remove("open");
  $("menu").setAttribute("aria-expanded", false);
});
