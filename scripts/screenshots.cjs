// Makes the pictures in docs/images from the real note and help pages.
// Run "npm run build", then "npx vite preview --port 4173", then this file with Playwright available.
const { chromium } = require("playwright");
const path = require("path");
const out = path.join(__dirname, "..", "docs", "images");
const version = /^version = "(.*)"/m.exec(require("fs").readFileSync(path.join(__dirname, "../src-tauri/Cargo.toml"), "utf8"))[1];
const base = "http://localhost:4173";

// The labels depend on the day, so the clock always says this. It is a Saturday. desktop-picture.html shows the same day.
const NOW = new Date(2027, 0, 9, 10);
const item = (text, done = false, kind = "tick", due) => ({ kind, text, done, due });
const dated = (text, due) => item(text, false, "tick", due);
const note = (title, subheading, items, background, font, fontSize = 15, hidden = false) => ({
  title, subheading, items, style: { background, font, fontSize, solid: 100 }, locked: false, finishedLast: false, hideTitle: hidden, hideSubheading: hidden || !subheading,
});
const notes = {
  today: note("Saturday", "Errands",
    [item("Buy milk", true), item("Call the bank", true), dated("Return library books", "2027-01-09"), dated("Water the plants", "2027-01-08"), item("Library shuts at 7", false, "text")],
    "#ffe27a", "Nunito"),
  trip: note("Lisbon", "Leaving on the 14th",
    [item("Passports", true), item("Print the tickets", true), dated("Phone charger", "2027-01-13"), item("Ask Sam to feed the cat")],
    "#a9d5f7", "Patrick Hand", 18),
  shop: note("", "", [item("Eggs"), item("Bread", true), item("Coffee"), item("Olive oil"), item("Tomatoes")], "#f9b4cf", "Nunito", 15, true),
  work: note("This week", "Work",
    [item("Send the invoice", true), dated("Book the dentist", "2027-01-07"), dated("Slides for Thursday", "2027-01-14"), item("Reply to Priya")],
    "#2e3440", "Nunito"),
};

const found = [
  [notes.today, [item("Print the library card form")]],
  [notes.trip, []],
  [notes.work, [item("Printed slides for the room", true)]],
].map(([n, more], i) => ({ id: i + 1, name: n.title, title: n.title, subheading: n.subheading, background: n.style.background, items: [...n.items, ...more] }));

