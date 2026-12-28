const shot = document.getElementById("shot");
const buttons = document.querySelectorAll("button[data-look]");

function show(look) {
  document.documentElement.dataset.look = look;
  shot.src = look === "ink" ? "img/night.png" : "img/day.png";
  for (const button of buttons) button.setAttribute("aria-pressed", button.dataset.look === look);
}

for (const button of buttons) button.addEventListener("click", () => show(button.dataset.look));

if (matchMedia("(prefers-color-scheme: dark)").matches) show("ink");
