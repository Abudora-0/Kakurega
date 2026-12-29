/* Reading stats, moving series and backups. Shares app.js's helpers. */

const WEEK = 7 * 24 * 60 * 60 * 1000;
const plural = (count, word) => `${count} ${word}${count === 1 ? "" : "s"}`;

/* Stats */

function chart(weeks) {
  const top = Math.max(...weeks, 1);
  const day = new Intl.DateTimeFormat("en", { day: "numeric", month: "short" });
  const rows = weeks.map((count, i) => ({
    count,
    from: day.format(Date.now() - (weeks.length - i) * WEEK),
  }));
  // only the busiest week and this one are labelled, the rest answer to hover
  const busiest = weeks.indexOf(Math.max(...weeks));
  const columns = rows.map(({ count, from }, i) => {
    const bar = el("i");
    bar.style.height = `${(count / top) * 100}%`;
    const labelled = count && (i === busiest || i === rows.length - 1);
    return el(
      "li",
      { tabIndex: 0, ariaLabel: `${plural(count, "chapter")}, week from ${from}` },
      el("span", { className: "plot" }, el("b", { textContent: labelled ? count : "" }), bar),
      el("span", { className: "tip", textContent: `${plural(count, "chapter")} from ${from}` }),
    );
  });
  const table = el(
    "table",
    {},
    el("tr", {}, el("th", { textContent: "Week from" }), el("th", { textContent: "Chapters" })),
    ...rows.map(({ count, from }) => el("tr", {}, el("td", { textContent: from }), el("td", { textContent: count }))),
  );
  return [
    el("ol", { className: "chart" }, ...columns),
    el("p", { className: "axis muted" }, el("span", { textContent: rows[0].from }), el("span", { textContent: "This week" })),
    el("details", {}, el("summary", { textContent: "Show as a table" }), table),
  ];
}

function stalledList(stalled) {
  if (!stalled.length) return el("p", { className: "muted", textContent: "Nothing you started has been sitting for a month." });
  return el(
    "ul",
    { className: "list" },
    ...stalled.map((series) => {
      const about = `${plural(series.unread, "chapter")} unread, last read ${series.weeks} weeks ago`;
      const read = button("Open", () => {
        closePanels();
        showReader(`${status.readerUrl}/manga/${series.id}`);
      });
      return el("li", {}, el("div", {}, el("strong", { textContent: series.title }), el("p", { className: "muted", textContent: about })), read);
    }),
  );
}

async function showStats() {
  const body = $("stats-body");
  let stats;
  try {
    stats = await invoke("reading_stats");
  } catch (message) {
    body.replaceChildren(el("p", { className: "warning", textContent: message }));
    return;
  }
  const tile = (value, label) => el("div", {}, el("strong", { textContent: value }), el("span", { textContent: label }));
  body.replaceChildren(
    el("div", { className: "tiles" }, tile(stats.read, "chapters read"), tile(stats.series, "in library"), tile(stats.finished, "caught up")),
    el("h3", { textContent: "Chapters a week" }),
    ...chart(stats.weeks),
    el("h3", { textContent: "Left unfinished" }),
    stalledList(stats.stalled),
    el("p", { className: "muted", textContent: "Counts this profile's chapters that have a reading date." }),
  );
}

$("open-stats").addEventListener("click", () => {
  if (openPanel($("stats-panel"))) showStats();
});

/* Moving series */

function resetMove() {
  $("move-picker").hidden = true;
  $("move-choose").hidden = false;
  $("move-note").textContent = "";
}

$("move-choose").addEventListener("click", async () => {
  let series;
  try {
    series = await invoke("series_list");
  } catch (message) {
    $("move-note").textContent = message;
    return;
  }
  const choice = (props, text) => el("label", { className: "check" }, el("input", props), text);
  $("move-list").replaceChildren(
    ...series.map((s) => el("li", {}, choice({ type: "checkbox", name: "series", value: s.id }, s.title))),
  );
  $("move-targets").replaceChildren(
    ...status.profiles
      .filter((p) => p.id !== status.profile)
      .map((p, i) => choice({ type: "radio", name: "to", value: p.id, checked: i === 0 }, p.name)),
  );
  $("move-picker").hidden = false;
  $("move-choose").hidden = true;
});

$("move-form").addEventListener("submit", async (event) => {
  event.preventDefault();
  const data = new FormData(event.target);
  const ids = data.getAll("series").map(Number);
  const to = data.get("to");
  const submit = event.submitter;
  submit.disabled = true;
  try {
    await invoke("move_series", { ids, to });
    const name = status.profiles.find((p) => p.id === to).name;
    resetMove();
    $("move-note").textContent = `Moved ${ids.length} series. Open ${name} to see them.`;
  } catch (message) {
    $("move-note").textContent = message;
  }
  submit.disabled = false;
});

/* Backup */

$("backup-make").addEventListener("click", async () => {
  const started = await invoke("make_backup", { chapters: $("backup-chapters").checked });
  if (started) closePanels();
});

// restoring swaps the whole setup, so it takes two clicks
$("backup-restore").addEventListener("click", async (event) => {
  const restore = event.target;
  if (!restore.dataset.sure) {
    restore.dataset.sure = "yes";
    restore.textContent = "Choose a file";
    $("backup-note").textContent = "The backup's profiles replace these. Current library files stay on disk.";
    return;
  }
  delete restore.dataset.sure;
  restore.textContent = "Restore";
  $("backup-note").textContent = "";
  try {
    await invoke("restore_backup");
  } catch (message) {
    $("backup-note").textContent = message;
  }
});
