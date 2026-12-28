// Runs inside every frame of the window; only acts in the local server pages.
(() => {
  if (window.top === window || location.hostname !== "127.0.0.1") return;

  const css = __CSS__;
  const washi = { "rgb(241, 238, 230)": "paper", "rgb(28, 27, 25)": "ink" };
  let path;

  // A new library downloads its web pages on first start. Until then the reader
  // gets a splash that never finishes, or a "not found" page.
  const reloads = Number(sessionStorage.getItem("kakurega-reloads") ?? 0);
  setTimeout(() => {
    const text = document.body?.innerText ?? "";
    const stuck = location.pathname === "/" && /Server address|Endpoint GET/.test(text);
    if (!stuck) return sessionStorage.removeItem("kakurega-reloads");
    if (reloads < 20) {
      sessionStorage.setItem("kakurega-reloads", reloads + 1);
      location.reload();
    }
  }, 8000);

  setInterval(() => {
    if (!document.body) return;
    if (!document.getElementById("kakurega-style")) {
      const style = document.createElement("style");
      style.id = "kakurega-style";
      style.textContent = css;
      document.head.append(style);
    }

    const theme = washi[getComputedStyle(document.body).backgroundColor];
    if (theme) document.documentElement.dataset.washi = theme;
    else delete document.documentElement.dataset.washi;

    if (location.pathname !== path) {
      path = location.pathname;
      parent.postMessage({ kakurega: "path", path }, "*");
    }
  }, 300);
})();
