// Makes the pictures in docs/images from the real note and help pages.
// Run "npm run build", then "npx vite preview --port 4173", then this file with Playwright available.
const { chromium } = require("playwright");
const path = require("path");
const out = path.join(__dirname, "..", "docs", "images");
const version = /^version = "(.*)"/m.exec(require("fs").readFileSync(path.join(__dirname, "../src-tauri/Cargo.toml"), "utf8"))[1];
const base = "http://localhost:4173";

const item = (text, done = false, kind = "tick") => ({ kind, text, done });
const note = (title, subheading, items, background, font, fontSize = 15) => ({
  title, subheading, items, style: { background, font, fontSize }, locked: false, hideTitle: false, hideSubheading: false,
});
const notes = {
  today: note("Today", "Saturday errands",
    [item("Buy milk", true), item("Call the bank"), item("Return library books"), item("Water the plants"), item("Library shuts at 5", false, "text")],
    "#ffe27a", "Nunito"),
  trip: note("Lisbon", "Leaving on the 14th",
    [item("Passports", true), item("Print the tickets", true), item("Phone charger"), item("Ask Sam to feed the cat")],
    "#a9d5f7", "Patrick Hand", 18),
  work: note("This week", "Work",
    [item("Send the invoice", true), item("Book the dentist"), item("Slides for Thursday")],
    "#2e3440", "Nunito"),
};

(async () => {
  const browser = await chromium.launch();
  async function open(url, size, content, scale = 2) {
    const page = await browser.newPage({ viewport: size, deviceScaleFactor: scale });
    await page.addInitScript(([content, version]) => {
      let id = 0;
      const answers = {
        load_note: { content, notice: null, blocked: false },
        app_info: { version, system: "windows" },
        list_fonts: ["Arial", "Georgia"],
      };
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "note-1" }, currentWebview: { label: "note-1", windowLabel: "note-1" } },
        transformCallback: () => ++id,
        invoke: async (command) => answers[command] ?? 1,
      };
    }, [content, version]);
    await page.goto(base + url);
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(400);
    return page;
  }
  const shot = async (content, size) => {
    const page = await open("/index.html", size, content);
    await page.evaluate(() => {
      document.activeElement?.blur();
      document.getElementById("note").classList.add("away");
    });
    await page.mouse.move(-10, -10);
    const png = await page.screenshot();
    await page.close();
    return `data:image/png;base64,${png.toString("base64")}`;
  };

  // The note pictures are real. The wallpaper and the app window are drawn here.
  const [today, trip, work] = [
    await shot(notes.today, { width: 270, height: 285 }),
    await shot(notes.trip, { width: 270, height: 270 }),
    await shot(notes.work, { width: 250, height: 180 }),
  ];
  const scene = await browser.newPage({ viewport: { width: 1000, height: 560 }, deviceScaleFactor: 2 });
  await scene.setContent(`<style>
    body { margin: 0; height: 560px; position: relative; overflow: hidden;
      background: radial-gradient(900px 500px at 85% 0, #f6c9a0, transparent), linear-gradient(160deg, #35577a, #6d8fa6 55%, #d9b59b); }
    img, .app { position: absolute; box-shadow: 0 6px 20px rgb(0 0 0 / .28); }
    .app { left: 50px; top: 225px; width: 450px; height: 290px; border-radius: 10px; background: #fff; overflow: hidden; }
    .top { height: 34px; background: #eceef1; }
    .line { height: 10px; margin: 18px 30px 0; border-radius: 5px; background: #e3e6ea; }
  </style>
  <img src="${today}" width="270" style="right:45px;top:45px">
  <img src="${trip}" width="270" style="left:385px;top:45px">
  <img src="${work}" width="250" style="right:160px;top:355px">
  <div class="app"><div class="top"></div><div class="line" style="width:45%;height:18px"></div>
  ${[90, 82, 88, 60, 0, 86, 74].map((w) => `<div class="line" style="width:${w * 0.88}%"></div>`).join("")}</div>`);
  await scene.waitForTimeout(200);
  await scene.screenshot({ path: path.join(out, "notes.png") });

  const style = await open("/index.html", { width: 290, height: 380 }, notes.today);
  await style.click('[aria-label="Look and layout"]');
  await style.waitForTimeout(200);
  await style.screenshot({ path: path.join(out, "style.png") });

  const hover = await open("/index.html", { width: 290, height: 380 }, notes.today);
  await hover.hover(".item:nth-child(2)");
  await hover.screenshot({ path: path.join(out, "note.png") });

  const help = await open("/info.html#help", { width: 560, height: 640 }, null);
  await help.screenshot({ path: path.join(out, "help.png") });
  await browser.close();
})();