(async () => {
  const browser = await chromium.launch();
  async function open(url, size, content, scale = 2, shrunk = false) {
    const page = await browser.newPage({ viewport: size, deviceScaleFactor: scale });
    await page.clock.setFixedTime(NOW);
    await page.addInitScript(([content, version, found, shrunk]) => {
      let id = 0;
      const answers = {
        load_note: { content, notice: null, blocked: false, shrunk, tip: null, generation: 1 },
        app_info: { version, system: "windows" },
        find_notes: { notes: found, addTo: 1, blocked: false },
        list_fonts: ["Arial", "Georgia"],
        load_settings: {
          startAtLogin: true,
          findKeys: { keys: "CommandOrControl+Alt+KeyN", problem: null },
          newNotes: { background: "#ffe27a", font: "Nunito", fontSize: 15, solid: 100, finishedLast: false },
          copies: [
            { name: "notes-2027-01-08.json", day: "2027-01-08", time: null, notes: ["Saturday", "Lisbon", "This week"] },
            { name: "notes-2027-01-05.json", day: "2027-01-05", time: null, notes: ["Saturday", "Lisbon"] },
            { name: "notes-2027-01-02.json", day: "2027-01-02", time: null, notes: ["Saturday"] },
          ],
          deleted: 2,
          phone: {
            on: true, folder: "G:\\My Drive\\Stickybase", copied: true, health: "fine", copiedAt: Date.now() / 1000 - 120, leftOut: 0,
            notes: [{ id: 1, name: "Saturday", picked: true }, { id: 2, name: "Lisbon", picked: true }, { id: 3, name: "This week", picked: false }],
          },
        },
      };
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "note-1" }, currentWebview: { label: "note-1", windowLabel: "note-1" } },
        transformCallback: () => ++id,
        invoke: async (command) => answers[command] ?? 1,
      };
    }, [content, version, found, shrunk]);
    await page.goto(base + url);
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(400);
    return page;
  }
  const shot = async (content, size, shrunk = false) => {
    const page = await open("/index.html", size, content, 2, shrunk);
    await page.evaluate(() => {
      document.activeElement?.blur();
      document.getElementById("note").classList.add("away");
    });
    await page.mouse.move(-10, -10);
    const png = await page.screenshot();
    await page.close();
    return `data:image/png;base64,${png.toString("base64")}`;
  };

  // phone.jpg is not made here. The widget is drawn by Claude's own tools.
  // The notes are real. The desktop around them is drawn in desktop-picture.html.
  const fs = require("fs");
  const parts = {
    TODAY: await shot(notes.today, { width: 280, height: 290 }),
    TRIP: await shot(notes.trip, { width: 270, height: 262 }),
    SHOP: await shot(notes.shop, { width: 240, height: 232 }),
    WORK: await shot(notes.work, { width: 280, height: 246 }),
    LOGO: `data:image/png;base64,${fs.readFileSync(path.join(__dirname, "../src-tauri/icons/128x128.png"), "base64")}`,
  };
  let html = fs.readFileSync(path.join(__dirname, "desktop-picture.html"), "utf8");
  for (const [name, picture] of Object.entries(parts)) html = html.replace(`"${name}"`, `"${picture}"`);
  const desktop = await browser.newPage({ viewport: { width: 1600, height: 900 }, deviceScaleFactor: 1.5 });
  await desktop.setContent(html);
  await desktop.waitForTimeout(300);
  await desktop.screenshot({ path: path.join(out, "desktop.jpg"), quality: 90 });

  // One note on the same wallpaper.
  await desktop.addStyleTag({ content: "body > :not(.wall) { display: none !important }" });
  const wall = `data:image/jpeg;base64,${(await desktop.screenshot({ type: "jpeg", quality: 90 })).toString("base64")}`;
  const small = { width: 290, height: 340 };
  async function onWallpaper(page, name, height = 340) {
    const picture = `data:image/png;base64,${(await page.screenshot()).toString("base64")}`;
    const around = await browser.newPage({ viewport: { width: 350, height: height + 60 }, deviceScaleFactor: 2 });
    await around.setContent(`<style>body { margin: 0; background: url(${wall}) 62% 60% / 1500px; }
      img { display: block; margin: 30px; box-shadow: 0 2px 5px rgb(10 8 30 / .3), 0 12px 28px rgb(10 8 30 / .38); }</style><img src="${picture}" width="290">`);
    await around.waitForTimeout(200);
    await around.screenshot({ path: path.join(out, name), quality: 90 });
  }

  // Three labels in a column.
  const label = { width: 200, height: 36 };
  const labels = [await shot(notes.today, label, true), await shot(notes.trip, label, true), await shot(notes.work, label, true)];
  const row = await browser.newPage({ viewport: { width: 290, height: 200 }, deviceScaleFactor: 2 });
  await row.setContent(`<style>body { margin: 0; background: url(${wall}) 62% 60% / 1500px; }
    img { display: block; margin: 23px 0 0 45px; width: 200px; box-shadow: 0 2px 5px rgb(10 8 30 / .3), 0 12px 28px rgb(10 8 30 / .38); }</style>${labels.map((l) => `<img src="${l}">`).join("")}`);
  await row.waitForTimeout(200);
  await row.screenshot({ path: path.join(out, "labels.jpg"), quality: 90 });

  const before = { ...notes.today, items: notes.today.items.map((i) => (i.text === "Call the bank" ? { ...i, done: false } : i)) };
  const hover = await open("/index.html", small, before);
  // A change, so that the undo button is there.
  await hover.click(".item:nth-child(2) input");
  await hover.hover(".item:nth-child(3)");
  await onWallpaper(hover, "note.jpg");

  const dates = await open("/index.html", { width: 290, height: 400 }, notes.today);
  await dates.click(".item:nth-child(3) .due");
  await dates.click(".dates button:has-text('Pick a date')");
  await dates.mouse.move(-10, -10);
  await dates.waitForTimeout(200);
  await onWallpaper(dates, "dates.jpg", 400);

  const style = await open("/index.html", small, notes.trip);
  await style.click('[aria-label="Look and layout"]');
  await style.waitForTimeout(200);
  await onWallpaper(style, "style.jpg");

  // Both headings hidden, with the last item on its way to the top.
  const drag = await open("/index.html", small, notes.shop);
  await drag.hover(".item:last-child");
  const grip = await drag.locator(".item:last-child .grip").boundingBox();
  await drag.mouse.move(grip.x + grip.width / 2, grip.y + grip.height / 2);
  await drag.mouse.down();
  await drag.mouse.move(grip.x + 12, 44, { steps: 12 });
  await drag.waitForTimeout(200);
  await onWallpaper(drag, "drag.jpg");

  const help = await open("/info.html#help", { width: 560, height: 640 }, null);
  await help.screenshot({ path: path.join(out, "help.png") });

  const find = await open("/find.html#find", { width: 460, height: 480 }, null);
  await find.setViewportSize({ width: 460, height: 610 });
  await find.screenshot({ path: path.join(out, "due.png") });
  await find.setViewportSize({ width: 460, height: 480 });
  await find.keyboard.type("print");
  await find.waitForTimeout(200);
  await find.screenshot({ path: path.join(out, "find.png") });

  const settings = await open("/info.html#settings", { width: 560, height: 820 }, null);
  await settings.waitForTimeout(300);
  await settings.screenshot({ path: path.join(out, "settings.png") });
  await settings.setViewportSize({ width: 560, height: 2000 });
  const from = await settings.locator("h2", { hasText: "Phone" }).boundingBox();
  const to = await settings.locator("h2", { hasText: "Back up your notes" }).boundingBox();
  await settings.screenshot({ path: path.join(out, "phone-settings.png"), clip: { x: 0, y: from.y - 20, width: 560, height: to.y - from.y } });
  await browser.close();
})();
